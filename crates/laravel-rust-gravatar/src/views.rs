//! The `gravatar` template function. PHP: calling `Gravatar::get()` from a Blade view.

use laravel::view::minijinja::value::{ArgType, Kwargs};
use laravel::view::minijinja::{Environment, Error, ErrorKind};
use laravel_rust_gravatar_core as core;
use laravel_rust_gravatar_core::{Extension, Fallback, Size};

/// Registers `gravatar`, which builds a Gravatar image URL inside a template.
///
/// ```jinja
/// <img src="{{ gravatar(user.email, size=64) }}" alt="">
/// <img src="{{ gravatar(user.email, 'thumbnail', fallback='identicon') }}" alt="">
/// ```
///
/// The first argument is the email address. The second, when given, names a configuration group;
/// it can also be passed as `group=`. Every other setting is a keyword argument: `size` (pixels),
/// `fallback`, `rating`, `secure`, `force_default` and `extension`. A setting that isn't passed
/// keeps its configured value; `none` leaves the size, fallback, rating or extension out.
///
/// The function returns the URL as a plain string, so the engine escapes the `&` between its
/// parameters inside HTML. It makes no request: use [`exists`](crate::Gravatar::exists) in a
/// handler when an application needs to know whether an address has an avatar.
pub fn register(env: &mut Environment<'static>, gravatar: core::Gravatar) {
    env.add_function(
        "gravatar",
        move |email: String, group: Option<String>, kwargs: Kwargs| {
            render(gravatar.with(), &email, group, &kwargs)
        },
    );
}

fn render(
    mut pending: core::PendingUrl,
    email: &str,
    group: Option<String>,
    kwargs: &Kwargs,
) -> Result<String, Error> {
    if let Some(group) = group {
        pending = pending.group(group);
    }
    if let Some(Some(group)) = argument::<String>(kwargs, "group")? {
        pending = pending.group(group);
    }
    if let Some(size) = argument::<i64>(kwargs, "size")? {
        pending = match size {
            Some(pixels) => pending.size(
                u16::try_from(pixels)
                    .map_err(|_| core::Error::InvalidSize)
                    .and_then(Size::new)
                    .map_err(invalid)?,
            ),
            None => pending.without_size(),
        };
    }
    if let Some(fallback) = argument::<String>(kwargs, "fallback")? {
        pending = match fallback {
            Some(fallback) => pending.fallback(Fallback::parse(&fallback).map_err(invalid)?),
            None => pending.without_fallback(),
        };
    }
    if let Some(rating) = argument::<String>(kwargs, "rating")? {
        pending = match rating {
            Some(rating) => pending.maximum_rating(rating.parse().map_err(invalid)?),
            None => pending.without_maximum_rating(),
        };
    }
    if let Some(secure) = argument::<bool>(kwargs, "secure")? {
        pending = pending.secure(secure.unwrap_or(false));
    }
    if let Some(force) = argument::<bool>(kwargs, "force_default")? {
        pending = pending.force_default(force.unwrap_or(false));
    }
    if let Some(extension) = argument::<String>(kwargs, "extension")? {
        pending = match extension {
            Some(extension) => pending.force_extension(Extension::parse(&extension).map_err(invalid)?),
            None => pending.without_extension(),
        };
    }
    kwargs.assert_all_used()?;
    pending
        .url(email)
        .map(|url| url.into_string())
        .map_err(|error| Error::new(ErrorKind::InvalidOperation, error.to_string()))
}

/// A keyword argument: `None` when it isn't passed, `Some(None)` when it is `none`.
fn argument<'a, T>(kwargs: &'a Kwargs, name: &'a str) -> Result<Option<Option<T>>, Error>
where
    T: ArgType<'a, Output = T>,
{
    if kwargs.args().any(|argument| argument == name) {
        Ok(Some(kwargs.get::<Option<T>>(name)?))
    } else {
        Ok(None)
    }
}

fn invalid(error: core::Error) -> Error {
    Error::new(ErrorKind::InvalidOperation, error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOMEONE: &str =
        "https://www.gravatar.com/avatar/72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab";

    fn environment() -> Environment<'static> {
        let mut env = Environment::new();
        register(&mut env, core::Gravatar::default());
        env
    }

    #[test]
    fn builds_urls_from_the_configuration() {
        let env = environment();
        assert_eq!(
            env.render_str("{{ gravatar('someone@example.com') }}", ())
                .unwrap(),
            format!("{SOMEONE}.jpg?s=80&d=mp&r=g")
        );
        assert_eq!(
            env.render_str(
                "{{ gravatar('Someone@Example.com', size=200, fallback='retro') }}",
                ()
            )
            .unwrap(),
            format!("{SOMEONE}.jpg?s=200&d=retro&r=g")
        );
        assert_eq!(
            env.render_str(
                "{{ gravatar('someone@example.com', rating='pg', secure=true, extension='png') }}",
                ()
            )
            .unwrap(),
            format!(
                "https://secure.gravatar.com/avatar/{}.png?s=80&d=mp&r=pg",
                &SOMEONE[32..96]
            )
        );
        assert_eq!(
            env.render_str("{{ gravatar('someone@example.com', size=none, fallback=none, rating=none, extension=none) }}", ()).unwrap(),
            SOMEONE
        );
    }

    #[test]
    fn rejects_an_unknown_argument() {
        let error = environment()
            .render_str("{{ gravatar('someone@example.com', colour='red') }}", ())
            .unwrap_err();
        assert_eq!(error.kind(), ErrorKind::TooManyArguments);
        assert!(error.to_string().contains("colour"), "{error}");
    }

    #[test]
    fn names_a_group_positionally_or_by_keyword() {
        let mut groups = core::Groups::new();
        groups
            .insert("thumbnail", core::Overrides::new().size(Size::new(48).unwrap()))
            .unwrap();
        let mut env = Environment::new();
        register(&mut env, core::Gravatar::default().groups(groups));
        let expected = format!("{SOMEONE}.jpg?s=48&d=mp&r=g");
        assert_eq!(
            env.render_str("{{ gravatar('someone@example.com', 'thumbnail') }}", ())
                .unwrap(),
            expected
        );
        assert_eq!(
            env.render_str(
                "{{ gravatar('someone@example.com', group='thumbnail', size=64) }}",
                ()
            )
            .unwrap(),
            format!("{SOMEONE}.jpg?s=64&d=mp&r=g")
        );
    }

    #[test]
    fn errors_name_the_setting_and_never_the_address() {
        let env = environment();
        for (template, message) in [
            (
                "{{ gravatar('someone@example.com', size=0) }}",
                "the size must be between 1 and 2048 pixels",
            ),
            (
                "{{ gravatar('someone@example.com', size='big') }}",
                "cannot convert string to i64",
            ),
            (
                "{{ gravatar('someone@example.com', fallback='javascript://a/b') }}",
                "the fallback must be a Gravatar keyword",
            ),
            (
                "{{ gravatar('someone@example.com', rating='PG') }}",
                "the maximum rating must be g, pg, r or x",
            ),
            (
                "{{ gravatar('someone@example.com', extension='php') }}",
                "the extension must be jpg, jpeg, png, gif or webp",
            ),
            (
                "{{ gravatar('someone@example.com', group='missing') }}",
                "no Gravatar configuration group is named `missing`",
            ),
            (
                "{{ gravatar('Jane <jane@example.com>') }}",
                "Please specify a valid email address",
            ),
        ] {
            let error = env.render_str(template, ()).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::InvalidOperation, "{template}");
            let detail = error.to_string();
            assert!(detail.contains(message), "{template}: {detail}");
            assert!(!detail.contains("jane"), "{template}: {detail}");
        }
    }
}
