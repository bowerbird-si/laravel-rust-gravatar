# Differences from PHP

This page lists every place where the port deliberately differs from `creativeorange/gravatar` 1.0.26, and why.

PHP is the oracle: the tests compare the port with fixtures that the PHP package itself generated. Where the port differs, a test checks the difference and `parity.toml` records it as a `diverged` ability. Under each heading below are the ids of those abilities.

## The fallback no longer leaks between calls

`gravatar.fallback.sticky-state`

PHP stores the fallback on its singleton, `Creativeorange\Gravatar\Gravatar`, as soon as a call sets one, in `fallback()` or in the first `get()`. From then on the stored value is used, so what happens depends on the order of the calls. In a sequence of calls with the shipped defaults: after a `get()`, `exists()` sent `d=mp` instead of `d=404`, so an address without an avatar could look present. After an `exists()`, `get()` sent `d=404` instead of the configured fallback image. An inline fallback passed to a later `get()` was ignored. A later `fallback()` call replaced the stored fallback, or reset it when its value was unknown, so the next call read the configuration again.

Here nothing is stored between calls. `gravatar.fallback(Fallback::Retro)` returns a builder for one URL, and the next call starts from the configuration again.

## A fallback is checked

`gravatar.fallback.invalid`, `gravatar.fallback.404`, `gravatar.fallback.url.scheme`, `gravatar.config.fallback.unvalidated`

| PHP | Here |
| --- | --- |
| `fallback('not-a-fallback')` is silently ignored | `Fallback::parse` returns `Error::InvalidFallback` |
| `fallback('404')`, `fallback('initials')` and `fallback('color')` are ignored; only the configuration may send them | `Fallback::NotFound`, `Fallback::Initials` and `Fallback::Color` work in both places |
| Any word is read as a keyword from the configuration: `'bogus'` is sent as `d=bogus` | The keyword list is closed: PHP's seven, `404`, `initials` and `color`, which Gravatar documents. Any other value is an error |
| A URL may use any scheme: `javascript://a/b`, `file:///etc/passwd`, `ftp:` | A URL is `http` or `https` |
| A URL may carry a user name and password before its host, or a malformed escape such as `%zz` | It may not |
| A configured fallback is sent as it is: `'mm'`, `'MP'`, markup | The configured fallback is checked like the argument of `fallback()` |
| `'mm'` is sent as `mm` from the configuration, and as `mp` from `fallback()` | `mm` is `mp` everywhere |

Gravatar fetches a fallback image over `http` or `https` on the standard port, so a fallback URL needs nothing else. Embedded credentials would reach Gravatar and end up in URLs and logs.

## `exists()` answers or reports an error

`gravatar.exists.transport`, `gravatar.exists.force-default`, `gravatar.exists.status-match`

| PHP | Here |
| --- | --- |
| `@get_headers()`: a `GET` request with no limit of its own, which waited for PHP's `default_socket_timeout` | One `HEAD` request that waits `GRAVATAR_TIMEOUT` seconds |
| Redirects are followed | No redirect is followed and nothing is retried |
| A failed request is `false` | `ExistsError::TimedOut` or `ExistsError::Unreachable` |
| The first status line is searched for the text `200`: `5200` counts as found, and `302` followed by `200` as not found | `200` is `true`, `404` is `false`, anything else is `ExistsError::UnexpectedStatus` |
| The return value is an `int` or `false` | `Result<bool, ExistsError>` |
| With `forceDefault` on, the probe sends `d=404&forcedefault=y` and gets `404` for every address | The probe sends `d=404` without `forcedefault` |

The probe keeps the size, rating, extension and host of the `default` group, as in PHP. Because the rating stays, `false` means that Gravatar has no avatar for the address at that rating: Gravatar answers `404` when the user's image is rated above it.

## Settings are typed

`gravatar.get.group.names`, `gravatar.config.size.range`, `gravatar.config.max-rating.lenient`, `gravatar.config.force-extension.strict`, `gravatar.url.query.empty`, `gravatar.config.bool-truthiness`

| PHP | Here |
| --- | --- |
| Any integer other than `0` is sent as the size: `s=-5`, `s=2049`; `0` leaves `s` out | `Size` is 1 to 2048; anything else is `Error::InvalidSize` |
| An unknown rating such as `PG` or `'zz'` is silently left out | `Error::InvalidRating` |
| `maximumRating => true` sends `r=1` | A rating is one of the four keywords |
| Any string is added to the URL path: `'.png'` gives `..png`, `'<x>'` gives `.<x>` | `Extension` is `jpg`, `jpeg`, `png`, `gif` or `webp` |
| The extension keeps its case: `JPG` | It is written in lower case: `jpg` |
| A URL always has a `?`, even with no parameter after it | The `?` is left out when there is no parameter |
| `secure => 1` and `forceDefault => 'true'` do nothing: only the literal `true` counts | `GRAVATAR_SECURE=1` and `GRAVATAR_FORCE_DEFAULT=on` turn the settings on |

An unknown configuration group threw a `TypeError` in PHP. Here it is `Error::UnknownGroup(name)`.

PHP found a group with `config('gravatar.' . $name)`, so a key with a space in it worked, and a dotted name reached a nested key. A key with a dot in its own name was unreachable. Here a group name is a single name of 1 to 64 ASCII letters, digits, `_` or `-`, and not `default`. A name of another shape is `Error::InvalidGroupName` where it is added and `Error::UnknownGroup` where it is looked up.

## Email addresses follow Laravel for Rust's `email` rule

`gravatar.email.validate`

PHP checks the address with Laravel's `required|email` rule, which uses `egulias/email-validator`. The port uses the check behind `Rule::email()` in Laravel for Rust, so an address the framework accepts in a form is accepted here too.

The rule is stricter than PHP for:

- RFC comments around the local part and the `@` sign
- domain literals such as `[127.0.0.1]` in place of a domain name
- a NUL byte in the address
- a local part longer than 64 bytes, which PHP doesn't limit
- Unicode whitespace in unquoted addresses, including a no-break space or an em space
- a backslash-escaped tab in a quoted local part
- non-punycode domain labels with hyphens in positions three and four, such as `ab--cd`
- a quoted string glued to an unquoted local part, as in `ab."cd"@example.com`

The rule is more permissive than PHP for:

- emoji in the address, including in a quoted local part
- invisible format characters such as a zero-width space or a byte-order mark
- a 63-byte domain label that follows another label: [egulias/EmailValidator#417](https://github.com/egulias/EmailValidator/issues/417)

## Laravel integration

`laravel.provider`

Laravel for Rust has no package discovery and no published configuration files. The application registers `GravatarServiceProvider` in its builder and configures the package with the `GRAVATAR_` environment variables and the `gravatar` configuration section. PHP's `boot()` method, which publishes `config/gravatar.php`, and its `provides()`, which returns an empty array, have no equivalent.

The static facade `Gravatar` becomes the `Gravatar` service, injected into a handler, and four helpers: `url`, `url_in` and `url_with` read the configuration from anywhere in the application, and `exists` uses the registered service. The `gravatar` template function is an addition with no PHP equivalent.
