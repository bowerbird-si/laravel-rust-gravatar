//! The recipes of `docs/cookbook.md`, compiled and run. Each test is the code of one recipe, with the
//! assertions that show what it does.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test setup fails on invalid input"
)]

use laravel::container::Inject;
use laravel::http::Method;
use laravel::http::client;
use laravel::testing::prelude::*;
#[cfg(feature = "minijinja")]
use laravel::view::data;
#[cfg(feature = "minijinja")]
use laravel::view::minijinja::{Environment, ErrorKind};
use laravel_rust_gravatar::{
    EmailHash, Error, ExistsError, Extension, Fallback, Gravatar, GravatarConfig, GravatarUrl, Overrides,
    Rating, Size, url_in,
};
use laravel_rust_gravatar_core::Gravatar as CoreGravatar;
#[cfg(feature = "minijinja")]
use serde_json::json;

mod support;

const SOMEONE: &str = "someone@example.com";
const HASH: &str = "72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab";
const DEFAULT_URL: &str = "https://www.gravatar.com/avatar/72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab.jpg?s=80&d=mp&r=g";
const PROBE: &str = "https://www.gravatar.com/avatar/72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab.jpg?s=80&d=404&r=g";

// Recipe 1: a framework-free URL builder with typed settings.

/// The profile picture URL for a page header: 200 pixels, a generated pattern for addresses
/// without an avatar, suitable for all audiences up to `pg`, as a PNG.
fn profile_picture(email: &str, pixels: u16) -> Result<GravatarUrl, Error> {
    let gravatar = CoreGravatar::default();
    gravatar
        .with()
        .size(Size::new(pixels)?)
        .fallback(Fallback::Identicon)
        .maximum_rating(Rating::Pg)
        .force_extension(Extension::Png)
        .url(email)
}

#[test]
fn recipe_1_a_framework_free_url_builder() {
    assert_eq!(
        profile_picture(SOMEONE, 200).unwrap(),
        format!("https://www.gravatar.com/avatar/{HASH}.png?s=200&d=identicon&r=pg")
    );

    // Typed settings reject what Gravatar doesn't serve, before any URL exists.
    assert_eq!(profile_picture(SOMEONE, 0), Err(Error::InvalidSize));
    assert_eq!(profile_picture(SOMEONE, 2049), Err(Error::InvalidSize));
    assert_eq!(profile_picture("not an email", 200), Err(Error::InvalidEmail));
    assert_eq!(Fallback::parse("bogus"), Err(Error::InvalidFallback));
    assert_eq!(Extension::parse("PNG"), Ok(Extension::Png));
    assert_eq!(Extension::parse(".png"), Err(Error::InvalidExtension));

    // The address is hashed after ASCII lowercasing, so these are one address.
    assert_eq!(
        profile_picture("Someone@Example.com", 200).unwrap(),
        profile_picture(SOMEONE, 200).unwrap()
    );

    // The one-off changes are not kept: the next call uses the shipped defaults.
    assert_eq!(CoreGravatar::default().url(SOMEONE).unwrap(), DEFAULT_URL);
}

// Recipe 2: a `thumbnail` group, a one-off override and the template function.

fn app_with_thumbnail() -> Application {
    support::builder(&[])
        .with_config(|config, _| {
            let gravatar = config.section_mut::<GravatarConfig>();
            gravatar
                .group(
                    "thumbnail",
                    Overrides::new()
                        .size(Size::new(48).expect("48 is a valid size"))
                        .fallback(Fallback::Identicon),
                )
                .expect("`thumbnail` is a valid group name");
        })
        .create()
}

#[laravel::test(app = app_with_thumbnail)]
async fn recipe_2_a_named_group_and_a_one_off_override_in_rust(_app: Application) {
    // The group, selected by name.
    assert_eq!(
        url_in(SOMEONE, "thumbnail").unwrap(),
        format!("https://www.gravatar.com/avatar/{HASH}.jpg?s=48&d=identicon&r=g")
    );

    // The group with a change of its own on top: the later change wins.
    let gravatar = laravel::resolve::<Gravatar>().await.unwrap();
    let small = gravatar
        .with()
        .group("thumbnail")
        .size(Size::new(32).unwrap())
        .url(SOMEONE)
        .unwrap();
    assert_eq!(
        small,
        format!("https://www.gravatar.com/avatar/{HASH}.jpg?s=32&d=identicon&r=g")
    );

    // Neither call changed the default group or the group itself.
    assert_eq!(gravatar.url(SOMEONE).unwrap(), DEFAULT_URL);
    assert_eq!(
        gravatar.url_in(SOMEONE, "thumbnail").unwrap(),
        format!("https://www.gravatar.com/avatar/{HASH}.jpg?s=48&d=identicon&r=g")
    );
    assert_eq!(
        gravatar.url_in(SOMEONE, "missing"),
        Err(Error::UnknownGroup("missing".into()))
    );
}

#[cfg(feature = "minijinja")]
const AVATARS: &str = "<img src=\"{{ gravatar(user.email, 'thumbnail') }}\" alt=\"\">\n\
                       <img src=\"{{ gravatar(user.email, 'thumbnail', size=32) }}\" alt=\"\">";

#[cfg(feature = "minijinja")]
#[test]
fn recipe_2_the_same_group_and_override_in_a_template() {
    let mut groups = laravel_rust_gravatar::Groups::new();
    groups
        .insert(
            "thumbnail",
            Overrides::new()
                .size(Size::new(48).unwrap())
                .fallback(Fallback::Identicon),
        )
        .unwrap();
    let mut env = Environment::new();
    laravel_rust_gravatar::register(&mut env, CoreGravatar::new(Overrides::new()).groups(groups));
    env.add_template("avatars.html", AVATARS).unwrap();

    let user = json!({ "email": SOMEONE });
    // The function returns a plain string, so the engine escapes the `/` and `&` in the URL.
    assert_eq!(
        env.get_template("avatars.html")
            .unwrap()
            .render(data! { user })
            .unwrap(),
        format!(
            "<img src=\"https:&#x2f;&#x2f;www.gravatar.com&#x2f;avatar&#x2f;{HASH}.jpg?s=48&amp;d=identicon&amp;r=g\" alt=\"\">\n\
             <img src=\"https:&#x2f;&#x2f;www.gravatar.com&#x2f;avatar&#x2f;{HASH}.jpg?s=32&amp;d=identicon&amp;r=g\" alt=\"\">"
        )
    );
}

// Recipe 3: migrate stored MD5 hashes.

/// The avatar URL for a hash that was stored with a user. No address is needed.
fn avatar_for_stored_hash(gravatar: &CoreGravatar, stored: &str) -> Result<GravatarUrl, Error> {
    let hash = EmailHash::from_hex(stored)?;
    Ok(gravatar.url_for_hash(&hash))
}

#[test]
fn recipe_3_stored_md5_hashes() {
    let gravatar = CoreGravatar::default();
    let md5 = "0bc83cb571cd1c50ba520f5fef2337b8";

    // A 32-digit MD5 hash and a 64-digit SHA-256 hash both build a URL.
    assert_eq!(
        avatar_for_stored_hash(&gravatar, md5).unwrap(),
        format!("https://www.gravatar.com/avatar/{md5}.jpg?s=80&d=mp&r=g")
    );
    assert_eq!(avatar_for_stored_hash(&gravatar, HASH).unwrap(), DEFAULT_URL);

    // Upper case is lowercased, so a hash stored either way gives one URL.
    assert_eq!(
        avatar_for_stored_hash(&gravatar, &md5.to_ascii_uppercase()).unwrap(),
        avatar_for_stored_hash(&gravatar, md5).unwrap()
    );

    // Hashing an address and storing the hash is the same as passing the address.
    let hash = EmailHash::of(SOMEONE);
    assert_eq!(gravatar.url_for_hash(&hash), gravatar.url(SOMEONE).unwrap());

    // Anything else is `InvalidHash`, and Debug output never shows a hash.
    let too_long = format!("{md5}0");
    for stored in ["", "not a hash", &md5[..31], too_long.as_str()] {
        assert_eq!(
            avatar_for_stored_hash(&gravatar, stored),
            Err(Error::InvalidHash),
            "{stored}"
        );
    }
    assert_eq!(
        format!("{:?}", EmailHash::from_hex(md5).unwrap()),
        "EmailHash(<32 hexadecimal characters>)"
    );
}

// Recipe 4: `Found`, `Missing` and `Unavailable`.

#[derive(Debug, PartialEq, Eq)]
enum AvatarState {
    /// Gravatar has an avatar for the address at the configured rating.
    Found,
    /// Gravatar answered, and has none at that rating.
    Missing,
    /// Gravatar gave no usable answer: don't treat that as `Missing`.
    Unavailable(String),
}

async fn avatar_state(gravatar: Inject<Gravatar>, email: &str) -> Result<AvatarState, Error> {
    match gravatar.exists(email).await {
        Ok(true) => Ok(AvatarState::Found),
        Ok(false) => Ok(AvatarState::Missing),
        Err(ExistsError::Invalid(error)) => Err(error),
        Err(other) => Ok(AvatarState::Unavailable(other.to_string())),
    }
}

#[laravel::test(app = support::app)]
async fn recipe_4_found_missing_and_unavailable(_app: Application) {
    let service = || async { laravel::resolve::<Gravatar>().await.unwrap() };

    {
        let http = client::fake().with("*", 200).prevent_stray_requests();
        assert_eq!(
            avatar_state(service().await, SOMEONE).await,
            Ok(AvatarState::Found)
        );
        http.assert_sent(|request| request.method() == Method::HEAD && request.url() == PROBE);
        http.assert_sent_count(1);
    }
    {
        let _http = client::fake().with("*", 404).prevent_stray_requests();
        assert_eq!(
            avatar_state(service().await, SOMEONE).await,
            Ok(AvatarState::Missing)
        );
    }
    {
        // A rate limit or an outage is not a missing avatar.
        let _http = client::fake().with("*", 503).prevent_stray_requests();
        assert_eq!(
            avatar_state(service().await, SOMEONE).await,
            Ok(AvatarState::Unavailable(
                "Gravatar answered with HTTP 503 instead of 200 or 404".into()
            ))
        );
    }
    {
        let _http = client::fake()
            .with("*", client::failed_connection())
            .prevent_stray_requests();
        let state = avatar_state(service().await, SOMEONE).await.unwrap();
        let AvatarState::Unavailable(message) = state else {
            panic!("{state:?}")
        };
        assert!(!message.contains(HASH), "{message}");
    }
    {
        // An invalid address is the caller's error, and nothing is sent.
        let http = client::fake().prevent_stray_requests();
        assert_eq!(
            avatar_state(service().await, "not an email").await,
            Err(Error::InvalidEmail)
        );
        http.assert_nothing_sent();
    }
}

// Recipe 5: a one-off fallback never reaches another call or a probe.

#[laravel::test(app = support::app)]
async fn recipe_5_a_one_off_fallback_does_not_leak(_app: Application) {
    let gravatar = laravel::resolve::<Gravatar>().await.unwrap();

    let retro = gravatar.fallback(Fallback::Retro).url(SOMEONE).unwrap();
    assert_eq!(
        retro,
        format!("https://www.gravatar.com/avatar/{HASH}.jpg?s=80&d=retro&r=g")
    );

    // The next URL starts from the configuration again. PHP kept `retro` here.
    assert_eq!(gravatar.url(SOMEONE).unwrap(), DEFAULT_URL);

    // The probe asks for `d=404`, whatever fallback an earlier call used.
    assert_eq!(gravatar.exists_url(SOMEONE).unwrap(), PROBE);
    {
        let http = client::fake().with("*", 404).prevent_stray_requests();
        assert!(!gravatar.exists(SOMEONE).await.unwrap());
        http.assert_sent(|request| request.url() == PROBE);
    }

    // And the probe leaves no fallback behind: PHP's next `get()` sent `d=404` after an `exists()`.
    assert_eq!(gravatar.url(SOMEONE).unwrap(), DEFAULT_URL);

    // `force_default(true)` on one URL doesn't reach the probe either.
    let forced = gravatar.with().force_default(true).url(SOMEONE).unwrap();
    assert!(forced.as_str().ends_with("&forcedefault=y"));
    {
        let http = client::fake().with("*", 200).prevent_stray_requests();
        assert!(gravatar.exists(SOMEONE).await.unwrap());
        http.assert_sent(|request| request.url() == PROBE);
    }
}

// The messages that docs/troubleshooting.md quotes.

#[test]
fn the_error_messages_in_the_troubleshooting_page() {
    assert_eq!(
        Error::InvalidEmail.to_string(),
        "Please specify a valid email address"
    );
    assert_eq!(
        Error::UnknownGroup("x".into()).to_string(),
        "no Gravatar configuration group has that name"
    );
    assert_eq!(
        Error::InvalidFallback.to_string(),
        "the fallback must be a Gravatar keyword or an http or https URL with a path"
    );
    assert_eq!(
        Error::InvalidRating.to_string(),
        "the maximum rating must be g, pg, r or x"
    );
    assert_eq!(
        Error::InvalidSize.to_string(),
        "the size must be between 1 and 2048 pixels"
    );
    assert_eq!(
        Error::InvalidExtension.to_string(),
        "the extension must be jpg, jpeg, png, gif or webp, without the dot"
    );
    assert_eq!(
        Error::InvalidHash.to_string(),
        "the hash must be 32 or 64 hexadecimal characters"
    );
    assert_eq!(
        ExistsError::UnexpectedStatus(429).to_string(),
        "Gravatar answered with HTTP 429 instead of 200 or 404"
    );
}

#[cfg(feature = "minijinja")]
#[test]
fn an_unknown_template_keyword_is_an_error_that_names_it() {
    let mut env = Environment::new();
    laravel_rust_gravatar::register(&mut env, CoreGravatar::default());
    let user = json!({ "email": SOMEONE });
    let error = env
        .render_str("{{ gravatar(user.email, colour='red') }}", data! { user })
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::TooManyArguments, "{error}");
    assert!(error.to_string().contains("colour"), "{error}");
}
