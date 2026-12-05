//! Everything that can go wrong while building a Gravatar URL.
//!
//! No message includes the email address: an address is personal data, and error messages end up in
//! logs and responses.

/// An invalid email, option or configuration group.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The email address isn't valid. PHP throws `InvalidEmailException` with this message.
    #[error("Please specify a valid email address")]
    InvalidEmail,

    /// No configuration group has that name. PHP lets `array_replace_recursive()` throw a `TypeError`.
    #[error("no Gravatar configuration group is named `{0}`")]
    UnknownGroup(String),

    /// A configuration group name must be 1 to 64 ASCII letters, digits, `_` or `-`, and not `default`.
    #[error("`{0}` is not a valid Gravatar configuration group name")]
    InvalidGroupName(String),

    /// The fallback isn't a Gravatar keyword or an `http`/`https` URL with a path.
    #[error("the fallback must be a Gravatar keyword or an http or https URL with a path")]
    InvalidFallback,

    /// The maximum rating must be `g`, `pg`, `r` or `x`.
    #[error("the maximum rating must be g, pg, r or x")]
    InvalidRating,

    /// The size must be between 1 and 2048 pixels, Gravatar's largest image.
    #[error("the size must be between 1 and 2048 pixels")]
    InvalidSize,

    /// The file extension must be one of the five image formats this crate knows, without the dot.
    #[error("the extension must be jpg, jpeg, png, gif or webp, without the dot")]
    InvalidExtension,

    /// A hash must be 32 (MD5) or 64 (SHA-256) hexadecimal characters.
    #[error("the hash must be 32 or 64 hexadecimal characters")]
    InvalidHash,
}
