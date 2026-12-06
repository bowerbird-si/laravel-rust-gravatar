# Cookbook

Five complete recipes for building Gravatar URLs and probing for avatars, each backed by a test that runs in CI.

The code of every recipe is in [`crates/laravel-rust-gravatar/tests/cookbook.rs`](https://github.com/bowerbird-si/laravel-rust-gravatar/blob/main/crates/laravel-rust-gravatar/tests/cookbook.rs), with the assertions that show what it returns. The snippets here leave out the test setup. In them, `email` holds the address and `gravatar` is the service, as in the rest of the guide.

## 1. A URL builder with no framework {#framework-free}

Use the core crate when code has no application: a command-line tool, a worker or a library. `laravel-rust-gravatar-core` has no framework and no HTTP client, and the typed settings reject what Gravatar doesn't serve before any URL exists:

```rust
use laravel_rust_gravatar_core::{Error, Extension, Fallback, Gravatar, GravatarUrl, Rating, Size};

fn profile_picture(email: &str, pixels: u16) -> Result<GravatarUrl, Error> {
    let gravatar = Gravatar::default();
    gravatar
        .with()
        .size(Size::new(pixels)?)
        .fallback(Fallback::Identicon)
        .maximum_rating(Rating::Pg)
        .force_extension(Extension::Png)
        .url(email)
}
```

`profile_picture(email, 200)` returns:

```text
https://www.gravatar.com/avatar/<hash>.png?s=200&d=identicon&r=pg
```

A size of `0` or `2049` is `Error::InvalidSize`, an address that isn't valid is `Error::InvalidEmail`, and `Fallback::parse("bogus")` is `Error::InvalidFallback`. `Gravatar::default()` uses PHP's shipped settings, and nothing the builder is given for one URL stays on it: the next call to `url(email)` starts from those settings again.

## 2. A thumbnail group and a one-off override {#thumbnail-group}

A group is a set of settings that every avatar of one kind shares. Add it in `with_config`, then select it by name:

```rust
use laravel::Application;
use laravel_rust_gravatar::{Fallback, GravatarConfig, GravatarServiceProvider, Overrides, Size};

let _builder = Application::configure()
    .with_providers(|providers| {
        providers.add(GravatarServiceProvider);
    })
    .with_config(|config, _| {
        let gravatar = config.section_mut::<GravatarConfig>();
        gravatar
            .group(
                "thumbnail",
                Overrides::new().size(Size::new(48).expect("48 is a valid size")).fallback(Fallback::Identicon),
            )
            .expect("`thumbnail` is a valid group name");
    });
```

In Rust, `url_in` reads the group, and `with()` puts a change of one URL on top of it. The later change wins:

```rust
let thumbnail = gravatar.url_in(email, "thumbnail")?;
// https://www.gravatar.com/avatar/<hash>.jpg?s=48&d=identicon&r=g

let smaller = gravatar.with().group("thumbnail").size(Size::new(32)?).url(email)?;
// https://www.gravatar.com/avatar/<hash>.jpg?s=32&d=identicon&r=g
```

In a MiniJinja template, the group is the second argument and a keyword is the override:

```jinja
<img src="{{ gravatar(user.email, 'thumbnail') }}" alt="">
<img src="{{ gravatar(user.email, 'thumbnail', size=32) }}" alt="">
```

The first image renders `https:&#x2f;&#x2f;www.gravatar.com&#x2f;avatar&#x2f;<hash>.jpg?s=48&amp;d=identicon&amp;r=g`: the engine escapes the `/` and `&` of a plain string, and the browser reads the entities back as the real URL. Neither override changes the group or the default settings, and an unknown group name is `Error::UnknownGroup` in Rust and a render error in the template.

## 3. Migrating stored hashes {#stored-hashes}

When an older application stored a Gravatar hash with each user, build the URL from the hash. No address is needed. `EmailHash::from_hex` accepts the 32-digit MD5 hash those applications stored and the 64-digit SHA-256 hash, in either letter case:

```rust
use laravel_rust_gravatar::{EmailHash, Error, GravatarUrl};

fn avatar_for_stored_hash(gravatar: &laravel_rust_gravatar::core::Gravatar, stored: &str) -> Result<GravatarUrl, Error> {
    let hash = EmailHash::from_hex(stored)?;
    Ok(gravatar.url_for_hash(&hash))
}
```

With PHP's shipped settings, a stored MD5 hash gives `https://www.gravatar.com/avatar/<md5>.jpg?s=80&d=mp&r=g`. Upper case is lowercased, so a hash stored either way gives one URL. A string of another length or with a character that isn't hexadecimal is `Error::InvalidHash`. To store a new hash, `EmailHash::of(email)` hashes an address without validating it, and `url_for_hash` builds the same URL as `url(email)`.

The `Debug` output of an `EmailHash` shows only the hash length (for example `EmailHash(<32 hexadecimal characters>)` for MD5 or `<64 …>` for SHA-256), never the hash value, so logging `{hash:?}` keeps it redacted. `as_str()` and `Display` show the value.

## 4. Found, missing or unavailable {#exists-states}

`exists()` returns `Ok(false)` only when Gravatar answered `404`. Everything else that stops it from answering is an error, so an application can show three states instead of two:

```rust
use laravel::container::Inject;
use laravel_rust_gravatar::{Error, ExistsError, Gravatar};

enum AvatarState {
    Found,
    Missing,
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
```

`ExistsError` is `#[non_exhaustive]`, so the last arm covers `TimedOut`, `Unreachable`, `UnexpectedStatus` and any variant a later version adds. An invalid address is the caller's error and nothing is sent.

Test it with the framework's HTTP fake, which answers `exists()` and keeps the test off the network:

```rust
use laravel::http::Method;
use laravel::http::client;

let http = client::fake().with("*", 200).prevent_stray_requests();
assert!(matches!(avatar_state(gravatar, email).await, Ok(AvatarState::Found)));
http.assert_sent(|request| request.method() == Method::HEAD && request.url().ends_with("?s=80&d=404&r=g"));
http.assert_sent_count(1);
```

A fake that answers `404` gives `Missing`. A fake that answers `503`, or `client::failed_connection()`, gives `Unavailable`; its message holds no hash, because no `ExistsError` carries the probe URL. Probe once when something changes, such as when a user saves their address. A list of avatars needs only the URL, and a fallback image already covers an address without an avatar.

## 5. A one-off fallback does not leak {#no-leak}

PHP stores the fallback on its singleton, so a call that sets one changes later calls. This test shows that none of that happens here, in the order PHP got wrong:

```rust
let retro = gravatar.fallback(Fallback::Retro).url(email)?;
// https://www.gravatar.com/avatar/<hash>.jpg?s=80&d=retro&r=g

// The next URL starts from the configuration again.
let default = gravatar.url(email)?;
// https://www.gravatar.com/avatar/<hash>.jpg?s=80&d=mp&r=g

// The probe asks for d=404, whatever an earlier call used.
let probe = gravatar.exists_url(email)?;
// https://www.gravatar.com/avatar/<hash>.jpg?s=80&d=404&r=g
```

The test asserts all three URLs, sends a faked `exists()` and checks that the request is the probe URL above, then builds `url(email)` again and finds the default. It also checks `force_default(true)` on a service: the probe leaves `forcedefault` out. If a later change stores state between calls, this recipe's test fails.

## 6. Render avatars in Oxblade views {#blade-avatars}

With the optional `oxblade` feature enabled, register `blade::register(builder, gravatar)` for standalone Oxblade (or add `GravatarServiceProvider` alongside `BladeServiceProvider` in Laravel) to expose `<x-gravatar>` and `gravatar()` with your named groups:

```rust
use laravel_rust_gravatar::{Groups, Overrides, Size, blade, core};
use oxblade::{engine::Environment, loader::MemoryLoader, value::{Value, ValueMap}};

let mut groups = Groups::new();
groups.insert("thumbnail", Overrides::new().size(Size::new(48)?))?;

let env = blade::register(
    Environment::builder(MemoryLoader::new()),
    core::Gravatar::default().groups(groups),
).build();

let html = env.render_str(
    r#"<x-gravatar :email="email" group="thumbnail" default="retro" rating="pg" alt="Profile photo" class="avatar" loading="lazy" />"#,
    ValueMap::from([("email".into(), Value::string(email))]),
)?;
```

This produces an escaped `<img>` tag using the `thumbnail` group's 48px size with per-tag overrides for `default` and `rating`, and forwards scalar attributes like `class` and `loading` (`crates/laravel-rust-gravatar/tests/blade.rs` tests this flow end to end, including attribute filtering and Laravel provider registration).

## See also

[Building URLs](urls.md) covers every setting, [Templates](templates.md) both MiniJinja and Oxblade helpers, [Checking for an avatar](exists.md) the probe and its privacy, and [Troubleshooting](troubleshooting.md) every error message.
