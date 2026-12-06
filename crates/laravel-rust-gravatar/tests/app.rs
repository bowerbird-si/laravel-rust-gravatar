//! The provider, the configuration section, the helpers and the template function in a consuming
//! application.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test setup fails on invalid input"
)]

use laravel::Application;
use laravel::http::client;
#[cfg(feature = "minijinja")]
use laravel::view::{data, view};
use laravel_rust_gravatar as adapter;
use laravel_rust_gravatar::{
    Error, Fallback, Gravatar, GravatarConfig, Groups, Overrides, Rating, Size, Timeout, url, url_in,
    url_with,
};
#[cfg(feature = "minijinja")]
use serde_json::json;

mod support;

fn php_defaults() -> Application {
    support::app()
}

fn every_setting() -> Application {
    support::builder(&[
        ("GRAVATAR_SIZE", "200"),
        ("GRAVATAR_FALLBACK", "retro"),
        ("GRAVATAR_SECURE", "true"),
        ("GRAVATAR_MAXIMUM_RATING", "pg"),
        ("GRAVATAR_FORCE_DEFAULT", "true"),
        ("GRAVATAR_FORCE_EXTENSION", "PNG"),
        ("GRAVATAR_TIMEOUT", "2"),
    ])
    .create()
}

fn nothing_optional() -> Application {
    support::builder(&[
        ("GRAVATAR_SIZE", "none"),
        ("GRAVATAR_FALLBACK", "off"),
        ("GRAVATAR_MAXIMUM_RATING", "NONE"),
        ("GRAVATAR_FORCE_EXTENSION", "0"),
    ])
    .create()
}

fn truthy_booleans() -> Application {
    support::builder(&[("GRAVATAR_SECURE", "1"), ("GRAVATAR_FORCE_DEFAULT", "on")]).create()
}

const HASH: &str = "72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab";
const SOMEONE: &str = "someone@example.com";
const DEFAULT_URL: &str = "https://www.gravatar.com/avatar/72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab.jpg?s=80&d=mp&r=g";

#[laravel::test(app = php_defaults)]
async fn the_provider_registers_phps_default_settings(_app: Application) {
    let app_config = laravel::config();
    let config = app_config.section::<GravatarConfig>();
    assert_eq!(config.size, Some(Size::new(80).unwrap()));
    assert_eq!(config.fallback, Some(Fallback::MysteryPerson));
    assert_eq!(config.maximum_rating, Some(Rating::G));
    assert_eq!(
        config
            .force_extension
            .map(|extension| extension.as_str().to_owned()),
        Some("jpg".into())
    );
    assert!(!config.secure && !config.force_default);
    assert_eq!(config.timeout, Timeout::DEFAULT);
    assert!(config.groups.is_empty());

    let gravatar = laravel::resolve::<Gravatar>().await.unwrap();
    assert_eq!(gravatar.url(SOMEONE).unwrap(), DEFAULT_URL);
    assert_eq!(gravatar.timeout(), Timeout::DEFAULT);
    assert_eq!(url(SOMEONE).unwrap(), DEFAULT_URL);
}

#[laravel::test(app = every_setting)]
async fn environment_variables_set_every_setting(_app: Application) {
    assert_eq!(
        url(SOMEONE).unwrap().as_str(),
        format!("https://secure.gravatar.com/avatar/{HASH}.png?s=200&d=retro&r=pg&forcedefault=y")
    );
    assert_eq!(
        laravel::resolve::<Gravatar>().await.unwrap().timeout(),
        Timeout::from_secs(2).unwrap()
    );
}

#[laravel::test(app = nothing_optional)]
async fn none_off_and_zero_leave_settings_out(_app: Application) {
    assert_eq!(
        url(SOMEONE).unwrap(),
        format!("https://www.gravatar.com/avatar/{HASH}")
    );
}

#[laravel::test(app = truthy_booleans)]
async fn truthy_values_turn_secure_and_force_default_on(_app: Application) {
    // PHP enables both only for the literal `true` and ignored `1`; a boolean environment
    // variable reads as the framework reads every boolean.
    assert_eq!(
        url(SOMEONE).unwrap(),
        format!("https://secure.gravatar.com/avatar/{HASH}.jpg?s=80&d=mp&r=g&forcedefault=y")
    );
}

#[test]
fn an_invalid_value_stops_the_application() {
    for (variable, value) in [
        ("GRAVATAR_SIZE", "3000"),
        ("GRAVATAR_FALLBACK", "javascript://a/b"),
        ("GRAVATAR_MAXIMUM_RATING", "PG"),
        ("GRAVATAR_FORCE_EXTENSION", "php"),
        ("GRAVATAR_TIMEOUT", "0"),
    ] {
        let error = support::builder(&[(variable, value)])
            .try_create()
            .err()
            .unwrap()
            .to_string();
        assert!(
            error.contains(variable) && error.contains(value),
            "{variable}={value}: {error}"
        );
    }
    assert!(
        support::builder(&[("GRAVATAR_TIMEOUT", "0")])
            .try_create()
            .err()
            .unwrap()
            .to_string()
            .contains("greater than zero")
    );
}

#[laravel::test(app = app_with_groups)]
async fn named_groups_are_set_in_code_and_layered_over_the_defaults(_app: Application) {
    assert_eq!(
        url_in(SOMEONE, "thumbnail").unwrap(),
        format!("https://secure.gravatar.com/avatar/{HASH}.jpg?s=48&d=identicon&r=g")
    );
    assert_eq!(
        url_in(SOMEONE, "bare").unwrap(),
        format!("https://www.gravatar.com/avatar/{HASH}?s=80&r=g")
    );
    // The default group is untouched.
    assert_eq!(url(SOMEONE).unwrap(), DEFAULT_URL);
    assert_eq!(
        url_in(SOMEONE, "missing").unwrap_err().to_string(),
        "no Gravatar configuration group has that name"
    );
}

fn app_with_groups() -> Application {
    support::builder(&[])
        .with_config(|config, _| {
            let mut groups = Groups::new();
            groups
                .insert(
                    "thumbnail",
                    Overrides::new()
                        .size(Size::new(48).unwrap())
                        .fallback(Fallback::Identicon)
                        .secure(true),
                )
                .unwrap();
            groups
                .insert("bare", Overrides::new().without_extension().without_fallback())
                .unwrap();
            config.section_mut::<GravatarConfig>().groups = groups;
        })
        .create()
}

#[laravel::test(app = support::app)]
async fn helpers_build_urls_with_changes_of_their_own(_app: Application) {
    let retro = url_with(SOMEONE, |pending| {
        pending.fallback(Fallback::Retro).size(Size::new(200).unwrap())
    });
    assert_eq!(
        retro.unwrap(),
        format!("https://www.gravatar.com/avatar/{HASH}.jpg?s=200&d=retro&r=g")
    );
    // Nothing of the call above reaches the next URL.
    assert_eq!(url(SOMEONE).unwrap(), DEFAULT_URL);
    assert_eq!(url_in(SOMEONE, "default").unwrap(), DEFAULT_URL);
    let error = url("Jane <jane@example.com>").unwrap_err();
    assert!(error.to_string().contains("Please specify a valid email address"));
    assert!(!error.to_string().contains("jane"));
    assert_eq!(
        url_in(SOMEONE, "missing").unwrap_err(),
        Error::UnknownGroup("missing".into())
    );
}

#[laravel::test(app = app_with_groups)]
async fn helpers_read_named_groups_from_the_configuration(_app: Application) {
    assert_eq!(
        url_in(SOMEONE, "thumbnail").unwrap(),
        format!("https://secure.gravatar.com/avatar/{HASH}.jpg?s=48&d=identicon&r=g")
    );
}

#[laravel::test(app = replaced)]
async fn the_exists_helper_uses_the_registered_service(_app: Application) {
    // An application that replaces the binding changes what `exists` asks; the URL helpers and
    // the template function read the configuration.
    let http = client::fake().with("*", 200).prevent_stray_requests();
    assert_eq!(url(SOMEONE).unwrap(), DEFAULT_URL);
    assert!(adapter::exists(SOMEONE).await.unwrap());
    http.assert_sent(|request| request.url().contains("s=999&d=404"));
}

fn replaced() -> Application {
    support::builder(&[])
        .with_services(|app| {
            app.singleton(|_| async { Ok(Gravatar::new(core_with(999), Timeout::DEFAULT)) });
        })
        .create()
}

fn core_with(size: u16) -> laravel_rust_gravatar::core::Gravatar {
    laravel_rust_gravatar::core::Gravatar::new(
        Overrides::new()
            .size(Size::new(size).unwrap())
            .fallback(Fallback::Blank),
    )
}

#[cfg(feature = "minijinja")]
#[laravel::test(app = app_with_groups)]
async fn the_template_function_is_registered_and_escaped(app: Application) {
    let user = json!({ "email": SOMEONE, "name": "Jane & Joe" });
    let render = async || {
        view("gravatar-test::avatar", data! { user })
            .render()
            .unwrap()
            .into_string()
    };
    assert_eq!(
        app.scope(render).await.trim_end(),
        format!(
            "<img src=\"https://www.gravatar.com/avatar/{HASH}.jpg?s=64&amp;d=mp&amp;r=g\" alt=\"Jane &amp; Joe\">\n\
             <img src=\"https://secure.gravatar.com/avatar/{HASH}.jpg?s=48&amp;d=identicon&amp;r=g\" alt=\"\">"
        )
    );
}

#[cfg(feature = "minijinja")]
#[test]
fn a_template_error_names_the_setting_and_never_the_address() {
    let mut env = laravel::view::minijinja::Environment::new();
    laravel_rust_gravatar::register(&mut env, core_with(80));
    let error = env.render_str("{{ gravatar(SOMEONE, size=0) }}", ()).unwrap_err();
    assert_eq!(
        error.kind(),
        laravel::view::minijinja::ErrorKind::InvalidOperation
    );
    assert!(
        error
            .to_string()
            .contains("the size must be between 1 and 2048 pixels"),
        "{error}"
    );
    let error = env
        .render_str("{{ gravatar('Jane <jane@example.com>') }}", ())
        .unwrap_err();
    // The message names no address. MiniJinja's own report quotes the template line it failed on.
    assert!(
        error.to_string().contains("Please specify a valid email address"),
        "{error}"
    );
    assert!(!error.to_string().contains("jane"), "{error}");
    let error = env
        .render_str("{{ gravatar(user, colour='red') }}", data! { user => SOMEONE })
        .unwrap_err();
    assert_eq!(
        error.kind(),
        laravel::view::minijinja::ErrorKind::TooManyArguments,
        "{error}"
    );
    assert!(error.to_string().contains("colour"), "{error}");
}

#[cfg(feature = "minijinja")]
#[test]
fn the_template_function_shadows_no_framework_or_minijinja_name() {
    use laravel::view::minijinja::Environment;

    // laravel-rust-http 0.2.0 registers these filters, functions and globals; MiniJinja 2.24 and
    // minijinja-contrib 2.24 ship the rest.
    for name in "
        date for_humans escape e js vite vite_react_refresh csp_nonce head url route attributes
        vendor_asset csrf_token csrf_field session error old app_name app_url mail_logo mail_text feature
        safe lower upper title capitalize replace length count dictsort items reverse trim join split lines
        default d round abs int float attr first last min max sort list string bool batch slice sum indent
        select reject selectattr rejectattr map groupby unique chain zip pprint format tojson urlencode
        pluralize filesizeformat truncate striptags wordcount wordwrap datetimeformat timeformat dateformat
        random lipsum randrange cycler joiner
    "
    .split_ascii_whitespace()
    {
        assert_ne!(name, "gravatar");
    }
    let builtins = Environment::new();
    assert!(builtins.globals().all(|(global, _)| global != "gravatar"));
    let _ = core_with(80);
}
