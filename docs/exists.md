# Checking for an avatar

This page shows how to ask Gravatar whether an address has an avatar, what the probe sends, and how to fake it in tests.

## Call `exists`

```rust
use laravel::container::Inject;
use laravel_rust_gravatar::Gravatar;

async fn has_avatar(gravatar: Inject<Gravatar>, email: &str) -> laravel::Result<bool> {
    // PHP: Gravatar::exists($email)
    Ok(gravatar.exists(email).await?)
}
```

`laravel_rust_gravatar::exists(email).await` does the same from anywhere inside the application.

## What the probe sends

`exists()` sends one `HEAD` request, the probe, to the URL of the `default` group with `d=404` and without `forcedefault`:

```text
HEAD https://www.gravatar.com/avatar/<hash>.jpg?s=80&d=404&r=g
```

The size, rating, extension and host stay as configured, as in PHP. To see the probe URL without sending it, call `gravatar.exists_url(email)`.

| Answer | Result |
| --- | --- |
| `200` | `Ok(true)`: the address has an avatar. |
| `404` | `Ok(false)`: it has no avatar at the probe's rating. |
| Any other status, a redirect or a rate limit included | `Err(ExistsError::UnexpectedStatus(status))` |
| No answer within `GRAVATAR_TIMEOUT` | `Err(ExistsError::TimedOut(timeout))` |
| No connection, a DNS or TLS failure | `Err(ExistsError::Unreachable(message))` |
| An invalid address | `Err(ExistsError::Invalid(Error::InvalidEmail))`, and nothing is sent |

Because the probe keeps the configured rating, `false` means that Gravatar has no avatar for the address at that rating: it answers `404` when the user's image is rated above it.

The probe follows no redirect and retries nothing. A failed request is an error, never `false`: an address without an avatar and a Gravatar that can't be reached are different things to an application. PHP returned `false` for both.

## Errors and privacy

The probe sends Gravatar the hash of the address, not the address itself. The hash is deterministic: it is the SHA-256 of the trimmed, lowercased address, the same value as in every image URL for that address. It can't be reversed, but it can be matched to an address that someone already has, by hashing it. [Gravatar's documentation](https://docs.gravatar.com/sdk/images/) describes the flow with a SHA-256 hash of the address, as this package builds it.

No error message contains the probe URL, because its path holds that hash. The `Debug` output of a `GravatarUrl` shows `<hash>` in place of the hash. `Display`, `as_str()` and `into_string()` show the full URL to whoever asks for it: an application that prints a probe URL or writes it to a log writes the hash there.

The framework's HTTP client records the URL of every request it sends in three fields of its own: the `url` field of the `http_client` tracing span it creates for the request, at `info` level; the span's `url.full` field; and a debug log line. Its redaction hides the query string, because query values can hold secrets: `url.full` keeps the parameter names and replaces each value with `REDACTED`, and the `url` field and the debug line leave the query out. The path is kept in all three, and the path is where the hash is. All three are on the `laravel::http::client` target. They are how the framework reports any outgoing request, and the probe can't be sent without them: an application that exports that target's spans or enables its debug level writes the hash to its traces or logs.

## Fake it in a test

`exists()` sends through the framework's HTTP client, so `laravel::http::client::fake()` answers it and no test reaches Gravatar:

```rust
use laravel::http::client;
use laravel::http::Method;

let http = client::fake().with("*", 200).prevent_stray_requests();
assert!(gravatar.exists(email).await?);
http.assert_sent(|request| {
    request.method() == Method::HEAD && request.url().ends_with("?s=80&d=404&r=g")
});
```

## Timeout

`GRAVATAR_TIMEOUT` sets how many seconds the probe waits for an answer, 5 by default. It must be a whole number above zero: zero would make the probe wait forever, so it stops the application from starting. PHP had no limit of its own and waited for PHP's socket timeout.
