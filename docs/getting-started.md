# Getting started

This page adds the package to an application, registers its service provider and builds a first Gravatar URL.

## Install

```sh
cargo add laravel-rust-gravatar
```

This adds `laravel-rust-gravatar = "0.1"` to `Cargo.toml`.

## Register the provider

In `src/app.rs`, add `GravatarServiceProvider` to the application builder:

```rust
use laravel::Application;
use laravel_rust_gravatar::GravatarServiceProvider;

let _builder = Application::configure().with_providers(|providers| {
    providers.add(GravatarServiceProvider);
});
```

The provider reads the `gravatar` configuration from the environment, with PHP's shipped settings as defaults. It registers the `Gravatar` service, the `gravatar` MiniJinja function (with the default `minijinja` feature), and—when the optional `oxblade` feature is enabled alongside `BladeServiceProvider`—the Blade `gravatar()` helper and `<x-gravatar>` component. See [Templates](templates.md#blade-oxblade).

## Build a URL

Inject the `Gravatar` service and call `url` with the user's address. In the examples in this guide, `gravatar` is the service and `email` holds the address:

```rust
use laravel::container::Inject;
use laravel_rust_gravatar::Gravatar;

async fn avatar(gravatar: Inject<Gravatar>, email: &str) -> laravel::Result<String> {
    // PHP: Gravatar::get($email)
    Ok(gravatar.url(email)?.into_string())
}
```

That returns:

```text
https://www.gravatar.com/avatar/<hash>.jpg?s=80&d=mp&r=g
```

`<hash>` is the SHA-256 hash of the trimmed, lowercased address, so the address itself never reaches the browser. An invalid address is `Error::InvalidEmail`, where PHP throws `InvalidEmailException`.

To change settings for one URL, chain them on `with()`:

```rust
use laravel_rust_gravatar::{Fallback, Size};

let size = Size::new(200)?;
let url = gravatar.with().size(size).fallback(Fallback::Retro).url(email)?;
// https://www.gravatar.com/avatar/<hash>.jpg?s=200&d=retro&r=g
```

The changes apply to that URL only. The next call starts from the configuration again.

## Without the framework

`laravel-rust-gravatar-core` builds the same URLs without an application. Use it on its own, or through `laravel_rust_gravatar::core`, which re-exports it:

```rust
use laravel_rust_gravatar_core::{Fallback, Gravatar, Size};

let gravatar = Gravatar::default();
let size = Size::new(200)?;
let url = gravatar.with().size(size).fallback(Fallback::Retro).url(email)?;
```

`Gravatar::default()` uses PHP's shipped settings. The core crate has no `exists()`: that needs the framework's HTTP client.

## Where to go from here

[Building URLs](urls.md) covers every setting, [Configuration](configuration.md) the environment variables and named groups, and [Templates](templates.md) avatar rendering in MiniJinja and Blade.
