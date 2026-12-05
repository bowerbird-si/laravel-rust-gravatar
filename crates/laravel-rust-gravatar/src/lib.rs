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
//! Inject the [`Gravatar`] service, or call the helpers in this crate's root, which resolve the
//! registered service from anywhere inside the application:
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
//! async fn from_anywhere(email: &str) -> laravel::Result<String> {
//!     // PHP: Gravatar::get($email) and Gravatar::fallback('retro')->get($email)
//!     let url = laravel_rust_gravatar::url(email).await?;
//!     let retro = laravel_rust_gravatar::url_with(email, |pending| pending.fallback(laravel_rust_gravatar::Fallback::Retro)).await?;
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
//! `laravel-rust-gravatar-core` holds everything that doesn't need the framework and is re-exported
//! here as [`core`]. Turn off the default features to use the service without MiniJinja.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod config;
mod provider;
mod service;
#[cfg(feature = "minijinja")]
mod views;

use laravel::container::Inject;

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

/// The URL for an email address under the `default` group, as the registered [`Gravatar`] builds
/// it. PHP: `Gravatar::get($email)`.
///
/// # Errors
///
/// [`Error::InvalidEmail`] when the address isn't valid, or the framework's error when no
/// application is running or the [`GravatarServiceProvider`] isn't registered.
pub async fn url(email: &str) -> laravel::Result<GravatarUrl> {
    Ok(service().await?.url(email)?)
}

/// The URL for an email address under a named configuration group. PHP: `Gravatar::get($email, $group)`.
///
/// # Errors
///
/// As [`url`], and [`Error::UnknownGroup`] when no group has that name.
pub async fn url_in(email: &str, group: &str) -> laravel::Result<GravatarUrl> {
    Ok(service().await?.url_in(email, group)?)
}

/// The URL for an email address with changes of its own. PHP: the array passed to
/// `Gravatar::get($email, [...])`, or `Gravatar::fallback(...)->get($email)`.
///
/// ```
/// # async fn example(email: &str) -> laravel::Result<String> {
/// use laravel_rust_gravatar::{Fallback, Size};
///
/// let size = Size::new(200)?;
/// let url = laravel_rust_gravatar::url_with(email, |pending| {
///     pending.group("thumbnail").fallback(Fallback::Retro).size(size)
/// })
/// .await?;
/// # let _ = url;
/// # Ok(String::new())
/// # }
/// ```
///
/// # Errors
///
/// As [`url`].
pub async fn url_with(
    email: &str,
    customise: impl FnOnce(PendingUrl) -> PendingUrl,
) -> laravel::Result<GravatarUrl> {
    let service = service().await?;
    Ok(customise(service.with()).url(email)?)
}

/// Whether Gravatar has an avatar for an email address. PHP: `Gravatar::exists($email)`.
/// See [`Gravatar::exists`].
///
/// # Errors
///
/// [`ExistsError`] when the address isn't valid or Gravatar gives no answer, or the framework's
/// error when no application is running or the [`GravatarServiceProvider`] isn't registered.
pub async fn exists(email: &str) -> laravel::Result<bool> {
    Ok(service().await?.exists(email).await?)
}

/// The registered service; an application must be running with the provider registered.
async fn service() -> laravel::Result<Inject<Gravatar>> {
    laravel::resolve::<Gravatar>().await
}
