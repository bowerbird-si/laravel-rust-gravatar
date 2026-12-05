# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.1.0] - 2026-12-05

### Added

- The package scaffold.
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
- record the exists, keyword and hash cases for both ports
- add the Laravel service provider, service and template function
- add laravel-rust-gravatar-core
- add the PHP oracle and its fixtures

### Changed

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
- URL helpers read the configuration and need no await

### Fixed

- keep group names out of errors and test a dotted name where it is looked up
- close the fallback keyword list and keep hashes out of diagnostics
