# Templates

This page covers the `gravatar` function, which builds a Gravatar image URL inside a MiniJinja template.

`GravatarServiceProvider` registers the function when the crate's default `minijinja` feature is on. It builds the URL from the application's `gravatar` configuration and sends no request.

## In a template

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

## Arguments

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

## Errors

An invalid value stops rendering with an error: an invalid address, a size out of range, an unknown fallback, rating or extension, or an unknown group. The function's message says what was wrong and never contains the address; MiniJinja adds the template line it failed on, as for any template error. A keyword argument the function doesn't know, such as `colour='red'`, is an error too.
