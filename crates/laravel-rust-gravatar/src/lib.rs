//! Gravatar for [Laravel for Rust](https://github.com/laravel/rust-framework): image URLs from
//! an email address, named configuration groups, an `exists()` check over HTTPS and a template
//! function. A Rust port of the PHP package
//! [creativeorange/gravatar](https://github.com/brainpink/gravatar) 1.0.26 (MIT). Community
//! package, not affiliated with Laravel.
//!
//! It does what the PHP package does and fixes its weak points: nothing leaks between calls (PHP's
//! singleton remembered the last `fallback()`), fallback URLs are `http` or `https` only, sizes,
//! ratings and extensions are checked, and `exists()` sends one `HEAD` request with a timeout and
//! reports a failed request as an error instead of "no avatar". The README lists every difference.
//!
//! # Install
//!
//! ```sh
//! cargo add laravel-rust-gravatar
//! ```
//!
//! Register the provider in your application builder:
//!
//! ```
//! use laravel::Application;
//! use laravel_rust_gravatar::GravatarServiceProvider;
//!
//! let _builder = Application::configure().with_providers(|providers| {
//!     providers.add(GravatarServiceProvider);
//! });
//! ```
//!
//! # Configure
//!
//! Environment variables, with PHP's shipped defaults:
//!
//! | Variable | Default | Effect |
//! | --- | --- | --- |
//! | `GRAVATAR_SIZE` | `80` | Image size in pixels, 1 to 2048 |
//! | `GRAVATAR_FALLBACK` | `mp` | Image for an address without an avatar: a keyword or an `http`/`https` URL |
//! | `GRAVATAR_SECURE` | `false` | `secure.gravatar.com` instead of `www.gravatar.com` |
//! | `GRAVATAR_MAXIMUM_RATING` | `g` | Highest rating to show: `g`, `pg`, `r` or `x` |
//! | `GRAVATAR_FORCE_DEFAULT` | `false` | Always show the fallback image |
//! | `GRAVATAR_FORCE_EXTENSION` | `jpg` | File extension after the hash: `jpg`, `jpeg`, `png`, `gif` or `webp` |
//! | `GRAVATAR_TIMEOUT` | `5` | Seconds `exists()` waits for an answer |
//!
//! `none`, `off` or `0` leaves the size, fallback, rating or extension out. Named groups are set in
//! code with [`GravatarConfig::group`].
//!
//! # Use
//!
//! Inject the [`Gravatar`] service, or call the helpers in this crate's root from anywhere inside
//! the application. `url`, `url_in` and `url_with` read the `gravatar` configuration, as the template
//! function does; `exists` uses the registered service:
//!
//! ```
//! use laravel::container::Inject;
//! use laravel_rust_gravatar::{Error, Gravatar, Size};
//!
//! async fn avatar(gravatar: Inject<Gravatar>, email: &str) -> Result<String, Error> {
//!     // PHP: Gravatar::get($email, ['size' => 200])
//!     Ok(gravatar.with().size(Size::new(200)?).url(email)?.into_string())
//! }
//!
//! async fn has_avatar(gravatar: Inject<Gravatar>, email: &str) -> laravel::Result<bool> {
//!     // PHP: Gravatar::exists($email)
//!     Ok(gravatar.exists(email).await?)
//! }
//!
//! fn from_anywhere(email: &str) -> laravel::Result<String> {
//!     // PHP: Gravatar::get($email) and Gravatar::fallback('retro')->get($email)
//!     let url = laravel_rust_gravatar::url(email)?;
//!     let retro = laravel_rust_gravatar::url_with(email, |pending| {
//!         pending.fallback(laravel_rust_gravatar::Fallback::Retro)
//!     })?;
//!     # let _ = retro;
//!     Ok(url.into_string())
//! }
//! # let _ = has_avatar;
//! ```
//!
//! In a MiniJinja template (feature `minijinja`, on by default):
//!
//! ```jinja
//! <img src="{{ gravatar(user.email, size=64) }}" alt="">
//! ```
//!
//! With the optional `oxblade` feature and `oxblade_laravel::BladeServiceProvider` registered,
//! the provider also installs a Blade URL helper and the `<x-gravatar>` image component:
//!
//! ```blade
//! <x-gravatar :email="email" size="64" alt="Profile photo" />
//! ```
//!
//! `laravel-rust-gravatar-core` holds everything that doesn't need the framework and is re-exported
//! here as [`core`]. Turn off the default features to use the service without MiniJinja.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(feature = "oxblade")]
pub mod blade;
mod config;
mod provider;
mod service;
#[cfg(feature = "minijinja")]
mod views;

pub use crate::config::{GravatarConfig, InvalidTimeout, Timeout};
pub use crate::provider::GravatarServiceProvider;
pub use crate::service::{ExistsError, Gravatar};
#[cfg(feature = "minijinja")]
pub use crate::views::register;
pub use laravel_rust_gravatar_core as core;
pub use laravel_rust_gravatar_core::{
    EmailHash, Error, Extension, Fallback, FallbackUrl, GravatarUrl, Groups, Overrides, PendingUrl, Rating,
    Size,
};

/// The URL builder the `gravatar` configuration describes: what the helpers and the template
/// function build URLs with. The application must be running with
/// [`GravatarServiceProvider`](crate::GravatarServiceProvider) registered.
fn builder() -> core::Gravatar {
    let config = laravel::config();
    config.section::<GravatarConfig>().core()
}

/// The URL for an email address under the `default` group. PHP: `Gravatar::get($email)`.
///
/// Reads the application's `gravatar` configuration from anywhere inside the application, as the
/// template function does. In a handler, injecting [`Gravatar`] gives the same URLs.
///
/// # Errors
///
/// [`Error::InvalidEmail`] when the address isn't valid.
pub fn url(email: &str) -> Result<GravatarUrl, Error> {
    builder().url(email)
}

/// The URL for an email address under a named configuration group. PHP: `Gravatar::get($email, $group)`.
///
/// # Errors
///
/// [`Error::InvalidEmail`] when the address isn't valid, then [`Error::UnknownGroup`] when no group
/// has that name.
pub fn url_in(email: &str, group: &str) -> Result<GravatarUrl, Error> {
    builder().url_in(email, group)
}

/// The URL for an email address with changes of its own. PHP: the array passed to
/// `Gravatar::get($email, [...])`, or `Gravatar::fallback(...)->get($email)`.
///
/// ```
/// # fn example(email: &str) -> Result<(), laravel_rust_gravatar::Error> {
/// use laravel_rust_gravatar::{Fallback, Size};
///
/// let size = Size::new(200)?;
/// let url = laravel_rust_gravatar::url_with(email, |pending| {
///     pending.group("thumbnail").fallback(Fallback::Retro).size(size)
/// })?;
/// # let _ = url;
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// [`Error::InvalidEmail`] when the address isn't valid, then [`Error::UnknownGroup`] when the
/// pending URL names a group that doesn't exist.
pub fn url_with(email: &str, customise: impl FnOnce(PendingUrl) -> PendingUrl) -> Result<GravatarUrl, Error> {
    customise(builder().with()).url(email)
}

/// Whether Gravatar has an avatar for an email address. PHP: `Gravatar::exists($email)`.
/// Uses the registered [`Gravatar`] service, so an application that replaces it changes what the
/// helper asks. See [`Gravatar::exists`].
///
/// # Errors
///
/// [`ExistsError`] when the address isn't valid or Gravatar gives no answer, or the framework's
/// error when no application is running or the [`GravatarServiceProvider`] isn't registered.
pub async fn exists(email: &str) -> laravel::Result<bool> {
    Ok(laravel::resolve::<Gravatar>().await?.exists(email).await?)
}
