# 0003: `exists()` sends one HEAD request and reports failures as errors

Date: 2026-12-05

## Context

PHP's `exists()` calls `@get_headers()`: a GET with no limit of its own that follows redirects. It
keeps `forcedefault=y`, so with `forceDefault` on Gravatar answers 404 for every address. It reads only
the first status line, searches it for the text `200`, and returns `int|false`; a failed request is
`false`, the same answer as an address without an avatar.

## Decision

- The probe URL is the `default` group with `d=404` and without `forcedefault`; size, rating,
  extension and host stay.
- The adapter sends `HEAD` through a dedicated `laravel::http::client::Client` that follows no redirect
  and has no transport retry, with a timeout from `GRAVATAR_TIMEOUT` (a validated, positive `Timeout`).
- `core::exists_from_status` maps 200 to `true` and 404 to `false`. Anything else is
  `ExistsError::UnexpectedStatus`; no answer is `TimedOut` or `Unreachable`.
- No error message holds the probe URL: its path is the hash of the email address. The client's
  message has the URL replaced by `Gravatar`.
- Tests use `laravel::http::client::fake()`. A local loopback server checks the transport policy
  itself, because fakes sit in front of it.

## Consequences

- Abilities `gravatar.exists.transport`, `.force-default` and `.status-match` are `diverged`.
- An application can tell "no avatar" from "Gravatar unreachable".
- The framework's HTTP client logs request URLs at debug level, hash included, as for any request;
  the docs say so.
- `exists()` needs an application context, as every use of the framework's HTTP client does.
