# Configuration

This page lists the environment variables and named groups that configure the package, and what happens when a value is invalid.

`GravatarServiceProvider` adds the `gravatar` configuration section, which the application reads from the environment when it starts. An unset variable takes its value from PHP's shipped `default` group.

## Environment variables

| Variable | Default | Setting |
| --- | --- | --- |
| `GRAVATAR_SIZE` | `80` | Image size in pixels, 1 to 2048 |
| `GRAVATAR_FALLBACK` | `mp` | Image for an address without an avatar: a keyword or an `http`/`https` URL |
| `GRAVATAR_SECURE` | `false` | `secure.gravatar.com` instead of `www.gravatar.com` |
| `GRAVATAR_MAXIMUM_RATING` | `g` | Highest rating to show: `g`, `pg`, `r` or `x` |
| `GRAVATAR_FORCE_DEFAULT` | `false` | Always show the fallback image |
| `GRAVATAR_FORCE_EXTENSION` | `jpg` | File extension after the hash: `jpg`, `jpeg`, `png`, `gif` or `webp` |
| `GRAVATAR_TIMEOUT` | `5` | Seconds `exists()` waits for an answer |

`GRAVATAR_SECURE` and `GRAVATAR_FORCE_DEFAULT` are booleans as the framework reads them: `true`, `1`, `on` and `yes` turn the setting on; `false`, `0`, `off` and `no` turn it off.

`none`, `off` or `0` leaves the size, fallback, rating or extension out of the URL:

```dotenv
GRAVATAR_SIZE=200
GRAVATAR_FALLBACK=https://example.com/images/avatar.jpg
GRAVATAR_MAXIMUM_RATING=pg
GRAVATAR_FORCE_EXTENSION=none
```

## Invalid values

A value a setting can't hold stops the application from starting, with a message that names the variable:

```text
`GRAVATAR_SIZE` is set to `3000`, which is invalid: the size must be between 1 and 2048 pixels
```

That covers a size outside 1 to 2048, a fallback that is neither a keyword nor a valid `http`/`https` URL, a rating other than the four keywords, an extension other than the five names, a timeout that isn't a whole number of seconds above zero, and a boolean the framework can't read.

## Named groups

A named group is a set of changes layered over the default settings. PHP keeps groups as the other keys of `config/gravatar.php`. Here the application adds them in its `with_config` callback:

```rust
use laravel::Application;
use laravel_rust_gravatar::{Fallback, GravatarConfig, GravatarServiceProvider, Overrides, Size};

let _builder = Application::configure()
    .with_providers(|providers| {
        providers.add(GravatarServiceProvider);
    })
    .with_config(|config, _| {
        let gravatar = config.section_mut::<GravatarConfig>();
        gravatar
            .group(
                "thumbnail",
                Overrides::new().size(Size::new(48).expect("48 is a valid size")).fallback(Fallback::Identicon),
            )
            .expect("`thumbnail` is a valid group name");
    });
```

A group name is a single name of 1 to 64 ASCII letters, digits, `_` or `-`, and not `default`. PHP found a group with `config('gravatar.' . $name)`, so a key with a space in it worked and a dotted name reached a nested key; here a name of another shape is `Error::InvalidGroupName`. Add groups in `with_config`: the configuration is fixed once the application has started, and the service and the template function read it then.

Select a group with `gravatar.url_in(email, "thumbnail")`, with `group("thumbnail")` after `with()`, or by name in the template function. See [Building URLs](urls.md#named-groups).

## Without MiniJinja

Turn off the crate's default features to use the service and the helpers without the template function:

```toml
[dependencies]
laravel-rust-gravatar = { version = "0.2", default-features = false }
```
