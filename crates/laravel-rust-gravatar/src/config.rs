//! The `gravatar` configuration section. PHP: `config/gravatar.php` and the keys of its `default`
//! group, read from the environment here.

use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use laravel::config::{Env, Section};
use laravel_rust_gravatar_core as core;
use laravel_rust_gravatar_core::{Extension, Fallback, Groups, Options, Overrides, Rating, Size};

/// How long `exists()` waits for Gravatar's answer. PHP had no limit of its own and waited as long
/// as PHP's socket timeout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timeout(Duration);

impl Timeout {
    /// The default: five seconds.
    pub const DEFAULT: Self = Self(Duration::from_secs(5));

    /// A timeout of `seconds` whole seconds.
    ///
    /// # Errors
    ///
    /// [`InvalidTimeout`] for zero, which would make `exists()` wait forever.
    pub const fn from_secs(seconds: u64) -> Result<Self, InvalidTimeout> {
        if seconds == 0 {
            return Err(InvalidTimeout);
        }
        Ok(Self(Duration::from_secs(seconds)))
    }

    /// The timeout as a [`Duration`].
    #[must_use]
    pub const fn duration(self) -> Duration {
        self.0
    }

    /// The timeout in whole seconds.
    #[must_use]
    pub const fn as_secs(self) -> u64 {
        self.0.as_secs()
    }
}

impl FromStr for Timeout {
    type Err = InvalidTimeout;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::from_secs(text.trim().parse().map_err(|_| InvalidTimeout)?)
    }
}

impl fmt::Display for Timeout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}s", self.0.as_secs())
    }
}

/// A timeout of zero, which would make `exists()` wait forever.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the timeout must be a whole number of seconds greater than zero")]
pub struct InvalidTimeout;

/// The `gravatar` configuration section. PHP: `config/gravatar.php`.
///
/// Laravel reads it from the environment when [`GravatarServiceProvider`](crate::GravatarServiceProvider)
/// is registered, with PHP's shipped `default` group as the values of unset variables:
///
/// | Variable | Default | Setting |
/// | --- | --- | --- |
/// | `GRAVATAR_SIZE` | `80` | The image size in pixels, from 1 to 2048 |
/// | `GRAVATAR_FALLBACK` | `mp` | The image for an address without an avatar: a keyword or an `http`/`https` URL |
/// | `GRAVATAR_SECURE` | `false` | `secure.gravatar.com` instead of `www.gravatar.com` |
/// | `GRAVATAR_MAXIMUM_RATING` | `g` | The highest rating to show: `g`, `pg`, `r` or `x` |
/// | `GRAVATAR_FORCE_DEFAULT` | `false` | Always show the fallback image |
/// | `GRAVATAR_FORCE_EXTENSION` | `jpg` | A file extension after the hash: `jpg`, `jpeg`, `png`, `gif` or `webp` |
/// | `GRAVATAR_TIMEOUT` | `5` | Seconds `exists()` waits for an answer |
///
/// `none`, `off` or `0` leaves the size, fallback, rating or extension out of the URL. A value a
/// setting can't hold stops the application from starting with a message naming the variable.
///
/// Named groups, PHP's other keys of `config/gravatar.php`, are set in code with
/// [`group`](GravatarConfig::group) in the application's `with_config` callback. Set a group before
/// the first URL is built.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_gravatar::{GravatarConfig, GravatarServiceProvider, Overrides, Size};
///
/// let _builder = Application::configure()
///     .with_providers(|providers| {
///         providers.add(GravatarServiceProvider);
///     })
///     .with_config(|config, _| {
///         let gravatar = config.section_mut::<GravatarConfig>();
///         gravatar
///             .group("thumbnail", Overrides::new().size(Size::new(48).expect("48 is a valid size")))
///             .expect("`thumbnail` is a valid group name");
///     });
/// ```
#[derive(Debug, Clone, Section)]
#[non_exhaustive]
pub struct GravatarConfig {
    /// The image size in pixels (`GRAVATAR_SIZE`), 80 by default. PHP: `size`.
    #[env(with = size)]
    pub size: Option<Size>,
    /// The image for an address without an avatar (`GRAVATAR_FALLBACK`), `mp` by default. PHP: `fallback`.
    #[env(with = fallback)]
    pub fallback: Option<Fallback>,
    /// Whether to use `secure.gravatar.com` (`GRAVATAR_SECURE`), `false` by default. PHP: `secure`.
    #[env("GRAVATAR_SECURE", default = false)]
    pub secure: bool,
    /// The highest rating to show (`GRAVATAR_MAXIMUM_RATING`), `g` by default. PHP: `maximumRating`.
    #[env(with = maximum_rating)]
    pub maximum_rating: Option<Rating>,
    /// Always show the fallback image (`GRAVATAR_FORCE_DEFAULT`), `false` by default. PHP: `forceDefault`.
    #[env("GRAVATAR_FORCE_DEFAULT", default = false)]
    pub force_default: bool,
    /// A file extension after the hash (`GRAVATAR_FORCE_EXTENSION`), `jpg` by default. PHP: `forceExtension`.
    #[env(with = force_extension)]
    pub force_extension: Option<Extension>,
    /// How long `exists()` waits for an answer (`GRAVATAR_TIMEOUT`), five seconds by default.
    #[env("GRAVATAR_TIMEOUT", default = Timeout::DEFAULT)]
    pub timeout: Timeout,
    /// Named configuration groups, layered over the other settings when their name is passed to
    /// [`Gravatar::url_in`](crate::Gravatar::url_in). PHP: the other keys of `config/gravatar.php`.
    pub groups: Groups,
}

impl GravatarConfig {
    /// The URL builder these settings describe.
    #[must_use]
    pub fn core(&self) -> core::Gravatar {
        // `None` is PHP's way of leaving a parameter out, not "keep the default".
        let unset = Overrides::new()
            .secure(self.secure)
            .force_default(self.force_default);
        let default = match self.size {
            Some(size) => unset.size(size),
            None => unset.without_size(),
        };
        let default = match &self.fallback {
            Some(fallback) => default.fallback(fallback.clone()),
            None => default.without_fallback(),
        };
        let default = match self.maximum_rating {
            Some(rating) => default.maximum_rating(rating),
            None => default.without_maximum_rating(),
        };
        let default = match self.force_extension {
            Some(extension) => default.force_extension(extension),
            None => default.without_extension(),
        };
        core::Gravatar::new(default).groups(self.groups.clone())
    }

    /// Adds a named configuration group, or replaces one with the same name. PHP: a key of
    /// `config/gravatar.php` other than `default`.
    ///
    /// # Errors
    ///
    /// [`core::Error::InvalidGroupName`] for `default` and for names that aren't 1 to 64 ASCII
    /// letters, digits, `_` or `-`.
    pub fn group(&mut self, name: impl Into<String>, overrides: Overrides) -> Result<(), core::Error> {
        self.groups.insert(name, overrides)
    }
}

/// A setting as an environment variable gives it: a value, or `none`, `off` or `0` to leave it out.
struct Clearable<T>(Option<T>);

impl<T> FromStr for Clearable<T>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    type Err = T::Err;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // PHP leaves a parameter out for a falsy value such as `"0"`.
        if matches!(text.trim().to_ascii_lowercase().as_str(), "none" | "off" | "0") {
            return Ok(Self(None));
        }
        T::from_str(text).map(|value| Self(Some(value)))
    }
}

fn size(env: &Env) -> Option<Size> {
    match env.get::<Clearable<Size>>("GRAVATAR_SIZE") {
        // Unset: PHP's default. An invalid value is recorded and stops the application.
        None => Options::php_defaults().size,
        Some(Clearable(size)) => size,
    }
}

fn fallback(env: &Env) -> Option<Fallback> {
    match env.get::<Clearable<Fallback>>("GRAVATAR_FALLBACK") {
        None => Options::php_defaults().fallback,
        Some(Clearable(fallback)) => fallback,
    }
}

fn maximum_rating(env: &Env) -> Option<Rating> {
    match env.get::<Clearable<Rating>>("GRAVATAR_MAXIMUM_RATING") {
        None => Options::php_defaults().maximum_rating,
        Some(Clearable(rating)) => rating,
    }
}

fn force_extension(env: &Env) -> Option<Extension> {
    match env.get::<Clearable<Extension>>("GRAVATAR_FORCE_EXTENSION") {
        None => Options::php_defaults().force_extension,
        Some(Clearable(extension)) => extension,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_variables_give_phps_defaults() {
        let config = GravatarConfig::from_env(&Env::default());
        assert_eq!(config.size, Options::php_defaults().size);
        assert_eq!(config.fallback, Options::php_defaults().fallback);
        assert_eq!(config.maximum_rating, Options::php_defaults().maximum_rating);
        assert_eq!(config.force_extension, Options::php_defaults().force_extension);
        assert!(!config.secure && !config.force_default);
        assert_eq!(config.timeout, Timeout::DEFAULT);
        assert!(config.groups.is_empty());
    }

    #[test]
    fn variables_set_their_setting() {
        let env = Env::from_iter([
            ("GRAVATAR_SIZE", "200"),
            ("GRAVATAR_FALLBACK", "https://example.com/avatar.jpg"),
            ("GRAVATAR_SECURE", "true"),
            ("GRAVATAR_MAXIMUM_RATING", "pg"),
            ("GRAVATAR_FORCE_DEFAULT", "1"),
            ("GRAVATAR_FORCE_EXTENSION", "PNG"),
            ("GRAVATAR_TIMEOUT", "2"),
        ]);
        let config = GravatarConfig::from_env(&env);
        assert_eq!(config.size, Some(Size::new(200).unwrap()));
        assert_eq!(
            config.fallback,
            Fallback::parse("https://example.com/avatar.jpg").ok()
        );
        assert!(config.secure && config.force_default);
        assert_eq!(config.maximum_rating, Some(Rating::Pg));
        assert_eq!(config.force_extension, Some(Extension::Png));
        assert_eq!(config.timeout, Timeout::from_secs(2).unwrap());
        assert_eq!(config.timeout.to_string(), "2s");
        assert!(env.validate().is_ok());
    }

    #[test]
    fn none_off_and_zero_leave_a_setting_out() {
        for word in ["none", "off", "0", "NONE"] {
            let env = Env::from_iter([
                ("GRAVATAR_SIZE", word),
                ("GRAVATAR_FALLBACK", word),
                ("GRAVATAR_MAXIMUM_RATING", word),
                ("GRAVATAR_FORCE_EXTENSION", word),
            ]);
            let config = GravatarConfig::from_env(&env);
            assert!(config.size.is_none(), "{word}");
            assert!(config.fallback.is_none(), "{word}");
            assert!(config.maximum_rating.is_none(), "{word}");
            assert!(config.force_extension.is_none(), "{word}");
            assert!(env.validate().is_ok(), "{word}");
        }
    }

    #[test]
    fn blank_values_count_as_unset_and_keep_the_defaults() {
        // The framework reads `null`, `empty`, `(null)` and `(empty)` as no value, and so does an
        // empty string: PHP's shipped settings apply, not "leave the setting out". `none` is the
        // word that leaves it out.
        for blank in ["", "null", "(empty)"] {
            let env = Env::from_iter([
                ("GRAVATAR_SIZE", blank),
                ("GRAVATAR_FALLBACK", blank),
                ("GRAVATAR_MAXIMUM_RATING", blank),
                ("GRAVATAR_FORCE_EXTENSION", blank),
            ]);
            let config = GravatarConfig::from_env(&env);
            assert_eq!(config.size, Options::php_defaults().size, "{blank:?}");
            assert_eq!(config.fallback, Options::php_defaults().fallback, "{blank:?}");
            assert_eq!(
                config.maximum_rating,
                Options::php_defaults().maximum_rating,
                "{blank:?}"
            );
            assert_eq!(
                config.force_extension,
                Options::php_defaults().force_extension,
                "{blank:?}"
            );
            assert!(env.validate().is_ok(), "{blank:?}");
        }
    }

    #[test]
    fn invalid_values_are_recorded() {
        for (name, value) in [
            ("GRAVATAR_SIZE", "3000"),
            ("GRAVATAR_SIZE", "big"),
            ("GRAVATAR_FALLBACK", "javascript://a/b"),
            ("GRAVATAR_MAXIMUM_RATING", "PG"),
            ("GRAVATAR_FORCE_EXTENSION", "php"),
            ("GRAVATAR_TIMEOUT", "0"),
            ("GRAVATAR_TIMEOUT", "-5"),
            ("GRAVATAR_SECURE", "maybe"),
        ] {
            let env = Env::from_iter([(name, value)]);
            let config = GravatarConfig::from_env(&env);
            let problems = env.validate().unwrap_err().to_string();
            assert!(problems.contains(name), "{name}={value}: {problems}");
            // Until the application stops, the section still holds PHP's defaults.
            assert_eq!(config.size, Options::php_defaults().size, "{name}={value}");
        }
    }

    #[test]
    fn a_group_is_added_or_rejected() {
        let mut config = GravatarConfig::from_env(&Env::default());
        config
            .group("thumbnail", Overrides::new().size(Size::new(48).unwrap()))
            .unwrap();
        assert_eq!(config.core().group_names().collect::<Vec<_>>(), ["thumbnail"]);
        assert_eq!(
            config.group("default", Overrides::new()),
            Err(core::Error::InvalidGroupName("default".into()))
        );
    }

    #[test]
    fn a_timeout_is_positive() {
        assert_eq!(Timeout::from_secs(1), Ok(Timeout(Duration::from_secs(1))));
        assert_eq!(Timeout::from_secs(0), Err(InvalidTimeout));
        assert_eq!("0".parse::<Timeout>(), Err(InvalidTimeout));
        assert_eq!(" 7 ".parse::<Timeout>(), Ok(Timeout::from_secs(7).unwrap()));
        assert_eq!("soon".parse::<Timeout>(), Err(InvalidTimeout));
        assert_eq!(
            InvalidTimeout.to_string(),
            "the timeout must be a whole number of seconds greater than zero"
        );
    }
}
