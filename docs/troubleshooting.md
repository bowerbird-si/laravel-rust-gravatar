# Troubleshooting

Find the error message you got, what causes it and the change that fixes it, for URLs, configuration, templates and `exists()`.

## Errors from building a URL

Every method that builds a URL returns `Result<_, Error>`. The `Error` messages never contain the email address:

| Error | Message | Cause and fix |
| --- | --- | --- |
| `InvalidEmail` | Please specify a valid email address | The address failed validation **as submitted**, before it is trimmed or lowercased, so a stray space is an error. Validate with the framework's `email` rule first, or trim the input. |
| `UnknownGroup(name)` | no Gravatar configuration group has that name | No group with that name was added in `with_config`. The field holds the name; the message doesn't repeat it. |
| `InvalidGroupName(name)` | that is not a valid Gravatar configuration group name: use 1 to 64 ASCII letters, digits, `_` or `-`, and not `default` | `GravatarConfig::group` or `Groups::insert` was given a name with a space, a dot or more than 64 characters, or `default`. |
| `InvalidFallback` | the fallback must be a Gravatar keyword or an http or https URL with a path | The value is not one of the keywords, or the URL has no path, no host, user information or a scheme other than `http` and `https`. Keywords are case-sensitive: `MP` is an error and `mm` is `mp`. |
| `InvalidRating` | the maximum rating must be g, pg, r or x | Ratings are lower case: `PG` is an error. |
| `InvalidSize` | the size must be between 1 and 2048 pixels | A size of `0`, above 2048, or not a number. |
| `InvalidExtension` | the extension must be jpg, jpeg, png, gif or webp, without the dot | `.png` and `php` are errors. `Extension::parse` accepts the five names in any letter case. |
| `InvalidHash` | the hash must be 32 or 64 hexadecimal characters | `EmailHash::from_hex` got a string of another length or with a character that isn't hexadecimal. |

`Error` and `ExistsError` are non-exhaustive: match them with a final `_` arm.

## Errors from `exists()`

`exists()` returns `Result<bool, ExistsError>`. A failed request is never `false`:

| Error | Message | Cause and fix |
| --- | --- | --- |
| `Invalid(Error)` | The message of the inner `Error`, usually `InvalidEmail` | The address isn't valid, and nothing was sent. |
| `TimedOut(Timeout)` | Gravatar did not answer within 5s | No answer within `GRAVATAR_TIMEOUT`. Raise it only for a slow network; the probe waits that long for every call. |
| `Unreachable(message)` | The HTTP client's message, without the URL | No connection, or a DNS or TLS failure. Check that the host can reach `www.gravatar.com` (or `secure.gravatar.com`) on port 443. |
| `UnexpectedStatus(status)` | Gravatar answered with HTTP 429 instead of 200 or 404 | Any status other than `200` and `404`: a rate limit, an outage, or a redirect. The probe follows no redirect and retries nothing, so decide in your code when to try again. |

[Found, missing or unavailable](cookbook.md#exists-states) turns these into three states for a page.

## The probe answers `404` for an address with an avatar

`exists()` keeps the configured rating. Gravatar answers `404` when the user's image is rated above `GRAVATAR_MAXIMUM_RATING`, so `Ok(false)` means no avatar at that rating, not none at all. If an application shows `pg` images, probe with `GRAVATAR_MAXIMUM_RATING=pg`, or build the URL and let Gravatar serve the fallback.

## The application won't start

A value a setting can't hold stops the application, with a message that names the variable and the value:

```text
`GRAVATAR_SIZE` is set to `3000`, which is invalid: the size must be between 1 and 2048 pixels
```

| Variable | Valid values |
| --- | --- |
| `GRAVATAR_SIZE` | 1 to 2048, or `none` |
| `GRAVATAR_FALLBACK` | A keyword, an `http` or `https` URL with a path, or `none` |
| `GRAVATAR_MAXIMUM_RATING` | `g`, `pg`, `r`, `x` (in lower case) or `none` |
| `GRAVATAR_FORCE_EXTENSION` | `jpg`, `jpeg`, `png`, `gif`, `webp` or `none` |
| `GRAVATAR_SECURE`, `GRAVATAR_FORCE_DEFAULT` | `true`, `1`, `on`, `yes`, `false`, `0`, `off` or `no` |
| `GRAVATAR_TIMEOUT` | A whole number of seconds above zero |

`GRAVATAR_TIMEOUT=0` is an error because zero would make the probe wait forever; it does not clear the timeout.

## `none`, `off` and `0` against leaving a variable out

A variable that isn't set keeps PHP's shipped value, so an unset `GRAVATAR_SIZE` is `80` and an unset `GRAVATAR_FALLBACK` is `mp`. To leave a parameter out of the URL, set the variable to `none`, `off` or `0`:

```dotenv
GRAVATAR_SIZE=none
GRAVATAR_FORCE_EXTENSION=0
```

That removes `s=` and the file extension, and Gravatar serves its own defaults. This applies to the size, fallback, rating and extension only. The two booleans read `0` and `off` as `false`, and the timeout reads `0` as an error.

## A template says an argument is unknown

The `gravatar` function takes the address, an optional group and the keywords `group`, `size`, `fallback`, `rating`, `secure`, `force_default` and `extension`. A spelling it doesn't know, such as `colour='red'` or `max_rating='pg'`, is a render error that names the keyword, with the template line MiniJinja adds. An invalid value, such as `size=0`, is a render error too, and its message never contains the address.

Inside a template, `none` leaves a setting out and omitting a keyword keeps the configured value:

```jinja
{{ gravatar(user.email, size=none) }}
```

## `<x-gravatar>` rejects an attribute or prop in Blade

With the optional `oxblade` feature enabled, `<x-gravatar>` checks props and forwarded attributes at render time:

- Use `default="..."` (not `fallback="..."`) for a fallback keyword or HTTP(S) URL; `size` accepts `1` to `2048` and `rating` accepts `g`, `pg`, `r`, or `x`.
- Attribute names starting with `on` (case-insensitive) are rejected to block inline JavaScript event handlers, and `src` and `srcset` are reserved so forwarded attributes cannot replace the generated Gravatar URL.
- Forwarded attributes must be scalars (strings, numbers, or booleans); arrays and objects fail with a render error.
- `{!! gravatar(email) !!}` is rejected because `gravatar()` returns a plain string rather than trusted HTML; use escaped `{{ gravatar(email) }}` inside `src="..."` or render `<x-gravatar>` directly.

## `&amp;` in the rendered URL

MiniJinja and escaped Blade echoes (`{{ gravatar(...) }}`) escape the `&` between parameters because the helper returns a plain string and the template is HTML. That is correct inside `src="..."`, and the browser reads it as `&`. Don't pass the result through `|safe`, `{!! ... !!}`, or unescape it. Use `gravatar.url(email)` in Rust when you need the plain string, for a JSON response for example.

## The hash shows up in a log or trace

An image URL holds the SHA-256 hash of the address, and the same hash is in every URL for that address. `Debug` output of a `GravatarUrl` or an `EmailHash` hides it, while `Display`, `as_str()` and `into_string()` show it. Three places need care:

- Log `{url:?}` and not `{url}` when you must log a URL.
- `exists()` sends through the framework's HTTP client, which records each request on the `http_client` tracing span (the `url` and `url.full` fields) and in a debug log line, all on the `laravel::http::client` target. It hides the query string and keeps the path, which is where the hash is. An application that exports those spans or enables that target's debug level writes the hash there; filter that target out if the hash must not be stored.
- A deterministic hash can be matched against a known address by hashing it. The hash hides the address from a reader, but it doesn't stop someone who already has the address.

[Errors and privacy](exists.md#errors-and-privacy) has the details.

## Next steps

- [Getting started](getting-started.md) — install the crate and configure `GravatarServiceProvider`.
- [Configuration](configuration.md) — environment variables and named groups.
- [Templates](templates.md) — MiniJinja and Oxblade `<x-gravatar>` rules.
- [Migrating from PHP](migrating-from-php.md) — map `creativeorange/gravatar` calls to Rust.
