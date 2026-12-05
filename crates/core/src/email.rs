//! Email validation and hashing. PHP: `Gravatar::checkEmail()` and `Gravatar::hashEmail()`.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use email_address::EmailAddress;
use sha2::{Digest, Sha256};

use crate::Error;

const fn is_trimmed(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0 | 0x0B)
}

/// The email without PHP `trim()`'s default characters (`" \t\n\r\0\x0B"`) at either end.
fn trimmed(email: &str) -> &str {
    let bytes = email.as_bytes();
    let start = bytes
        .iter()
        .position(|&byte| !is_trimmed(byte))
        .unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|&byte| !is_trimmed(byte))
        .map_or(start, |at| at + 1);
    // The trimmed characters are ASCII, so both bounds fall on character boundaries.
    &email[start..end]
}

/// The email address as PHP's `strtolower(trim($email))` writes it: trimmed, with ASCII uppercase
/// letters lowercased. Other characters keep their case, as in PHP 8.2 and later.
///
/// ```
/// assert_eq!(laravel_rust_gravatar_core::normalize(" \tSome.One@Example.COM\r\n"), "some.one@example.com");
/// assert_eq!(laravel_rust_gravatar_core::normalize("JÖRG@Example.com"), "jÖrg@example.com");
/// ```
#[must_use]
pub fn normalize(email: &str) -> String {
    trimmed(email).to_ascii_lowercase()
}

/// Whether the address passes the `email` rule of Laravel for Rust: what `Gravatar::get()` and
/// `exists()` accept in this port.
///
/// The address is checked as given, before any trimming, as PHP's `required|email` rule checks it.
/// A single address is accepted, with an international local part and domain. Display names,
/// comments, domain literals and control characters are rejected. The local part may be up to 64
/// UTF-8 bytes and the whole address up to 254 bytes once its domain is converted to ASCII.
///
/// PHP validates with `egulias/email-validator` instead, which is more permissive: see
/// "Differences from PHP" in the README.
///
/// ```
/// assert!(laravel_rust_gravatar_core::is_valid_email("user+tag@example.com"));
/// assert!(laravel_rust_gravatar_core::is_valid_email("jörg@örwell.example"));
/// assert!(!laravel_rust_gravatar_core::is_valid_email(" user@example.com"));
/// assert!(!laravel_rust_gravatar_core::is_valid_email("Jane <jane@example.com>"));
/// ```
// Adapted from `valid_email` in laravel-rust-http 0.2.0 (laravel/rust-framework, MIT): the check
// behind `Rule::email()`, so this package and the framework agree on what an email address is.
#[must_use]
pub fn is_valid_email(email: &str) -> bool {
    if email.chars().any(char::is_control) {
        return false;
    }
    let Some((local, domain)) = email.rsplit_once('@') else {
        return false;
    };
    let quoted = local.starts_with('"') && local.ends_with('"');
    if local.len() > 64 || (!quoted && local.chars().any(|c| c.is_whitespace() || matches!(c, '(' | ')'))) {
        return false;
    }
    let Ok(domain) = idna::domain_to_ascii_strict(domain) else {
        return false;
    };
    if local.len() + 1 + domain.len() > 254 || domain.ends_with('.') {
        return false;
    }

    // The local-part grammar is ASCII, so every non-ASCII character is checked as a plain letter.
    let local = if local.is_ascii() {
        Cow::Borrowed(local)
    } else {
        Cow::Owned(
            local
                .chars()
                .map(|c| if c.is_ascii() { c } else { 'a' })
                .collect(),
        )
    };
    EmailAddress::is_valid_local_part(&local)
}

/// SHA-256 of the trimmed, ASCII-lowercased address: the bytes PHP's `hash('sha256', …)` returns.
pub(crate) fn sha256_of(email: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    let mut rest = trimmed(email).as_bytes();
    while !rest.is_empty() {
        let uppercase = rest.iter().position(u8::is_ascii_uppercase).unwrap_or(rest.len());
        hasher.update(&rest[..uppercase]);
        rest = &rest[uppercase..];
        if let Some((&first, tail)) = rest.split_first() {
            hasher.update([first.to_ascii_lowercase()]);
            rest = tail;
        }
    }
    let digest = hasher.finalize();
    let mut bytes = [0u8; 32];
    bytes.copy_from_slice(digest.as_slice());
    bytes
}

/// Appends `bytes` as lowercase hexadecimal characters.
pub(crate) fn write_hex(out: &mut String, bytes: &[u8]) {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    for &byte in bytes {
        out.push(DIGITS[usize::from(byte >> 4)] as char);
        out.push(DIGITS[usize::from(byte & 15)] as char);
    }
}

/// A Gravatar profile hash: the SHA-256 hash of an email address as 64 lowercase hexadecimal
/// characters, or an MD5 hash as 32.
///
/// Gravatar's URL contains this hash instead of the address, so the address itself never leaves the
/// server. [`EmailHash::of`] computes it from an address; [`EmailHash::from_hex`] accepts a hash
/// computed elsewhere, such as one stored with your users.
///
/// ```
/// use laravel_rust_gravatar_core::EmailHash;
///
/// let hash = EmailHash::of("Someone@Example.com");
/// assert_eq!(hash.as_str(), EmailHash::of("someone@example.com").as_str());
/// assert_eq!(hash.as_str().len(), 64);
/// ```
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EmailHash(String);

impl fmt::Debug for EmailHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The hash identifies an address. `as_str()` and `Display` show it to whoever asks.
        write!(f, "EmailHash(<{} hexadecimal characters>)", self.0.len())
    }
}

impl EmailHash {
    /// The SHA-256 hash of `email`, after PHP's `trim()` and ASCII lowercasing. The address isn't
    /// validated: [`Gravatar::url`](crate::Gravatar::url) validates before it hashes.
    #[must_use]
    pub fn of(email: &str) -> Self {
        let mut out = String::with_capacity(64);
        write_hex(&mut out, &sha256_of(email));
        Self(out)
    }

    /// A hash from its hexadecimal form. Upper case is lowercased; any other input is
    /// [`Error::InvalidHash`]. 32 characters is an MD5 hash, which Gravatar still accepts.
    ///
    /// ```
    /// use laravel_rust_gravatar_core::EmailHash;
    ///
    /// assert!(EmailHash::from_hex("0BC83CB571CD1C50BA520F5FEF2337B8").is_ok());
    /// assert!(EmailHash::from_hex("not a hash").is_err());
    /// ```
    pub fn from_hex(hex: &str) -> Result<Self, Error> {
        if !matches!(hex.len(), 32 | 64) || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(Error::InvalidHash);
        }
        Ok(Self(hex.to_ascii_lowercase()))
    }

    /// The hash as lowercase hexadecimal characters.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The hash as an owned string.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

impl fmt::Display for EmailHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for EmailHash {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl FromStr for EmailHash {
    type Err = Error;

    fn from_str(hex: &str) -> Result<Self, Self::Err> {
        Self::from_hex(hex)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOMEONE: &str = "72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab";

    #[test]
    fn hashes_like_php() {
        // hash('sha256', 'someone@example.com') on PHP 8.5.
        assert_eq!(EmailHash::of("someone@example.com").as_str(), SOMEONE);
        assert_eq!(EmailHash::of("  SOMEONE@Example.COM\t\n").as_str(), SOMEONE);
    }

    #[test]
    fn normalizes_like_php() {
        assert_eq!(normalize("\0user@example.com\x0b"), "user@example.com");
        assert_eq!(
            normalize("\u{a0}user@example.com\u{a0}"),
            "\u{a0}user@example.com\u{a0}"
        );
    }

    #[test]
    fn long_emails_hash_in_one_pass() {
        let local = "Ab".repeat(200);
        let email = format!("{local}@example.com");
        assert_eq!(EmailHash::of(&email), EmailHash::of(&email.to_ascii_lowercase()));
        let digest = sha256_of("");
        let mut expected = String::new();
        write_hex(&mut expected, &digest);
        assert_eq!(
            expected,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn debug_holds_no_hash() {
        assert_eq!(
            format!("{:?}", EmailHash::of(SOMEONE)),
            "EmailHash(<64 hexadecimal characters>)"
        );
        assert_eq!(EmailHash::of("someone@example.com").to_string(), SOMEONE);
    }

    #[test]
    fn holds_the_length_limits_exactly() {
        let local = "a".repeat(64);
        assert!(is_valid_email(&format!("{local}@example.com")));
        assert!(!is_valid_email(&format!("{}@example.com", "a".repeat(65))));
        // 254 bytes pass and 255 don't, counted after the domain is converted to ASCII.
        let domain = format!("{}.{}.{}.com", "b".repeat(63), "c".repeat(63), "d".repeat(57));
        assert_eq!(local.len() + 1 + domain.len(), 254);
        assert!(is_valid_email(&format!("{local}@{domain}")));
        assert!(!is_valid_email(&format!("{}@{domain}", "a".repeat(65))));
        let long_domain = format!("{}.{}.{}.com", "b".repeat(63), "c".repeat(63), "d".repeat(58));
        assert!(!is_valid_email(&format!("{local}@{long_domain}")));
    }

    #[test]
    fn rejects_every_control_character() {
        for byte in (0u8..=0x1f).chain(0x7f..=0x9f) {
            let email = format!("a{}@example.com", char::from(byte));
            assert!(!is_valid_email(&email), "U+{byte:04X}");
            let email = format!("a@example.com{}", char::from(byte));
            assert!(!is_valid_email(&email), "U+{byte:04X}");
        }
        assert!(is_valid_email("user@example.com"));
    }

    #[test]
    fn accepts_known_hashes() {
        assert_eq!(
            EmailHash::from_hex(&"AB".repeat(32)).unwrap().as_str(),
            "ab".repeat(32)
        );
        assert_eq!(EmailHash::from_hex(&"f".repeat(64)).unwrap().as_str().len(), 64);
        assert_eq!(EmailHash::from_hex("abc"), Err(Error::InvalidHash));
        assert_eq!(EmailHash::from_hex(&"g".repeat(64)), Err(Error::InvalidHash));
    }
}
