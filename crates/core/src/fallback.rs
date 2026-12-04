//! The image Gravatar serves when an address has no avatar. PHP: `Gravatar::fallback()` and the
//! `fallback` configuration key.

use std::cell::Cell;
use std::fmt;
use std::str::FromStr;

use url::{SyntaxViolation, Url};

use crate::Error;

/// The image shown when an email address has no Gravatar avatar.
///
/// PHP accepts the seven keywords through `fallback()` and in configuration, and a URL of an image
/// of your own. This port accepts the same values in both places, adds `404` (no image: Gravatar
/// answers `404 Not Found`), and passes other lowercase keywords through for ones Gravatar adds
/// later, such as `initials`.
///
/// `mm` is read as the mystery person, whose keyword Gravatar renamed to `mp`.
///
/// ```
/// use laravel_rust_gravatar_core::Fallback;
///
/// assert_eq!(Fallback::parse("mm")?, Fallback::MysteryPerson);
/// assert_eq!(Fallback::parse("retro")?.as_str(), "retro");
/// assert_eq!(Fallback::parse("initials")?, Fallback::Keyword("initials".into()));
/// assert!(Fallback::parse("javascript://a/b").is_err());
/// # Ok::<(), laravel_rust_gravatar_core::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Fallback {
    /// A simple cartoon silhouette of a person (`mp`).
    MysteryPerson,
    /// A geometric pattern generated from the hash (`identicon`).
    Identicon,
    /// A generated monster with different colors and faces (`monsterid`).
    MonsterId,
    /// A generated face with different features and backgrounds (`wavatar`).
    Wavatar,
    /// An 8-bit arcade-style pixelated face (`retro`).
    Retro,
    /// A generated robot with different colors and faces (`robohash`).
    Robohash,
    /// A transparent PNG (`blank`).
    Blank,
    /// No image: Gravatar answers `404 Not Found` (`404`).
    NotFound,
    /// An image of your own. It must be public, on the standard port, with an image extension,
    /// and Gravatar ignores its query string.
    Url(FallbackUrl),
    /// Another lowercase keyword of ASCII letters, passed through as given.
    Keyword(String),
}

impl Fallback {
    /// Reads a fallback from its keyword or URL, as PHP's `fallback()` and configuration take it.
    /// Keywords are case-sensitive.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidFallback`] for anything that is neither a keyword nor a valid
    /// [`FallbackUrl`]. PHP silently ignores such a value in `fallback()` and sends it as is from
    /// configuration.
    pub fn parse(value: &str) -> Result<Self, Error> {
        Ok(match value {
            "mp" | "mm" => Self::MysteryPerson,
            "identicon" => Self::Identicon,
            "monsterid" => Self::MonsterId,
            "wavatar" => Self::Wavatar,
            "retro" => Self::Retro,
            "robohash" => Self::Robohash,
            "blank" => Self::Blank,
            "404" => Self::NotFound,
            _ if is_keyword(value) => Self::Keyword(value.to_owned()),
            _ => Self::Url(FallbackUrl::parse(value)?),
        })
    }

    /// The value sent as the `d` parameter.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::MysteryPerson => "mp",
            Self::Identicon => "identicon",
            Self::MonsterId => "monsterid",
            Self::Wavatar => "wavatar",
            Self::Retro => "retro",
            Self::Robohash => "robohash",
            Self::Blank => "blank",
            Self::NotFound => "404",
            Self::Url(url) => url.as_str(),
            Self::Keyword(keyword) => keyword,
        }
    }
}

/// A keyword this crate doesn't know: 1 to 32 lowercase ASCII letters. Gravatar's keywords are
/// words (`identicon`, `robohash`), never numbers.
fn is_keyword(value: &str) -> bool {
    !value.is_empty() && value.len() <= 32 && value.bytes().all(|byte| byte.is_ascii_lowercase())
}

impl fmt::Display for Fallback {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Fallback {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value)
    }
}

/// The URL of a default image of your own: `http` or `https`, a host, and a path.
///
/// PHP checks the URL with `filter_var(…, FILTER_VALIDATE_URL, FILTER_FLAG_PATH_REQUIRED)`, which
/// also accepts schemes such as `javascript:`, `file:` and `ftp:`. This type accepts only the two
/// schemes Gravatar can fetch, and no user information. As in PHP, the URL must be ASCII and
/// contain a `/` after the host (`https://example.com` is rejected, `https://example.com/` is
/// accepted), and it is sent exactly as written.
///
/// ```
/// use laravel_rust_gravatar_core::FallbackUrl;
///
/// assert_eq!(FallbackUrl::parse("https://example.com/avatar.jpg")?.as_str(), "https://example.com/avatar.jpg");
/// assert!(FallbackUrl::parse("ftp://example.com/a.jpg").is_err());
/// assert!(FallbackUrl::parse("https://user:pass@example.com/a.jpg").is_err());
/// assert!(FallbackUrl::parse("https://example.com?a=/b").is_err());
/// # Ok::<(), laravel_rust_gravatar_core::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FallbackUrl(String);

impl FallbackUrl {
    /// Checks a URL as the fallback image. See the type's documentation for the rules.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidFallback`] when a rule isn't met.
    pub fn parse(url: &str) -> Result<Self, Error> {
        if !is_ascii_without_blanks(url) || !is_http_or_https(url) || authority(url).contains('@') {
            return Err(Error::InvalidFallback);
        }
        Ok(Self(url.to_owned()))
    }

    /// The URL exactly as it was given.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The URL as an owned string.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

/// PHP's URL filter rejects non-ASCII bytes; a space, control character or backslash would be
/// repaired or misread on the way.
fn is_ascii_without_blanks(url: &str) -> bool {
    !url.is_empty()
        && url.is_ascii()
        && !url
            .bytes()
            .any(|byte| byte.is_ascii_control() || byte == b' ' || byte == b'\\')
}

/// Parses the URL and checks scheme, host, path and syntax.
fn is_http_or_https(url: &str) -> bool {
    let repaired = Cell::new(false);
    let on_violation = |_violation: SyntaxViolation| repaired.set(true);
    let Ok(parsed) = Url::options()
        .syntax_violation_callback(Some(&on_violation))
        .parse(url)
    else {
        return false;
    };
    if !matches!(parsed.scheme(), "http" | "https") || repaired.get() {
        return false;
    }
    let host_is_valid = match parsed.host() {
        Some(url::Host::Domain(domain)) => is_domain(domain),
        Some(url::Host::Ipv4(_) | url::Host::Ipv6(_)) => true,
        None => false,
    };
    // FILTER_FLAG_PATH_REQUIRED: the path is the part before any `?` or `#`, so a slash inside the
    // query string or fragment doesn't count.
    host_is_valid && authority(url).ends_with('/')
}

/// A domain as PHP's URL filter accepts it: dot-separated labels of ASCII letters, digits and
/// inner hyphens, each 1 to 63 bytes, with at most one trailing dot for the DNS root.
fn is_domain(domain: &str) -> bool {
    let domain = domain.strip_suffix('.').unwrap_or(domain);
    !domain.is_empty()
        && domain.split('.').all(|label| {
            let bytes = label.as_bytes();
            !bytes.is_empty()
                && bytes.len() <= 63
                && !bytes[0].is_ascii_punctuation()
                && !bytes[bytes.len() - 1].is_ascii_punctuation()
                && bytes
                    .iter()
                    .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
        })
}

/// Everything from the scheme's `://` up to the first `/`, `?` or `#`, with that character kept.
fn authority(url: &str) -> &str {
    let after_scheme = url.split_once("://").map_or(url, |(_, rest)| rest);
    let end = after_scheme
        .find(['/', '?', '#'])
        .map_or(after_scheme.len(), |at| at + 1);
    &after_scheme[..end]
}

impl fmt::Display for FallbackUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for FallbackUrl {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl FromStr for FallbackUrl {
    type Err = Error;

    fn from_str(url: &str) -> Result<Self, Self::Err> {
        Self::parse(url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;

    #[test]
    fn reads_keywords() {
        for (value, keyword) in [
            ("mp", "mp"),
            ("mm", "mp"),
            ("identicon", "identicon"),
            ("monsterid", "monsterid"),
            ("wavatar", "wavatar"),
            ("retro", "retro"),
            ("robohash", "robohash"),
            ("blank", "blank"),
            ("404", "404"),
            ("initials", "initials"),
        ] {
            assert_eq!(Fallback::parse(value).unwrap().as_str(), keyword, "{value}");
        }
        assert_eq!(Fallback::parse("mm"), Ok(Fallback::MysteryPerson));
        assert_eq!(Fallback::parse("color"), Ok(Fallback::Keyword("color".into())));
    }

    #[test]
    fn rejects_what_php_passes_through() {
        for value in [
            "",
            "0",
            "1a",
            "MP",
            "Mp",
            "mystery-man",
            "not a keyword",
            "javascript://a/b",
            "file:///etc/passwd",
            "ftp://example.com/a.jpg",
            "mailto:a@b.c/d",
            "news:xyz",
            "data:image/png;base64,AAAA",
            "//example.com/a",
            "example.com/a",
            "https://example.com",
            "https://example.com?a=/b",
            "https://example.com#a/b",
            "https://user:pass@example.com/a.jpg",
            "https://example.com/a b.jpg",
            "https://example.com/a\tb",
            "https://example.com\\a",
            "https://例え.テスト/画像.png",
            "https://example.com:99999/a",
            "http://",
            "http:///a",
            "https://.example.com/a",
            "https://exam_ple.com/a",
            "https://-example.com/a",
            "https://exa%20mple.com/a",
            "https://example.com/\u{7f}",
            &"k".repeat(33),
            "https://example.com/%zz.png",
            "https://example.com:65536/a",
            "https://999.999.999.999/a",
            "https://example.com../a",
            "https://exa_mple.com./a",
        ] {
            assert_eq!(Fallback::parse(value), Err(Error::InvalidFallback), "{value:?}");
        }
    }

    #[test]
    fn accepts_the_urls_php_accepts() {
        for value in [
            "https://example.com/images/avatar.jpg",
            "http://example.com/",
            "HTTPS://Example.COM/Avatar.PNG",
            "https://xn--r8jz45g.xn--zckzah/avatar.png",
            "http://example.com:80/a",
            "https://example.com/a%20b",
            "https://example.com./a",
            "http://localhost/a",
            "http://127.0.0.1/a",
            "http://[::1]:8080/a",
            "https://example.com:/a",
            "https://example.com/?q=/b",
            "https://a.b/c/d?e=f#g",
        ] {
            let parsed = FallbackUrl::parse(value).unwrap_or_else(|error| panic!("{value:?}: {error:?}"));
            assert_eq!(parsed.as_str(), value, "{value:?}");
        }
    }
}
