//! Everything that can go wrong while building a Gravatar URL.
//!
//! No message includes the email address: an address is personal data, and error messages end up in
//! logs and responses. A group name isn't repeated either, in the message or in `Debug`: a template
//! may pass anything as a group name. The name is in the error's field, for the application to use.

use std::fmt;

/// An invalid email, option or configuration group.
#[derive(Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The email address isn't valid. PHP throws `InvalidEmailException` with this message.
    #[error("Please specify a valid email address")]
    InvalidEmail,

    /// No configuration group has that name. PHP lets `array_replace_recursive()` throw a `TypeError`.
    /// The message doesn't repeat the name; the field holds it.
    #[error("no Gravatar configuration group has that name")]
    UnknownGroup(String),

    /// A configuration group name must be 1 to 64 ASCII letters, digits, `_` or `-`, and not
    /// `default`. The message doesn't repeat the name; the field holds it.
    #[error(
        "that is not a valid Gravatar configuration group name: use 1 to 64 ASCII letters, digits, `_` or `-`, and not `default`"
    )]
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

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEmail => f.debug_tuple("InvalidEmail").finish(),
            Self::UnknownGroup(_) => f.write_str("UnknownGroup(<not shown>)"),
            Self::InvalidGroupName(_) => f.write_str("InvalidGroupName(<not shown>)"),
            Self::InvalidFallback => f.debug_tuple("InvalidFallback").finish(),
            Self::InvalidRating => f.debug_tuple("InvalidRating").finish(),
            Self::InvalidSize => f.debug_tuple("InvalidSize").finish(),
            Self::InvalidExtension => f.debug_tuple("InvalidExtension").finish(),
            Self::InvalidHash => f.debug_tuple("InvalidHash").finish(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_errors_never_repeat_the_name() {
        let hash = "72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab";
        for name in [
            "thumbnail",
            "profile.thumbnail",
            "small avatar\n<script>",
            hash,
            "default",
        ] {
            let unknown = Error::UnknownGroup(name.into());
            let invalid = Error::InvalidGroupName(name.into());
            assert_eq!(
                unknown.to_string(),
                "no Gravatar configuration group has that name"
            );
            assert_eq!(format!("{unknown:?}"), "UnknownGroup(<not shown>)");
            assert_eq!(
                invalid.to_string(),
                "that is not a valid Gravatar configuration group name: use 1 to 64 ASCII letters, digits, `_` or `-`, and not `default`"
            );
            assert_eq!(format!("{invalid:?}"), "InvalidGroupName(<not shown>)");
            // The name is still there for the application.
            assert_eq!(unknown, Error::UnknownGroup(name.into()));
        }
        assert_eq!(format!("{:?}", Error::InvalidEmail), "InvalidEmail");
    }
}
