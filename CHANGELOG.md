# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.5.0] - 2026-12-27

Requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Migration from 0.4
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
laravel-rust-gravatar = "0.4"
```

After:

```toml
[dependencies]
oxblade = "0.9"
laravel-rust = "0.7"
laravel-rust-gravatar = "0.5"
```

If you use only `laravel-rust-gravatar-core`, update it to `"0.5"`. The core crate remains independent of Laravel.

## [0.4.0] - 2026-12-22

Requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.3

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
laravel-rust-gravatar = "0.3"
```

After:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
laravel-rust-gravatar = "0.4"
```

If you use only `laravel-rust-gravatar-core`, update it to `"0.4"`. The core crate remains independent of Laravel.

## [0.3.0] - 2026-12-17

Requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.6"
laravel-rust = "0.3"
laravel-rust-gravatar = "0.2"
```

After:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
laravel-rust-gravatar = "0.3"
```

If you use only `laravel-rust-gravatar-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.2] - 2026-12-13

### Changed

- Tighten fallback URL documentation and parity notes to describe only this package's validation rules.

## [0.2.1] - 2026-12-13

### Added

- Shared PHP conformance cases for consecutive domain hyphens, a quoted emoji local part,
  em spaces and control characters.

## [0.2.0] - 2026-12-11

### Changed

- **Breaking:** the Laravel adapter requires `laravel-rust` 0.3 and the optional Blade integration requires `oxblade` 0.6 and `oxblade-laravel` 0.6. The core crate remains framework-free.

### Migration from 0.1

Update your adapter dependency and Laravel version together. If your application declares Blade dependencies directly, update those to 0.6 as well. If you depend directly on `laravel-rust-gravatar-core`, use version 0.2.

Before:

```toml
[dependencies]
laravel-rust-gravatar = "0.1"
laravel-rust = "0.2"
oxblade = ">=0.3.4, <0.4"
oxblade-laravel = ">=0.3.4, <0.4"
```

After:

```toml
[dependencies]
laravel-rust-gravatar = "0.2"
laravel-rust = "0.3"
oxblade = "0.6"
oxblade-laravel = "0.6"
```

Keep `features = ["oxblade"]` on the adapter if you use Blade. MiniJinja remains the default.

## [0.1.1] - 2026-12-06

### Added

- Optional `oxblade` feature with a `gravatar()` URL helper and an escaped `<x-gravatar>` image
  component. `GravatarServiceProvider` registers both with Oxblade using the app's configuration.
  The default features are unchanged.

### Changed

- The shared PHP conformance fixture now records the same unknown-group result for dotted group
  names in the Rust and Go ports. Rust's behavior is unchanged.

## [0.1.0] - 2026-12-05

First release, as an alpha: the API may still change before 1.0. A Rust port of
[`creativeorange/gravatar`](https://github.com/brainpink/gravatar) 1.0.26 for Laravel for Rust. The
adapter needs `laravel-rust` 0.2; the core has no framework dependency. Minimum Rust 1.99.

### Added

- `laravel-rust-gravatar-core`: Gravatar image URLs without a framework. A `Gravatar` holds the
  `default` settings and named groups; `url`, `url_in`, `with` and `fallback` build URLs; every
  setting is typed (`Size`, `Rating`, `Fallback`, `FallbackUrl`, `Extension`). Email addresses are
  checked with Laravel for Rust's `email` rule and hashed with SHA-256 as PHP does.
- `laravel-rust-gravatar`: `GravatarServiceProvider` reads the `gravatar` configuration from
  `GRAVATAR_*` environment variables with PHP's shipped defaults, registers the `Gravatar` service and,
  with the default `minijinja` feature, the `gravatar` template function. Named groups are set in code.
- `Gravatar::exists(email)` sends one `HEAD` request with `d=404`, follows no redirect, waits
  `GRAVATAR_TIMEOUT` seconds and returns `Result<bool, ExistsError>`. The helper `exists` resolves the
  registered service anywhere in the application; `url`, `url_in` and `url_with` read the
  configuration there.
- The PHP oracle in `conformance/`: 404 cases run through `creativeorange/gravatar` 1.0.26 itself,
  with the real `exists()` intercepted so no case touches the network, and `differences.json`
  recording every deliberate difference shared with the Go port.

### Different from PHP

- PHP's singleton remembered the last fallback and leaked it into later calls. With the shipped
  defaults, in a sequence of calls, a later `exists()` sent `d=mp` instead of `d=404`, so an address
  without an avatar could look present; a later `fallback()` call replaced or reset the stored value.
  Nothing is stored between calls.
- A fallback is validated in configuration as well as in `fallback()`: one of the keywords Gravatar
  documents (PHP's seven, `404`, `initials`, `color`; `mm` is read as `mp`) or an `http`/`https` URL
  with a host, a path and no user information.
- Group names are single names of 1 to 64 ASCII letters, digits, `_` or `-`, and not `default`. PHP
  found a group with `config('gravatar.' . $name)`, so a key with a space in it worked and a dotted
  name reached a nested key.
- `Debug` of an `EmailHash` or a `GravatarUrl` shows `<hash>` in place of the hash. An error message,
  and the `Debug` output of an error, never repeats a group name.
- A quoted string glued to an unquoted local part (`ab."cd"@example.com`) is an invalid address, as
  it is for the `email` rule of Laravel for Rust; PHP accepted it.
- Sizes are 1 to 2048 pixels, ratings one of the four keywords, and file extensions one of five image
  formats in lower case. Invalid values are errors instead of silent omissions or broken URLs.
- A URL without query parameters has no trailing `?`.
- An unknown configuration group is `Error::UnknownGroup` instead of a PHP `TypeError`.
- `exists()` sends `HEAD` with `d=404` and without `forcedefault`; `200` is `true`, `404` is `false`.
