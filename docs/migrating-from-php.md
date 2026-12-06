# Migrating from PHP

This page maps each call of the PHP package `creativeorange/gravatar` to its equivalent in this port.

In the Rust column, `gravatar` is the injected `Gravatar` service and `email` holds the address. `?` stands for your error handling: building a URL returns `laravel_rust_gravatar::Error`, and `exists()` returns `ExistsError`.

## Before and after

PHP (`creativeorange/gravatar`):

```php
$url = Gravatar::fallback('retro')->get($email, ['size' => 200]);
$hasAvatar = Gravatar::exists($email);
```

Rust (`laravel-rust-gravatar`):

```rust
use laravel_rust_gravatar::{Fallback, Size};

let url = gravatar
    .fallback(Fallback::Retro)
    .size(Size::new(200)?)
    .url(email)?;
let has_avatar = gravatar.exists(email).await?;
```

## Installation and configuration

| PHP | Rust |
| --- | --- |
| `composer require creativeorange/gravatar` | `cargo add laravel-rust-gravatar` |
| Package discovery registers the provider | `providers.add(GravatarServiceProvider)` in `src/app.rs` |
| `php artisan vendor:publish` and `config/gravatar.php` | Environment variables and the `gravatar` configuration section; see [Configuration](configuration.md) |
| `'size' => 80` in the `default` group | `GRAVATAR_SIZE=80` |
| `'fallback' => 'mp'` | `GRAVATAR_FALLBACK=mp` |
| `'secure' => true` | `GRAVATAR_SECURE=true` |
| `'maximumRating' => 'pg'` | `GRAVATAR_MAXIMUM_RATING=pg` |
| `'forceDefault' => true` | `GRAVATAR_FORCE_DEFAULT=true` |
| `'forceExtension' => 'jpg'` | `GRAVATAR_FORCE_EXTENSION=jpg` |
| `'small-secure' => ['size' => 30, 'secure' => true]` | `config.section_mut::<GravatarConfig>().group("small-secure", overrides)` in `with_config`, where `overrides` is an `Overrides` built beforehand. A group name is one word of letters, digits, `_` or `-`; see [Named groups](configuration.md#named-groups) |

## Building URLs

| PHP | Rust |
| --- | --- |
| `Gravatar::get($email)` | `gravatar.url(email)?` |
| `Gravatar::get($email, 'thumbnail')` | `gravatar.url_in(email, "thumbnail")?` |
| `Gravatar::get($email, ['size' => 200])` | `gravatar.with().size(Size::new(200)?).url(email)?` |
| `Gravatar::fallback('retro')->get($email)` | `gravatar.fallback(Fallback::Retro).url(email)?` |
| `Gravatar::fallback('retro')->get($email, ['size' => 64])` | `gravatar.fallback(Fallback::Retro).size(Size::new(64)?).url(email)?` |
| `Gravatar::get($email, ['fallback' => 'https://example.com/a.jpg'])` | `gravatar.with().fallback(Fallback::parse("https://example.com/a.jpg")?).url(email)?` |
| `Gravatar::get($email, ['forceExtension' => null])` | `gravatar.with().without_extension().url(email)?` |
| `Gravatar::get($email, ['size' => 0])` | `gravatar.with().without_size().url(email)?` |
| `InvalidEmailException` | `Err(Error::InvalidEmail)` |
| A `TypeError` for an unknown group | `Err(Error::UnknownGroup(name))` |

Outside a handler, where PHP calls the facade, the helpers read the application's configuration: `laravel_rust_gravatar::url(email)?`, `url_in(email, "thumbnail")?` and `url_with(email, |pending| pending.fallback(Fallback::Retro))?`.

Every setting is typed: `Size`, `Rating`, `Fallback` and `Extension` are checked when they are built, so a wrong value is an error where it is written, not a broken URL.

## Checking for an avatar

| PHP | Rust |
| --- | --- |
| `Gravatar::exists($email)` returns a truthy `int` or `false` | `gravatar.exists(email).await` returns `Result<bool, ExistsError>` |
| A failed request is `false` | `Err(ExistsError::TimedOut(…))` or `Err(ExistsError::Unreachable(…))` |
| A status line without the text `200` is `false` | `404` is `false`; any other status but `200` is `Err(ExistsError::UnexpectedStatus(status))` |

## Templates

| PHP Blade | MiniJinja (`minijinja` default) | Oxblade (`features = ["oxblade"]`) |
| --- | --- | --- |
| `{{ Gravatar::get($email) }}` | `{{ gravatar(user.email) }}` | `{{ gravatar(email) }}` |
| `{{ Gravatar::get($email, 'thumbnail') }}` | `{{ gravatar(user.email, 'thumbnail') }}` | `{{ gravatar(email, 'thumbnail') }}` |
| `<img src="{{ Gravatar::get($email, ['size' => 64]) }}" alt="Avatar">` | `<img src="{{ gravatar(user.email, size=64) }}" alt="Avatar">` | `<x-gravatar :email="email" size="64" alt="Avatar" />` |

In Oxblade, the `gravatar(email, group?)` helper accepts only positional arguments and returns plain text; use `<x-gravatar>` props (`group`, `size`, `default`, `rating`, `alt`) for per-image overrides (note that the fallback prop is named `default` on `<x-gravatar>`, matching Gravatar's `d=` parameter, and `fallback` in MiniJinja). See [Templates](templates.md).

## What reads the same but isn't

- `fallback()` applies to one URL here. In PHP it applied to every later call on the singleton.
- `'mm'` from configuration is sent as `mp`, as it already was from `fallback()`.
- A fallback URL must be `http` or `https`.
- An address is checked with Laravel for Rust's `email` rule, not with `egulias/email-validator`.

[Differences from PHP](differences.md) lists every difference with its reason.

## Next steps

- [Getting started](getting-started.md) — install the crate and register `GravatarServiceProvider`.
- [Building URLs](urls.md) — typed `Size`, `Rating`, `Fallback`, and `Extension` options.
- [Templates](templates.md) — MiniJinja `gravatar(...)` and Oxblade `<x-gravatar>` usage.
- [Cookbook](cookbook.md) — tested recipes for routes, groups, probes, and Blade templates.
- [Troubleshooting](troubleshooting.md) — error variants, HTTP probe failures, and privacy notes.
