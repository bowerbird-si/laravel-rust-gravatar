//! Everything that can go wrong while building a Gravatar URL.
//!
//! No message includes the email address: an address is personal data, and error messages end up in
//! logs and responses. A group name is repeated only when it is shaped like one, so arbitrary input
//! never reaches a log through an error.

use std::fmt;

/// The group name an error may repeat: itself when it has the shape of a group name, and a
/// placeholder for anything else.
fn shown(name: &str) -> &str {
    const PLACEHOLDER: &str = "<not a group name>";
    if name.len() <= 64
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    {
        name
    } else {
        PLACEHOLDER
    }
}

/// An invalid email, option or configuration group.
#[derive(Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The email address isn't valid. PHP throws `InvalidEmailException` with this message.
    #[error("Please specify a valid email address")]
    InvalidEmail,

    /// No configuration group has that name. PHP lets `array_replace_recursive()` throw a `TypeError`.
    /// The name isn't repeated unless it is shaped like a group name.
    #[error("no Gravatar configuration group is named `{}`", shown(.0))]
    UnknownGroup(String),

    /// A configuration group name must be 1 to 64 ASCII letters, digits, `_` or `-`, and not
    /// `default`. The name isn't repeated unless it already has that shape.
    #[error(
        "`{}` is not a valid Gravatar configuration group name: use 1 to 64 ASCII letters, digits, `_` or `-`, and not `default`",
        shown(.0)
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
            Self::UnknownGroup(name) => f.debug_tuple("UnknownGroup").field(&shown(name)).finish(),
            Self::InvalidGroupName(name) => f.debug_tuple("InvalidGroupName").field(&shown(name)).finish(),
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
    fn group_errors_repeat_only_well_shaped_names() {
        let error = Error::UnknownGroup("thumbnail".into());
        assert_eq!(
            error.to_string(),
            "no Gravatar configuration group is named `thumbnail`"
        );
        assert_eq!(format!("{error:?}"), "UnknownGroup(\"thumbnail\")");
        assert_eq!(
            Error::UnknownGroup("profile.thumbnail".into()).to_string(),
            "no Gravatar configuration group is named `<not a group name>`"
        );
        // (`Gravatar` itself contains "avatar", so look for the parts only the name has.)
        let odd = "small avatar\n<script>";
        for error in [
            Error::UnknownGroup(odd.into()),
            Error::InvalidGroupName(odd.into()),
        ] {
            assert!(!error.to_string().contains("small") && !error.to_string().contains("script"));
            assert!(!format!("{error:?}").contains("small") && !format!("{error:?}").contains("script"));
        }
        assert_eq!(
            Error::InvalidGroupName("default".into()).to_string(),
            "`default` is not a valid Gravatar configuration group name: use 1 to 64 ASCII letters, digits, `_` or `-`, and not `default`"
        );
        assert!(!Error::InvalidEmail.to_string().is_empty());
        assert_eq!(format!("{:?}", Error::InvalidEmail), "InvalidEmail");
    }
}
