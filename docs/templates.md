# Templates

Build Gravatar image URLs in MiniJinja or Blade. Both engines use the application's `gravatar` configuration and build URLs without making a server-side request.

## MiniJinja

`GravatarServiceProvider` registers the function when the crate's default `minijinja` feature is on. It builds the URL from the application's `gravatar` configuration and sends no request.

### In a template

```jinja
<img src="{{ gravatar(user.email) }}" alt="">
<img src="{{ gravatar(user.email, size=64) }}" alt="">
<img src="{{ gravatar(user.email, 'thumbnail', fallback='identicon') }}" alt="">
```

The second line renders:

```html
<img src="https://www.gravatar.com/avatar/<hash>.jpg?s=64&amp;d=mp&amp;r=g" alt="">
```

The function returns the URL as a plain string, so the engine escapes the `&` between the parameters, as HTML requires.

### Arguments

The first argument is the email address. The second, when given, names a configuration group. Every other setting is a keyword argument:

| Keyword | Values | Setting |
| --- | --- | --- |
| `group` | A group name | The named group to layer over the defaults, instead of the second argument |
| `size` | Pixels, 1 to 2048 | The image size |
| `fallback` | A keyword or an `http`/`https` URL | The image for an address without an avatar |
| `rating` | `g`, `pg`, `r` or `x` | The highest rating to show |
| `secure` | `true` or `false` | `secure.gravatar.com` instead of `www.gravatar.com` |
| `force_default` | `true` or `false` | Always show the fallback image |
| `extension` | `jpg`, `jpeg`, `png`, `gif` or `webp` | The file extension after the hash |

A setting that isn't passed keeps its configured value. `none` leaves the size, fallback, rating or extension out:

```jinja
{{ gravatar(user.email, size=none, extension=none) }}
```

These are the same changes that [`with()`](urls.md#changes-for-one-url) chains in Rust.

### Errors

An invalid value stops rendering with an error: an invalid address, a size out of range, an unknown fallback, rating or extension, or an unknown group. The function's message says what was wrong and never contains the address; MiniJinja adds the template line it failed on, as for any template error. A keyword argument the function doesn't know, such as `colour='red'`, is an error too.

## Blade (Oxblade)

Enable the adapter's `oxblade` feature and add `oxblade-laravel` if your application doesn't already use it:

```toml
[dependencies]
laravel-rust-gravatar = { version = "0.1", features = ["oxblade"] }
oxblade-laravel = ">=0.3.4, <0.4"
```

Add both providers to your application. Gravatar registers its Blade extensions automatically and reads the final `GravatarConfig`, including groups set in `with_config`.

```rust
use laravel::Application;
use laravel_rust_gravatar::GravatarServiceProvider;
use oxblade_laravel::{BladeEngine, BladeServiceProvider};

let _builder = Application::configure().with_providers(|providers| {
    providers.add(GravatarServiceProvider);
    providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
});
```

With `email` in the view data, render an image or use `gravatar(email)` or `gravatar(email, group)` to get only its URL:

```blade
<x-gravatar :email="email" size="64" alt="Profile photo" class="avatar" loading="lazy" />
<img src="{{ gravatar(email, 'thumbnail') }}" alt="">
```

The helper accepts only the email and an optional positional group. It returns plain text, so an escaped Blade echo encodes the URL's ampersands. Use component props for per-image overrides.

| Prop | Meaning |
| --- | --- |
| `email` | Required email address |
| `group` | Optional [named configuration group](configuration.md) |
| `size` | Image size in pixels, from 1 to 2048 |
| `default` | Fallback image keyword or an HTTP(S) URL. This is called `fallback` in MiniJinja. |
| `rating` | Highest rating to show, one of `g`, `pg`, `r` or `x` |
| `alt` | Alternative text, empty by default for a decorative avatar |

Omitted URL props keep their configured values. Explicit props override the chosen group for that image only. Invalid emails, settings or group names stop rendering. Other scalar attributes, such as `class`, `loading`, `data-*` and `aria-*`, are forwarded to the image. See [Safe rendering](security.md) for what is escaped and which attributes are rejected.

MiniJinja remains on by default. To use only Blade, add `default-features = false` to the Gravatar dependency. For standalone Oxblade, pass your environment builder and a `laravel_rust_gravatar::core::Gravatar` to [`laravel_rust_gravatar::blade::register`](https://docs.rs/laravel-rust-gravatar/latest/laravel_rust_gravatar/blade/fn.register.html) before building the environment.
