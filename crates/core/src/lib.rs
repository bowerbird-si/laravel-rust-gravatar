//! Gravatar image URLs without a framework: the core of `laravel-rust-gravatar`.
//!
//! This is a Rust port of [`creativeorange/gravatar`](https://github.com/brainpink/gravatar) 1.0.26.
//! It validates an email address, hashes it with SHA-256, and writes the
//! `https://www.gravatar.com/avatar/<hash>` URL with the size, default image, rating and file
//! extension you choose. Nothing here talks to the network: `laravel-rust-gravatar` adds the
//! service provider, the configuration, `exists()` and the template function.
//!
//! A [`Gravatar`] holds the `default` settings and the named groups; each call builds one URL.
//! PHP's class remembered the last [`fallback`](Gravatar::fallback) and leaked it into later
//! calls; nothing is remembered here.
//!
//! # Examples
//!
//! ```
//! use laravel_rust_gravatar_core::{Fallback, Gravatar, Groups, Overrides, Size};
//!
//! // PHP's default settings: .jpg, 80 pixels, the mystery person, rating g.
//! let gravatar = Gravatar::default();
//! assert_eq!(
//!     gravatar.url("someone@example.com")?,
//!     "https://www.gravatar.com/avatar/72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab.jpg?s=80&d=mp&r=g"
//! );
//!
//! // A named group, as `config/gravatar.php` holds them in PHP.
//! let mut groups = Groups::new();
//! groups.insert("thumbnail", Overrides::new().size(Size::new(48)?).secure(true))?;
//! let gravatar = gravatar.groups(groups);
//! assert!(gravatar.url_in("someone@example.com", "thumbnail")?.as_str().starts_with("https://secure.gravatar.com/avatar/"));
//!
//! // Changes for one URL.
//! let url = gravatar.fallback(Fallback::Retro).size(Size::new(200)?).url("someone@example.com")?;
//! assert!(url.as_str().ends_with(".jpg?s=200&d=retro&r=g"));
//! # Ok::<(), laravel_rust_gravatar_core::Error>(())
//! ```
//!
//! Where the port differs from PHP on purpose, the README of `laravel-rust-gravatar` says why.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod email;
mod error;
mod fallback;
mod gravatar;
mod options;

pub use crate::email::{EmailHash, is_valid_email, normalize};
pub use crate::error::Error;
pub use crate::fallback::{Fallback, FallbackUrl};
pub use crate::gravatar::{Gravatar, PUBLIC_BASE_URL, PendingUrl, SECURE_BASE_URL, exists_from_status};
pub use crate::options::{Extension, GravatarUrl, Groups, MAX_SIZE, Options, Overrides, Rating, Size};
