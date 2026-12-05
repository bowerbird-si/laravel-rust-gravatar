//! Runs the PHP conformance cases through this crate (the runner is in `tests/support/mod.rs`).
//!
//! A covered ability has a test that compares this crate's URL with the one PHP built. A deliberate
//! difference has a test that checks the result recorded for it in `differences.json`.

mod support;

use support::{GROUPS, cases, check, check_all, listed, listed_for, manifest};

/// Every case listed in `differences.json` for `ability` gives the promised result.
#[track_caller]
fn check_ability(ability: &str) {
    let listed = listed_for(ability);
    assert!(!listed.is_empty(), "differences.json lists nothing for {ability}");
    for (group, id) in listed {
        check(&group, &id);
    }
}

// ------------------------------------------------------------------------------------------------ dress
// Covered abilities, in the order of the README's parity table.

/// `gravatar.get`: `Gravatar::get($email)`, also with `'default'` or `null` as the group.
#[test]
fn default_group_matches_php() {
    for id in [
        "url-default",
        "url-default-explicit-name",
        "url-default-null-group",
        "url-inline-empty",
    ] {
        check("urls", id);
    }
}

/// `gravatar.get.group`: a named configuration group layered over the default group; an unknown
/// group is rejected, as PHP's `TypeError` rejects it.
#[test]
fn named_groups_match_php() {
    for id in [
        "url-group-small-secure",
        "url-group-noext",
        "url-group-empty",
        "url-group-case-sensitive-name",
        "url-group-with-dashes-and-digits",
        "url-group-nested-key-ignored",
        "url-group-unknown-error",
        "url-group-unknown-empty-string",
        "url-group-unknown-zero-string",
    ] {
        check("urls", id);
    }
}

/// `gravatar.get.inline`: the array passed to `Gravatar::get($email, [...])`.
#[test]
fn inline_options_match_php() {
    for id in [
        "url-inline-full-override",
        "url-inline-unknown-key-ignored",
        "url-inline-key-case-sensitive",
    ] {
        check("urls", id);
    }
}

/// `gravatar.fallback`: `Gravatar::fallback($fallback)->get($email)` on a fresh instance.
#[test]
fn fluent_fallback_matches_php() {
    for id in [
        "fallback-fluent-mp",
        "fallback-fluent-identicon",
        "fallback-fluent-monsterid",
        "fallback-fluent-wavatar",
        "fallback-fluent-retro",
        "fallback-fluent-robohash",
        "fallback-fluent-blank",
    ] {
        check("fallbacks", id);
    }
}

/// `gravatar.fallback.mm-alias`: `fallback('mm')` is sent as `mp`.
#[test]
fn mm_alias_matches_php() {
    check("fallbacks", "fallback-fluent-mm-alias");
}

/// `gravatar.fallback.url`: a fallback URL of your own, encoded as PHP's `http_build_query()` does.
#[test]
fn fallback_urls_match_php() {
    for id in [
        "fallback-fluent-https-url-with-path",
        "fallback-fluent-http-url-with-root-slash",
        "fallback-fluent-uppercase-scheme-host",
        "fallback-fluent-punycode-url",
        "fallback-fluent-url-trailing-dot-host",
        "fallback-fluent-url-root-path-only",
        "fallback-fluent-url-ipv6-literal-host",
        "fallback-fluent-url-percent-encoded-path",
        "fallback-fluent-punycode-emoji-domain",
    ] {
        check("fallbacks", id);
    }
}

/// `gravatar.hash`: `hash('sha256', strtolower(trim($email)))`.
#[test]
fn hashes_match_php() {
    for id in [
        "url-hash-uppercase-ascii",
        "url-hash-unicode-uppercase",
        "url-hash-trim-whitespace",
    ] {
        check("urls", id);
    }
    // Every email both sides accept builds the same URL, hash included.
    check("emails", "email-valid-mixed-case");
    check("emails", "email-valid-unicode-local-uppercase");
    check("emails", "email-valid-unicode-combining-mark");
    check("emails", "email-valid-unicode-precomposed");
}

/// `gravatar.config.size`: `s=<pixels>`, and 80 by default.
#[test]
fn sizes_match_php() {
    for id in [
        "url-size-min",
        "url-size-200",
        "url-size-max",
        "url-size-zero",
        "url-size-null",
        "url-size-numeric-string",
        "url-size-float",
        "url-size-bool-true",
    ] {
        check("urls", id);
    }
}

/// `gravatar.config.fallback`: `d=<fallback>`, and `mp` by default.
#[test]
fn configured_fallbacks_match_php() {
    for id in [
        "url-fallback-config-mp",
        "url-fallback-config-identicon",
        "url-fallback-config-monsterid",
        "url-fallback-config-wavatar",
        "url-fallback-config-retro",
        "url-fallback-config-robohash",
        "url-fallback-config-blank",
        "url-fallback-config-null",
        "url-fallback-config-empty-string",
        "url-fallback-config-zero-string",
        "url-fallback-config-https-url",
        "url-fallback-config-http-url",
        "url-fallback-config-url-tilde-star",
        "fallback-config-404-accepted",
    ] {
        let group = if id.starts_with("url-") {
            "urls"
        } else {
            "fallbacks"
        };
        check(group, id);
    }
}

/// `gravatar.config.secure`: `www.gravatar.com` by default, `secure.gravatar.com` with `true`.
#[test]
fn secure_hosts_match_php() {
    for id in [
        "url-secure-true",
        "url-secure-false",
        "url-secure-non-bool-int",
        "url-secure-string-true",
    ] {
        check("urls", id);
    }
}

/// `gravatar.config.max-rating`: `r=<g|pg|r|x>`, and `g` by default.
#[test]
fn ratings_match_php() {
    for id in [
        "url-rating-g",
        "url-rating-pg",
        "url-rating-r",
        "url-rating-x",
        "url-rating-null",
        "url-rating-zero",
    ] {
        check("urls", id);
    }
}

/// `gravatar.config.force-default`: `forcedefault=y` with `true`.
#[test]
fn force_default_matches_php() {
    for id in [
        "url-force-default-true",
        "url-force-default-non-bool-int",
        "url-force-default-string-one",
        "url-force-default-false",
    ] {
        check("urls", id);
    }
}

/// `gravatar.config.force-extension`: `.jpg` after the hash by default.
#[test]
fn extensions_match_php() {
    for id in [
        "url-extension-png",
        "url-extension-null",
        "url-extension-empty",
        "url-extension-zero-int",
        "url-extension-false",
    ] {
        check("urls", id);
    }
}

/// `gravatar.url.query`: the parameters in PHP's order, with PHP's RFC 1738 encoding.
#[test]
fn query_strings_match_php() {
    check("urls", "url-query-rfc1738-tilde-star-plus-pct20");
    check("urls", "url-query-rfc1738-query-and-fragment");
}

/// A `default` group that sets one key leaves the others out.
#[test]
fn partial_default_group_matches_php() {
    check("urls", "url-group-partial-default");
}

/// `gravatar.exists`: the probe URL carries `d=404`; 200 means found and 404 means not.
#[test]
fn exists_probe_matches_php() {
    for id in [
        "exists-200-ok",
        "exists-404-not-found",
        "exists-secure-config-preserved",
        "exists-invalid-email-throws",
    ] {
        check("exists", id);
    }
}

/// Every email outside the listed differences gets PHP's verdict and, when both accept it, PHP's URL.
#[test]
fn emails_match_php_except_the_listed_differences() {
    let mut matched = 0;
    for (id, _) in cases("emails") {
        check("emails", &id);
        if listed("emails", &id).is_none() {
            matched += 1;
        }
    }
    assert!(matched > 190, "{matched} email cases match PHP");
}

// ---------------------------------------------------------------------------------------------- dress
// Deliberate differences, each recorded in differences.json with its reason.

#[test]
fn sequences_do_not_leak_state() {
    check_ability("gravatar.fallback.sticky-state");
}

#[test]
fn invalid_fallbacks_are_errors() {
    check_ability("gravatar.fallback.invalid");
}

#[test]
fn not_found_is_accepted_fluently() {
    check_ability("gravatar.fallback.404");
}

#[test]
fn unsafe_fallback_urls_are_rejected() {
    check_ability("gravatar.fallback.url.scheme");
}

#[test]
fn configured_fallbacks_are_validated() {
    check_ability("gravatar.config.fallback.unvalidated");
}

#[test]
fn group_names_follow_one_rule() {
    check_ability("gravatar.get.group.names");
}

#[test]
fn exists_errors_instead_of_following_redirects_or_guessing() {
    check_ability("gravatar.exists.transport");
}

#[test]
fn exists_drops_forcedefault() {
    check_ability("gravatar.exists.force-default");
}

#[test]
fn exists_matches_the_status_exactly() {
    check_ability("gravatar.exists.status-match");
}

#[test]
fn emails_follow_the_framework_rule() {
    check_ability("gravatar.email.validate");
}

#[test]
fn sizes_out_of_range_are_rejected() {
    check_ability("gravatar.config.size.range");
}

#[test]
fn lenient_ratings_are_rejected() {
    check_ability("gravatar.config.max-rating.lenient");
}

#[test]
fn unsafe_extensions_are_rejected() {
    check_ability("gravatar.config.force-extension.strict");
}

#[test]
fn empty_query_has_no_question_mark() {
    check_ability("gravatar.url.query.empty");
}

#[test]
fn every_case_matches_php_or_its_listed_difference() {
    check_all();
}

#[test]
fn fixtures_carry_provenance_and_a_count() {
    let manifest = manifest();
    assert_eq!(manifest["format_version"], 1);
    assert_eq!(manifest["generator"], "conformance/php/generate.php");
    assert_eq!(manifest["packages"]["creativeorange/gravatar"], "v1.0.26");
    let total: usize = GROUPS.iter().map(|group| cases(group).len()).sum();
    assert_eq!(manifest["case_count"], total);
    for group in GROUPS {
        let first = &support::fixture(group)["generated_by"];
        assert_eq!(first["generator"], "conformance/php/generate.php");
        assert!(first["php"].is_string());
    }
}
