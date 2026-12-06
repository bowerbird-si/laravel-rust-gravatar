# Safe rendering

Understand URL hashing, template escaping, Blade attribute filtering, and `exists()` probe privacy in `laravel-rust-gravatar`.

## URL generation and email privacy

The URL and template helpers build a URL locally and never make a server-side request. The path contains the deterministic SHA-256 hash of the trimmed, lowercased email address—not the raw address itself—and loading the `<img>` sends that hash to Gravatar.

Because the hash is deterministic, anyone who already has a candidate email address can match it against the hash. See [Errors and privacy](exists.md#errors-and-privacy) for what `exists()` sends, how `GravatarUrl`'s `Debug` redacts `<hash>`, and what the framework's `laravel::http::client` tracing spans record.

## Template escaping and Blade attributes

- Always use your template engine's escaped echo (`{{ ... }}`) when placing a generated URL in HTML.
- The `<x-gravatar>` Blade component escapes its generated `src` URL, `alt` text, and every forwarded attribute value. A value marked as HTML in Blade is still rendered as plain text inside image attributes.
- Forwarded attribute names starting with `on` (case-insensitive) are rejected to block inline JavaScript event handlers, and `src` / `srcset` are reserved so forwarded attributes cannot replace the generated Gravatar URL.
- The component does not validate the semantics of arbitrary custom attributes. Choose attribute names in your template code and pass untrusted input only as values for text attributes.

## Probe safety (`exists()`)

`exists()` sends a single `HEAD` request with `d=404`, never follows redirects, never retries, and fails closed with `ExistsError` on timeouts (`GRAVATAR_TIMEOUT`, default 5s), connection/TLS failures, or unexpected HTTP statuses instead of returning `false`. Error messages never include the probe URL.

## Reporting vulnerabilities

See the [security policy](../SECURITY.md) for vulnerability reporting.
