# Building URLs

This page covers every setting of a Gravatar URL, and how to change settings for one URL or through a named group.

Every URL comes from the `Gravatar` service. Inject it into a handler, or call the helpers `laravel_rust_gravatar::url`, `url_in` and `url_with`, which read the application's `gravatar` configuration from anywhere inside the application.

## The default URL

With PHP's shipped settings, `gravatar.url(email)?` returns:

```text
https://www.gravatar.com/avatar/<hash>.jpg?s=80&d=mp&r=g
```

| Part | Setting | Default |
| --- | --- | --- |
| `www.gravatar.com` | `secure` | `false`. With `true`, the host is `secure.gravatar.com`. Both serve `https`. |
| `<hash>` | | SHA-256 of the address, trimmed, with ASCII letters lowercased as PHP's `strtolower()` does |
| `.jpg` | `force_extension` | `jpg` |
| `s=80` | `size` | 80 pixels |
| `d=mp` | `fallback` | `mp`, the mystery person |
| `r=g` | `maximum_rating` | `g` |
| `forcedefault=y` | `force_default` | `false`, so the parameter is left out |

The parameters always come in this order: `s`, `d`, `r`, `forcedefault`. A setting that is left out leaves its parameter out.

## Changes for one URL

`gravatar.with()` starts a URL with changes of its own. When the same setting is changed twice, the later change wins:

```rust
use laravel_rust_gravatar::{Fallback, Rating, Size};

let size = Size::new(200)?;
let url = gravatar
    .with()
    .size(size)
    .fallback(Fallback::Identicon)
    .maximum_rating(Rating::Pg)
    .secure(true)
    .url(email)?;
// https://secure.gravatar.com/avatar/<hash>.jpg?s=200&d=identicon&r=pg
```

`gravatar.fallback(Fallback::Retro)` is short for `gravatar.with().fallback(Fallback::Retro)`. PHP: `Gravatar::fallback('retro')->get($email)`.

The methods that change a setting are `size`, `fallback`, `secure`, `maximum_rating`, `force_default` and `force_extension`. Four settings can also be left out of this URL:

| Method | Effect |
| --- | --- |
| `without_size()` | No `s`: Gravatar serves 80 pixels. |
| `without_fallback()` | No `d`: Gravatar serves its own default image. |
| `without_maximum_rating()` | No `r`: Gravatar applies its own default rating, `g`. |
| `without_extension()` | No file extension after the hash. |

`force_default(true)` adds `forcedefault=y`, which makes Gravatar serve the fallback image even when the address has an avatar.

`with()` returns a `PendingUrl`. Call `url(email)` on it to build the URL for an address, or `url_for_hash(&hash)` for a hash you already have. `options()` returns the resolved settings without building a URL.

## Size

`Size::new(pixels)` accepts 1 to 2048, the sizes Gravatar serves. Any other value is `Error::InvalidSize`. `Size` also parses from a string, which is how `GRAVATAR_SIZE` is read.

## Fallback image

`Fallback` is the image Gravatar serves for an address without an avatar:

| Value | `d=` | Image |
| --- | --- | --- |
| `Fallback::MysteryPerson` | `mp` | A cartoon silhouette of a person. The default. |
| `Fallback::Identicon` | `identicon` | A geometric pattern generated from the hash. |
| `Fallback::MonsterId` | `monsterid` | A generated monster. |
| `Fallback::Wavatar` | `wavatar` | A generated face. |
| `Fallback::Retro` | `retro` | An 8-bit arcade-style face. |
| `Fallback::Robohash` | `robohash` | A generated robot. |
| `Fallback::Blank` | `blank` | A transparent PNG. |
| `Fallback::NotFound` | `404` | No image: Gravatar answers `404 Not Found`. |
| `Fallback::Initials` | `initials` | The initials of the profile's name on a generated color. |
| `Fallback::Color` | `color` | A generated color and nothing else. |
| `Fallback::Url(FallbackUrl)` | the URL | An image of your own. |

`Fallback::parse` reads a keyword or a URL from text, as PHP's `fallback()` and the configuration take it:

```rust
use laravel_rust_gravatar::Fallback;

assert_eq!(Fallback::parse("mm")?, Fallback::MysteryPerson); // Gravatar's old name for mp
assert_eq!(Fallback::parse("404")?, Fallback::NotFound);
assert_eq!(
    Fallback::parse("https://example.com/avatar.jpg")?,
    Fallback::Url("https://example.com/avatar.jpg".parse()?)
);
assert!(Fallback::parse("bogus").is_err());
assert!(Fallback::parse("javascript://a/b").is_err());
```

The keyword list is closed: PHP's seven keywords, `404`, `initials` and `color`, which Gravatar documents. Any other value is `Error::InvalidFallback`, where PHP ignored it in `fallback()` and sent it from the configuration. Keywords are case-sensitive: `MP` is an error. A fallback URL must be ASCII, `http` or `https`, with a host and a path (`https://example.com/avatar.jpg` or `https://example.com/`, not `https://example.com`), and without user information. It is sent exactly as written.

Gravatar has rules of its own that the package doesn't check: the image must be public, on the standard port and have an image extension, and Gravatar ignores its query string.

## Rating

`Rating::G`, `Rating::Pg`, `Rating::R` and `Rating::X` set the highest rating to show, sent as `g`, `pg`, `r` or `x`. Users rate their own images; an image rated above the setting is replaced by the fallback image. `Rating` parses only those four keywords, in lower case.

## File extension

`Extension` is `Jpg`, `Jpeg`, `Png`, `Gif` or `Webp`, written in lower case after the hash. Some places expect an image URL to end in an extension; Gravatar itself ignores it and serves the format it chooses. `Extension::parse` accepts the five names in any letter case and nothing else, so `.png` and `php` are `Error::InvalidExtension`.

## Named groups

A named group is a set of changes layered over the default settings, like the other keys of PHP's `config/gravatar.php`. [Configuration](configuration.md#named-groups) shows how to add one. `url_in` selects a group by name:

```rust
// PHP: Gravatar::get($email, 'thumbnail')
let url = gravatar.url_in(email, "thumbnail")?;

// A group with changes of its own on top. PHP has no equivalent.
let url = gravatar.with().group("thumbnail").size(Size::new(32)?).url(email)?;
```

A group doesn't change the default settings or any other call. An unknown name is `Error::UnknownGroup`.

## A hash instead of an address

`gravatar.url_for_hash(&hash)` builds the URL from an `EmailHash` without validating an address. `EmailHash::of(email)` hashes an address. `EmailHash::from_hex` accepts a hash computed elsewhere or stored with your users: 64 hexadecimal characters for SHA-256, or 32 for the MD5 hashes that older code stored and Gravatar still accepts. PHP has neither.

The hash identifies an address, so the `Debug` output of an `EmailHash` or a `GravatarUrl` shows `<hash>` in its place. `as_str()` and `Display` show the value.
