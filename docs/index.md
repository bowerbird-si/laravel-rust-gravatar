# laravel-rust-gravatar

Gravatar image URLs, named groups, an `exists()` check, and MiniJinja and Blade helpers for Laravel for Rust.

Rust port of [`creativeorange/gravatar`](https://github.com/brainpink/gravatar). It writes the same URLs as the PHP package and is tested against fixtures that PHP itself generates. Where PHP has a weak point, the port fixes it; [Differences from PHP](differences.md) lists each one.

## Start

| If you want to… | Read |
| --- | --- |
| Install the package and build a first URL | [Getting started](getting-started.md) |

## Features and configuration

| If you want to… | Read |
| --- | --- |
| Build URLs with a size, a fallback image, a rating or a named group | [Building URLs](urls.md) |
| Ask Gravatar whether an address has an avatar | [Checking for an avatar](exists.md) |
| Show avatars in MiniJinja or Blade | [Templates](templates.md) |
| Set environment variables and named groups | [Configuration](configuration.md) |

## Recipes and help

| If you want to… | Read |
| --- | --- |
| Copy a worked, tested example: a core-only builder, groups, stored hashes, `exists()` states | [Cookbook](cookbook.md) |
| See how Gravatar handles HTML attributes and email hashes | [Safe rendering](security.md) |
| Fix an error message, a startup failure or a surprising URL | [Troubleshooting](troubleshooting.md) |

## Reference and migration

| If you want to… | Read |
| --- | --- |
| Move code from the PHP package | [Migrating from PHP](migrating-from-php.md) |
| Know where the port differs from PHP, and why | [Differences from PHP](differences.md) |

Community package, not affiliated with Laravel.
