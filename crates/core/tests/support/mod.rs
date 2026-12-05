//! Loads the PHP fixtures and runs their cases through this crate.
//!
//! PHP's recorded result and this crate's result are both written in one vocabulary:
//! `{"url": "..."}` for a URL, `{"error": "invalid-email"}` (or `unknown-group`, `invalid-fallback`,
//! `invalid-rating`, `invalid-size`, `invalid-extension`) for a rejection, and
//! `{"exists": {"url": "...", "result": "true" | "false" | "error"}}` for an `exists()` probe.
//! `conformance/fixtures/differences.json` lists the cases where the ports deliberately differ from
//! PHP, with the result both ports give instead.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::str::FromStr;

use laravel_rust_gravatar_core as core;
use serde_json::{Value, json};

pub const GROUPS: [&str; 5] = ["urls", "fallbacks", "sequences", "emails", "exists"];

/// Parses committed JSON. A malformed fixture is a broken commit, not a failing assertion.
fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|error| panic!("malformed fixture JSON: {error}"))
}

/// Unwraps a value a well-formed fixture always holds.
fn must<T>(value: Option<T>, what: &str) -> T {
    value.unwrap_or_else(|| panic!("malformed fixture: no {what}"))
}

pub fn fixture(group: &str) -> Value {
    let text = match group {
        "urls" => include_str!("../../../../conformance/fixtures/urls.json"),
        "fallbacks" => include_str!("../../../../conformance/fixtures/fallbacks.json"),
        "sequences" => include_str!("../../../../conformance/fixtures/sequences.json"),
        "emails" => include_str!("../../../../conformance/fixtures/emails.json"),
        "exists" => include_str!("../../../../conformance/fixtures/exists.json"),
        _ => panic!("unknown fixture group {group}"),
    };
    parse(text)
}

pub fn manifest() -> Value {
    parse(include_str!("../../../../conformance/fixtures/manifest.json"))
}

pub fn differences() -> Value {
    parse(include_str!("../../../../conformance/fixtures/differences.json"))
}

/// The `(group, id)` of every case listed in `differences.json` for `ability`.
pub fn listed_for(ability: &str) -> Vec<(String, String)> {
    must(differences()["differences"].as_array(), "differences array")
        .iter()
        .filter(|entry| entry["ability"] == ability)
        .map(|entry| {
            let case = must(entry["case"].as_str(), "difference case");
            let (group, id) = case
                .split_once(".json#")
                .unwrap_or_else(|| panic!("bad case name {case}"));
            (group.to_owned(), id.to_owned())
        })
        .collect()
}

/// Every case of a group: `(id, the case as PHP ran it)`.
pub fn cases(group: &str) -> Vec<(String, Value)> {
    must(fixture(group)["cases"].as_array(), "cases array")
        .iter()
        .map(|case| (must(case["id"].as_str(), "case id").to_owned(), case.clone()))
        .collect()
}

/// What this crate gives instead of PHP's result, for a case listed in `differences.json`: the
/// shared `port` value, or `rust` when the two ports differ. An entry that names only `go` doesn't
/// concern this crate: it matches PHP there.
pub fn listed(group: &str, id: &str) -> Option<Value> {
    let name = format!("{group}.json#{id}");
    must(differences()["differences"].as_array(), "differences array")
        .iter()
        .find(|entry| entry["case"] == name)
        .and_then(|entry| entry.get("rust").or_else(|| entry.get("port")))
        .cloned()
}

/// The ids of every case in `differences.json`, as `<group>.json#<id>`.
pub fn listed_cases() -> Vec<String> {
    must(differences()["differences"].as_array(), "differences array")
        .iter()
        .map(|entry| must(entry["case"].as_str(), "difference case").to_owned())
        .collect()
}

/// What a call returned: a URL, a rejection, or the answer to an `exists()` probe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// A URL.
    Url(String),
    /// The address, group, fallback, rating, size or extension was rejected.
    Error(&'static str),
    /// `exists()` would request `url`; `result` is `true`, `false` or `error`.
    Exists { url: String, result: &'static str },
}

impl Outcome {
    pub fn to_json(&self) -> Value {
        match self {
            Self::Url(url) => json!({ "url": url }),
            Self::Error(code) => json!({ "error": code }),
            Self::Exists { url, result } => json!({ "exists": { "url": url, "result": result } }),
        }
    }
}

/// PHP's recorded result of a step, in the vocabulary of [`Outcome::to_json`].
pub fn php_outcome(step: &Value, php: &Value) -> Value {
    if php["ok"] != true {
        let class = php["error_class"].as_str().unwrap_or_default();
        let code = if class.ends_with("InvalidEmailException") {
            "invalid-email"
        } else if class == "TypeError" {
            "unknown-group"
        } else {
            panic!("PHP threw an unexpected exception: {class}")
        };
        return json!({ "error": code });
    }
    if step["op"] == "exists" {
        // PHP's answer is kept as it was: the `strpos()` offset for a status line containing
        // "200", and `false` for anything else. A port answers "true", "false" or "error".
        let result = &php["value"];
        return json!({ "exists": { "url": php["requested_url"], "result": result } });
    }
    if step["op"] == "hash_only" {
        return json!({ "hash": php["value"] });
    }
    json!({ "url": php["value"] })
}

/// Every optional parameter cleared: a `default` group that sets nothing.
fn nothing() -> core::Overrides {
    core::Overrides::new()
        .without_size()
        .without_fallback()
        .without_maximum_rating()
        .without_extension()
}

/// A `Gravatar` built from a case's `config`: the `default` entry layered over PHP's shipped
/// defaults (or over nothing when the case replaces the whole config), and every other entry as a
/// named group.
fn harness(config: Option<&Value>, replace_all: bool) -> Result<core::Gravatar, Outcome> {
    let Some(config) = config.filter(|config| !config.is_null()) else {
        return Ok(core::Gravatar::default());
    };
    let base = if replace_all {
        nothing()
    } else {
        core::Overrides::new()
    };
    let mut default = base.clone();
    let mut groups = core::Groups::new();
    for (name, values) in must(config.as_object(), "config object") {
        if name == "default" {
            default = base.clone().merged_with(overrides(values)?);
        } else {
            // A name this crate refuses can't be defined; the case then records that answer.
            groups
                .insert(name.clone(), overrides(values)?)
                .map_err(|_| Outcome::Error("invalid-group-name"))?;
        }
    }
    Ok(core::Gravatar::new(default).groups(groups))
}

/// Converts the PHP values of one group or inline array into [`core::Overrides`].
///
/// A falsy value leaves its parameter out, as in PHP. A value this crate's types can't hold is the
/// crate's own error for it.
fn overrides(values: &Value) -> Result<core::Overrides, Outcome> {
    let mut out = core::Overrides::new();
    // An empty PHP array is JSON `[]`.
    let Some(values) = values.as_object() else {
        return Ok(out);
    };
    for (key, value) in values {
        match key.as_str() {
            "size" => {
                out = match value {
                    Value::Null => out.without_size(),
                    Value::Number(number) => {
                        // PHP sends any integer; floats and strings leave `s` out.
                        if number.as_u64() == Some(0) {
                            out.without_size()
                        } else if let Some(pixels) = number.as_i64().and_then(|n| u16::try_from(n).ok()) {
                            out.size(core::Size::new(pixels).map_err(code_of)?)
                        } else if number.is_i64() {
                            return Err(Outcome::Error("invalid-size"));
                        } else {
                            out.without_size()
                        }
                    }
                    _ => out.without_size(),
                };
            }
            "fallback" => {
                out = match value {
                    Value::Null => out.without_fallback(),
                    // The empty string is PHP's way of leaving the parameter out; any other
                    // string goes through this crate's parser, whatever it answers.
                    Value::String(text) => match core::Fallback::parse(text) {
                        Ok(fallback) => out.fallback(fallback),
                        Err(_) if text.is_empty() => out.without_fallback(),
                        Err(error) => return Err(code_of(error)),
                    },
                    _ if value == &json!(0) || value == &json!(false) => out.without_fallback(),
                    _ => return Err(Outcome::Error("invalid-fallback")),
                };
            }
            "secure" => out = out.secure(value == &json!(true)),
            "maximumRating" => {
                out = match value {
                    Value::String(text) => match core::Rating::from_str(text) {
                        Ok(rating) => out.maximum_rating(rating),
                        Err(_) if text.is_empty() => out.without_maximum_rating(),
                        Err(error) => return Err(code_of(error)),
                    },
                    Value::Null => out.without_maximum_rating(),
                    _ if value == &json!(0) || value.as_array().is_some_and(Vec::is_empty) => {
                        out.without_maximum_rating()
                    }
                    _ => return Err(Outcome::Error("invalid-rating")),
                };
            }
            "forceDefault" => out = out.force_default(value == &json!(true)),
            "forceExtension" => {
                out = match value {
                    Value::Null => out.without_extension(),
                    Value::String(text) => match core::Extension::parse(text) {
                        Ok(extension) => out.force_extension(extension),
                        Err(_) if text.is_empty() => out.without_extension(),
                        Err(_) => return Err(Outcome::Error("invalid-extension")),
                    },
                    _ if value == &json!(0) || value == &json!(false) => out.without_extension(),
                    _ => return Err(Outcome::Error("invalid-extension")),
                };
            }
            _ => {}
        }
    }
    Ok(out)
}

/// The rejection in the fixture vocabulary.
fn code_of(error: core::Error) -> Outcome {
    let code = match error {
        core::Error::InvalidEmail => "invalid-email",
        core::Error::UnknownGroup(_) => "unknown-group",
        core::Error::InvalidGroupName(_) => "invalid-group-name",
        core::Error::InvalidFallback => "invalid-fallback",
        core::Error::InvalidRating => "invalid-rating",
        core::Error::InvalidSize => "invalid-size",
        core::Error::InvalidExtension => "invalid-extension",
        core::Error::InvalidHash => "invalid-hash",
        _ => "invalid-group-name",
    };
    Outcome::Error(code)
}

/// The email of a step. Bytes that aren't UTF-8 can't be a Rust `&str` at all.
fn email_of(step: &Value) -> Result<String, Outcome> {
    if let Some(hex) = step["email_hex"].as_str() {
        let bytes: Vec<u8> = (0..hex.len() / 2)
            .map(|i| {
                u8::from_str_radix(&hex[2 * i..2 * i + 2], 16)
                    .unwrap_or_else(|error| panic!("bad email_hex: {error}"))
            })
            .collect();
        return String::from_utf8(bytes).map_err(|_| Outcome::Error("invalid-email"));
    }
    Ok(must(step["email"].as_str(), "email").to_owned())
}

/// Runs one step of a case on `gravatar`.
pub fn run(step: &Value, gravatar: &core::Gravatar) -> Result<Outcome, Outcome> {
    match must(step["op"].as_str(), "op") {
        // Each shape of PHP's get() goes through the method that serves it, so a case tests the
        // production path and not only the builder behind it.
        "get" | "fallback_get" => {
            let email = email_of(step)?;
            let url = match (step.get("fallback"), step.get("group"), step.get("inline")) {
                // Gravatar::get($email)
                (None, None, None) => gravatar.url(&email),
                // Gravatar::get($email, $group); null selects the default group.
                (None, Some(Value::String(group)), None) => gravatar.url_in(&email, group),
                (None, Some(_), None) => gravatar.url(&email),
                // Gravatar::fallback($fallback)->get($email)
                (Some(Value::String(fallback)), None, None) => gravatar
                    .fallback(core::Fallback::parse(fallback).map_err(code_of)?)
                    .url(&email),
                // Everything else layers on `with()`, as PHP layers its array over the group.
                (_, group, inline) => {
                    let mut pending = gravatar.with();
                    if let Some(Value::String(fallback)) = step.get("fallback") {
                        pending = pending.fallback(core::Fallback::parse(fallback).map_err(code_of)?);
                    }
                    if let Some(group @ Value::String(_)) = group {
                        pending = pending.group(must(group.as_str(), "group"));
                    }
                    if let Some(inline) = inline {
                        pending = pending.overrides(overrides(inline)?);
                    }
                    pending.url(&email)
                }
            };
            url.map(|url| Outcome::Url(url.into_string())).map_err(code_of)
        }
        "exists" => {
            let email = email_of(step)?;
            let url = gravatar.exists_url(&email).map_err(code_of)?;
            let result = match first_status(step["headers"].clone()) {
                Some(status) => match core::exists_from_status(status) {
                    Some(true) => "true",
                    Some(false) => "false",
                    None => "error",
                },
                None => "error",
            };
            Ok(Outcome::Exists {
                url: url.into_string(),
                result,
            })
        }
        "hash_only" => {
            // The production hash, as `url()` computes it.
            let email = email_of(step)?;
            Ok(Outcome::Url(core::EmailHash::of(&email).into_string()))
        }
        op => panic!("unknown op {op}"),
    }
}

/// The status code of the first line of `get_headers()`'s answer, when there is one.
fn first_status(headers: Value) -> Option<u16> {
    headers
        .as_array()?
        .first()?
        .as_str()?
        .split(' ')
        .nth(1)?
        .parse()
        .ok()
}

/// PHP's answer for `hash_only` steps is compared as a hash, not a URL.
fn normalize_outcomes(step: &Value, php: Value, port: Outcome) -> (Value, Value) {
    if step["op"] == "hash_only" {
        let Outcome::Url(hash) = port else {
            panic!("hash_only must return a hash")
        };
        return (php, json!({ "hash": hash }));
    }
    (php, port.to_json())
}

/// A configuration group name this crate accepts: 1 to 64 ASCII letters, digits, `_` or `-`.
fn is_group_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

/// PHP's recorded result of a case, in the vocabulary.
fn php_outcome_for_case(group: &str, case: &Value) -> Value {
    if group == "sequences" {
        let steps = must(case["steps"].as_array(), "steps");
        return json!({ "steps": steps.iter().map(|entry| php_outcome(&entry["step"], &entry["php"])).collect::<Vec<_>>() });
    }
    php_outcome(&case["input"], &case["php"])
}

/// Runs a case and returns `(what PHP recorded, what this crate gives)`.
pub fn compare(group: &str, case: &Value) -> (Value, Value) {
    let replace_all = case["input"]["replace_config"] == true;
    let config = case.get("config").or_else(|| case["input"].get("config"));
    // PHP resolves any array key as a group. A name this crate refuses can't be defined, so the
    // case records that answer when PHP did resolve it.
    if let Some(group) = case["input"]["group"].as_str()
        && group != "default"
        && !is_group_name(group)
        && case["php"]["ok"] == true
    {
        return (
            php_outcome(&case["input"], &case["php"]),
            Outcome::Error("invalid-group-name").to_json(),
        );
    }
    let gravatar = match harness(config, replace_all) {
        Ok(gravatar) => gravatar,
        Err(outcome) => return (php_outcome_for_case(group, case), outcome.to_json()),
    };
    if group == "sequences" {
        let steps = must(case["steps"].as_array(), "steps");
        let php: Vec<Value> = steps
            .iter()
            .map(|entry| php_outcome(&entry["step"], &entry["php"]))
            .collect();
        // Every step runs on the same instance, as it did in PHP.
        let port: Vec<Value> = steps
            .iter()
            .map(|entry| {
                run(&entry["step"], &gravatar)
                    .unwrap_or_else(|error| error)
                    .to_json()
            })
            .collect();
        return (json!({ "steps": php }), json!({ "steps": port }));
    }
    let step = &case["input"];
    let php = php_outcome(step, &case["php"]);
    let port = run(step, &gravatar).unwrap_or_else(|error| error);
    normalize_outcomes(step, php, port)
}

/// Asserts that one case matches PHP, or the agreed difference.
pub fn check(group: &str, id: &str) {
    let Some((_, case)) = cases(group).into_iter().find(|(case_id, _)| case_id == id) else {
        panic!("{group}.json has no case {id}")
    };
    let (php, port) = compare(group, &case);
    match listed(group, id) {
        None => assert_eq!(
            port, php,
            "{group}.json#{id}: PHP gave {php}, this crate gives {port}"
        ),
        Some(agreed) => {
            assert_ne!(
                port, php,
                "{group}.json#{id} is listed as a difference but matches PHP"
            );
            assert_eq!(
                port, agreed,
                "{group}.json#{id}: differences.json promises {agreed}, this crate gives {port}"
            );
        }
    }
}

/// Asserts that every case of every group matches PHP or its listed difference, and that every
/// listed difference exists and is real.
#[track_caller]
pub fn check_all() {
    let listed_all = listed_cases();
    let mut seen = BTreeMap::new();
    for group in GROUPS {
        for (id, _) in cases(group) {
            check(group, &id);
            seen.insert(format!("{group}.json#{id}"), ());
        }
    }
    for name in listed_all {
        assert!(
            seen.contains_key(&name),
            "differences.json lists {name}, which is not a case"
        );
    }
}

/// Asserts that a case is listed in `differences.json` for an ability, and that this crate gives
/// the promised result.
#[track_caller]
pub fn check_diverged(group: &str, id: &str, ability: &str) {
    let all = differences();
    let entry = must(all["differences"].as_array(), "differences array")
        .iter()
        .find(|entry| entry["case"] == format!("{group}.json#{id}"))
        .unwrap_or_else(|| panic!("{group}.json#{id} is not listed in differences.json"));
    assert_eq!(entry["ability"], ability, "{group}.json#{id}");
    check(group, id);
}
