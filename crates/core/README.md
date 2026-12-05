# laravel-rust-gravatar-core

Gravatar image URLs without a framework: the Rust port of
[creativeorange/gravatar](https://github.com/brainpink/gravatar) 1.0.26. It validates an email
address, hashes it with SHA-256, and writes the `https://www.gravatar.com/avatar/<hash>` URL with the
size, default image, rating and file extension you choose.

```rust
use laravel_rust_gravatar_core::{Fallback, Gravatar};

let gravatar = Gravatar::default(); // PHP's shipped settings

assert_eq!(
    gravatar.url("someone@example.com")?,
    "https://www.gravatar.com/avatar/72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab.jpg?s=80&d=mp&r=g"
);
assert!(gravatar.fallback(Fallback::Retro).url("someone@example.com")?.as_str().ends_with("d=retro&r=g"));
assert!(gravatar.url("not an email").is_err());
# Ok::<(), laravel_rust_gravatar_core::Error>(())
```

Nothing here talks to the network. [`laravel-rust-gravatar`](https://github.com/bowerbird-si/laravel-rust-gravatar)
adds the service provider, the configuration, `exists()` over HTTP and the template function. The
repository's README lists where the port deliberately differs from PHP.

Community package, not affiliated with Laravel. MIT licensed.
