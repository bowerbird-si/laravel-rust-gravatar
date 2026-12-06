//! Register Gravatar's URL helper and image component in an Oxblade environment.

use std::{borrow::Cow, sync::Arc};

use oxblade::{
    attributes::AttributeValue,
    encode::e_with_double_encode,
    engine::EnvironmentBuilder,
    error::{Error, ErrorKind, Result},
    extend::{ComponentContext, Output},
    loader::Loader,
    value::Value,
};

use crate::{Fallback, Size, core};

/// Registers the `gravatar(email)` or `gravatar(email, group)` helper and `<x-gravatar>` with a configured URL builder.
/// PHP equivalent: calling `Gravatar::get($email, $group)` from a Blade view.
///
/// `gravatar` returns a plain URL string, escaped by Blade when used in an escaped echo.
/// The component builds the URL and renders an image. Invalid inputs are render errors.
/// Neither entry point makes a server-side request.
///
/// ```
/// use laravel_rust_gravatar::{blade, core::Gravatar};
/// use oxblade::{engine::Environment, loader::MemoryLoader};
///
/// let env = blade::register(Environment::builder(MemoryLoader::new()), Gravatar::default())
///     .build();
/// let html = env.render_str(
///     r#"<x-gravatar email="someone@example.com" size="64" />"#,
///     Default::default(),
/// )?;
/// assert!(html.ends_with(r#".jpg?s=64&amp;d=mp&amp;r=g" alt="">"#));
/// # Ok::<(), oxblade::error::Error>(())
/// ```
pub fn register<L: Loader>(
    builder: EnvironmentBuilder<L>,
    gravatar: core::Gravatar,
) -> EnvironmentBuilder<L> {
    let helper = gravatar.clone();
    builder
        .helper(
            "gravatar",
            Arc::new(move |args| url(&helper, args).map(Value::string)),
        )
        .component_service(gravatar)
        .component_namespace("laravel-rust-gravatar", [Avatar::OXBLADE_COMPONENT])
        .alias_component("laravel-rust-gravatar::gravatar", "gravatar")
}

fn url(gravatar: &core::Gravatar, args: &[Value<'_>]) -> Result<String> {
    let [email, group @ ..] = args else {
        return Err(render_error("gravatar expects an email address"));
    };
    let email = text(email).ok_or_else(|| render_error("gravatar expects an email address string"))?;
    let result = match group {
        [] => gravatar.url(email),
        [group] if group.is_null() => gravatar.url(email),
        [group] => gravatar.url_in(
            email,
            text(group).ok_or_else(|| render_error("gravatar expects a group name string"))?,
        ),
        _ => {
            return Err(render_error(
                "gravatar expects an email address and an optional group name",
            ));
        }
    };
    result.map(|url| url.into_string()).map_err(render_error)
}

fn text<'a>(value: &'a Value<'_>) -> Option<&'a str> {
    match value {
        Value::Html(text) => Some(text),
        value => value.as_str(),
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Avatar {
    email: String,
    group: Option<String>,
    size: Option<i64>,
    default: Option<String>,
    rating: Option<String>,
    alt: Option<String>,
}

#[oxblade::component("gravatar")]
impl Avatar {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let gravatar = cx.service::<core::Gravatar>()?;
        let mut pending = gravatar.with();
        if let Some(group) = &self.group {
            pending = pending.group(group);
        }
        if let Some(size) = self.size {
            let size = u16::try_from(size)
                .map_err(|_| core::Error::InvalidSize)
                .and_then(Size::new)
                .map_err(render_error)?;
            pending = pending.size(size);
        }
        if let Some(fallback) = &self.default {
            pending = pending.fallback(Fallback::parse(fallback).map_err(render_error)?);
        }
        if let Some(rating) = &self.rating {
            pending = pending.maximum_rating(rating.parse().map_err(render_error)?);
        }
        let url = pending.url(&self.email).map_err(render_error)?;

        out.raw("<img")?;
        attribute(out, "src", url.as_str(), true)?;
        attribute(out, "alt", self.alt.as_deref().unwrap_or_default(), true)?;
        for (name, value) in cx.attributes().all() {
            if !allowed_name(name) {
                return Err(render_error(format!(
                    "Gravatar image attribute {name:?} is not allowed"
                )));
            }
            if let Some(text) = attribute_text(name, value)? {
                // Oxblade pre-escapes bound text in the attribute bag, but an HTML-marked
                // value can still contain raw quotes and angle brackets. Escape both without
                // double-encoding entities Oxblade already wrote.
                attribute(out, name, &text, false)?;
            }
        }
        out.raw(">")
    }
}

fn allowed_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:".contains(&byte))
        && !name
            .as_bytes()
            .get(..2)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"on"))
        && !["src", "srcset", "alt"]
            .iter()
            .any(|reserved| name.eq_ignore_ascii_case(reserved))
}

fn attribute(out: &mut Output, name: &str, value: &str, double_encode: bool) -> Result<()> {
    out.raw(" ")?;
    out.raw(name)?;
    out.raw("=\"")?;
    out.raw(&e_with_double_encode(value, double_encode))?;
    out.raw("\"")
}

fn attribute_text<'a>(name: &'a str, value: &'a AttributeValue) -> Result<Option<Cow<'a, str>>> {
    Ok(Some(match value {
        AttributeValue::Null | AttributeValue::Bool(false) => return Ok(None),
        AttributeValue::Bool(true) => Cow::Borrowed(name),
        AttributeValue::Integer(value) => Cow::Owned(value.to_string()),
        AttributeValue::Float(value) => Cow::Owned(value.to_string()),
        AttributeValue::Text(text)
        | AttributeValue::Stringable(text)
        | AttributeValue::Html(text)
        | AttributeValue::Escapable { text, .. } => Cow::Borrowed(text),
        AttributeValue::Prepended(value) => return attribute_text(name, value),
        _ => {
            return Err(render_error(format!(
                "Gravatar image attribute {name:?} must be a scalar"
            )));
        }
    }))
}

fn render_error(error: impl std::fmt::Display) -> Error {
    Error::new(ErrorKind::Render, error.to_string(), None)
}
