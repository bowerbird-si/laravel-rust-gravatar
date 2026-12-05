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
| `404` | `Ok(false)`: it has none. |
| Any other status, a redirect or a rate limit included | `Err(ExistsError::UnexpectedStatus(status))` |
| No answer within `GRAVATAR_TIMEOUT` | `Err(ExistsError::TimedOut(timeout))` |
| No connection, a DNS or TLS failure | `Err(ExistsError::Unreachable(message))` |
| An invalid address | `Err(ExistsError::Invalid(Error::InvalidEmail))`, and nothing is sent |

The probe follows no redirect and retries nothing. A failed request is an error, never `false`: an address without an avatar and a Gravatar that can't be reached are different things to an application. PHP returned `false` for both.

## Errors and privacy

No error message contains the probe URL, because its path holds the hash of the address. The framework's HTTP client does log the URL of every request it sends, hash included, at debug level under the `laravel::http::client` target. Those lines appear only when `RUST_LOG` or `LOG_LEVEL` enables debug output for that target.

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
