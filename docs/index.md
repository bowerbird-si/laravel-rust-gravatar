# laravel-rust-gravatar

Rust port of [`creativeorange/gravatar`](https://github.com/brainpink/gravatar) for Laravel for Rust: Gravatar image URLs from an email address, named configuration groups, an `exists()` check and a template function.

It writes the same URLs as the PHP package and is tested against fixtures that PHP itself generates. Where PHP has a weak point, the port fixes it; [Differences from PHP](differences.md) lists each one.

| If you want to… | Read |
| --- | --- |
| Install the package and build a first URL | [Getting started](getting-started.md) |
| Build URLs with a size, a fallback image, a rating or a named group | [Building URLs](urls.md) |
| Ask Gravatar whether an address has an avatar | [Checking for an avatar](exists.md) |
| Show avatars in MiniJinja templates | [Templates](templates.md) |
| Set environment variables and named groups | [Configuration](configuration.md) |
| Move code from the PHP package | [Migrating from PHP](migrating-from-php.md) |
| Know where the port differs from PHP, and why | [Differences from PHP](differences.md) |

Community package, not affiliated with Laravel.
