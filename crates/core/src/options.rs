//! The settings of a Gravatar URL: the typed values, the resolved [`Options`], the partial
//! [`Overrides`] and the named [`Groups`]. PHP: the `gravatar` configuration array and the
//! `*Parameter()` methods of `Gravatar`.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

use crate::email::{is_valid_email, sha256_of, write_hex};
use crate::{EmailHash, Error, Fallback, PUBLIC_BASE_URL, SECURE_BASE_URL};

/// The largest image Gravatar serves, in pixels.
pub const MAX_SIZE: u16 = 2048;

/// The width and height of the square image, from 1 to [`MAX_SIZE`] pixels. PHP: `size`.
///
/// PHP sends any integer other than 0. Gravatar serves 1 to 2048 pixels, so that is what this type
/// holds; to
/// leave the size out, don't set it.
///
/// ```
/// use laravel_rust_gravatar_core::Size;
///
/// assert_eq!(Size::new(200)?.to_string(), "200");
/// assert_eq!(Size::new(0), Err(laravel_rust_gravatar_core::Error::InvalidSize));
/// assert_eq!(Size::new(2049), Err(laravel_rust_gravatar_core::Error::InvalidSize));
/// # Ok::<(), laravel_rust_gravatar_core::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Size(u16);

impl Size {
    /// A size of `pixels`, from 1 to [`MAX_SIZE`].
    ///
    /// # Errors
    ///
    /// [`Error::InvalidSize`] for 0 and anything above [`MAX_SIZE`].
    pub const fn new(pixels: u16) -> Result<Self, Error> {
        if pixels == 0 || pixels > MAX_SIZE {
            return Err(Error::InvalidSize);
        }
        Ok(Self(pixels))
    }

    /// The size in pixels.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_u16(f, self.0)
    }
}

impl FromStr for Size {
    type Err = Error;

    fn from_str(pixels: &str) -> Result<Self, Self::Err> {
        Self::new(pixels.parse().map_err(|_| Error::InvalidSize)?)
    }
}

/// Writes a `u16` in decimal without allocating.
fn write_u16(out: &mut impl fmt::Write, mut value: u16) -> fmt::Result {
    let mut digits = [0u8; 5];
    let mut start = digits.len();
    loop {
        start -= 1;
        digits[start] = b'0' + u8::try_from(value % 10).unwrap_or(0);
        value /= 10;
        if value == 0 {
            break;
        }
    }
    for &digit in &digits[start..] {
        out.write_char(char::from(digit))?;
    }
    Ok(())
}

/// The highest rating of the images Gravatar may serve. PHP: `maximumRating`.
///
/// A user rates their own image; an image rated above the maximum is replaced by the default
/// image. The keywords are case-sensitive, as in PHP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Rating {
    /// Suitable for all audiences (`g`). The default.
    G,
    /// May contain rude gestures or mild violence (`pg`).
    Pg,
    /// May contain harsh profanity, intense violence, nudity or hard drug use (`r`).
    R,
    /// May contain sexual imagery or extreme violence (`x`).
    X,
}

impl Rating {
    /// The keyword sent as the `r` parameter.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::G => "g",
            Self::Pg => "pg",
            Self::R => "r",
            Self::X => "x",
        }
    }
}

impl fmt::Display for Rating {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Rating {
    type Err = Error;

    fn from_str(rating: &str) -> Result<Self, Self::Err> {
        Ok(match rating {
            "g" => Self::G,
            "pg" => Self::Pg,
            "r" => Self::R,
            "x" => Self::X,
            _ => return Err(Error::InvalidRating),
        })
    }
}

/// The file extension added to the hash in the URL, such as `jpg`. PHP: `forceExtension`.
///
/// Some places expect an image URL that ends in an extension; Gravatar itself ignores it and
/// serves the format it chooses. PHP added any string as it was given, so `.png` became `..png`.
/// The extension is one of five image formats here, whatever their case: `jpg`, `jpeg`, `png`,
/// `gif` or `webp`. It is written in lower case and without the dot.
///
/// ```
/// use laravel_rust_gravatar_core::Extension;
///
/// assert_eq!(Extension::parse("JPG")?.as_str(), "jpg");
/// assert!(Extension::parse(".png").is_err());
/// assert!(Extension::parse("php").is_err());
/// # Ok::<(), laravel_rust_gravatar_core::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Extension {
    /// JPEG (`.jpg`), PHP's default.
    Jpg,
    /// JPEG (`.jpeg`).
    Jpeg,
    /// PNG (`.png`).
    Png,
    /// GIF (`.gif`).
    Gif,
    /// WebP (`.webp`).
    Webp,
}

impl Extension {
    /// Reads an image extension without the dot, in any letter case.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidExtension`] for anything else, including a leading dot and other formats.
    pub fn parse(extension: &str) -> Result<Self, Error> {
        Ok(match extension.to_ascii_lowercase().as_str() {
            "jpg" => Self::Jpg,
            "jpeg" => Self::Jpeg,
            "png" => Self::Png,
            "gif" => Self::Gif,
            "webp" => Self::Webp,
            _ => return Err(Error::InvalidExtension),
        })
    }

    /// The extension in lower case, without the dot.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Jpg => "jpg",
            Self::Jpeg => "jpeg",
            Self::Png => "png",
            Self::Gif => "gif",
            Self::Webp => "webp",
        }
    }
}

impl fmt::Display for Extension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Extension {
    type Err = Error;

    fn from_str(extension: &str) -> Result<Self, Self::Err> {
        Self::parse(extension)
    }
}

/// Every setting of a Gravatar URL, resolved. PHP: one configuration group merged over the
/// `default` group.
///
/// [`Overrides::apply`] builds one; [`PendingUrl::options`](crate::PendingUrl::options) and
/// [`Gravatar::default_options`](crate::Gravatar::default_options) return them.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Options {
    /// The image size. PHP: `size`, default 80.
    pub size: Option<Size>,
    /// The image for an address without an avatar. PHP: `fallback`, default `mp`.
    pub fallback: Option<Fallback>,
    /// Whether to use `secure.gravatar.com` instead of `www.gravatar.com`. PHP: `secure`, default
    /// `false`. Both hosts serve `https`.
    pub secure: bool,
    /// The highest rating to show. PHP: `maximumRating`, default `g`.
    pub maximum_rating: Option<Rating>,
    /// Always show the fallback image, even when the address has an avatar. PHP: `forceDefault`,
    /// default `false`.
    pub force_default: bool,
    /// A file extension added to the hash. PHP: `forceExtension`, default `jpg`.
    pub force_extension: Option<Extension>,
}

impl Options {
    /// PHP's shipped `default` group: 80 pixels, the mystery person, `www.gravatar.com`, rating
    /// `g`, the avatar unless it's forced out, and `.jpg`.
    ///
    /// ```
    /// use laravel_rust_gravatar_core::{Fallback, Options, Rating, Size};
    ///
    /// let options = Options::php_defaults();
    /// assert_eq!(options.size, Some(Size::new(80)?));
    /// assert_eq!(options.fallback, Some(Fallback::MysteryPerson));
    /// assert_eq!(options.maximum_rating, Some(Rating::G));
    /// assert!(!options.secure && !options.force_default);
    /// assert_eq!(options.force_extension.map(|extension| extension.as_str().to_owned()), Some("jpg".to_owned()));
    /// # Ok::<(), laravel_rust_gravatar_core::Error>(())
    /// ```
    #[must_use]
    pub const fn php_defaults() -> Self {
        Self {
            size: Some(Size(80)),
            fallback: Some(Fallback::MysteryPerson),
            secure: false,
            maximum_rating: Some(Rating::G),
            force_default: false,
            force_extension: Some(Extension::Jpg),
        }
    }

    /// The URL for a valid email address under these settings.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidEmail`] when the address isn't valid.
    pub fn url(&self, email: &str) -> Result<GravatarUrl, Error> {
        if !is_valid_email(email) {
            return Err(Error::InvalidEmail);
        }
        let mut url = String::with_capacity(96);
        let resolved = Resolved::new(self);
        resolved.write_start(&mut url);
        write_hex(&mut url, &sha256_of(email));
        resolved.write_tail(&mut url);
        Ok(GravatarUrl::new(url))
    }

    /// The URL for a hash under these settings, as PHP's private `buildUrl()` writes it.
    #[must_use]
    pub fn url_for_hash(&self, hash: &EmailHash) -> GravatarUrl {
        let mut url = String::with_capacity(96);
        let resolved = Resolved::new(self);
        resolved.write_start(&mut url);
        url.push_str(hash.as_str());
        resolved.write_tail(&mut url);
        GravatarUrl::new(url)
    }
}

impl Default for Options {
    fn default() -> Self {
        Self::php_defaults()
    }
}

/// Encodes a query value as PHP's `http_build_query()` does: letters, digits, `-`, `_` and `.`
/// stay, a space becomes `+`, and every other byte becomes `%XX` with upper-case hexadecimal digits.
/// So `~` becomes `%7E` and `*` becomes `%2A`.
fn php_urlencode(out: &mut String, value: &str) {
    const DIGITS: &[u8; 16] = b"0123456789ABCDEF";
    for &byte in value.as_bytes() {
        match byte {
            b' ' => out.push('+'),
            b'-' | b'_' | b'.' => out.push(char::from(byte)),
            b if b.is_ascii_alphanumeric() => out.push(char::from(b)),
            b => {
                out.push('%');
                out.push(char::from(DIGITS[usize::from(b >> 4)]));
                out.push(char::from(DIGITS[usize::from(b & 15)]));
            }
        }
    }
}

/// The settings to change for one URL or in one configuration group, layered over the `default`
/// group. PHP: a configuration group other than `default`, or the array passed to
/// `Gravatar::get($email, [...])`.
///
/// A setting that isn't touched keeps its value. Each optional setting can also be cleared, which
/// leaves its parameter out of the URL, as PHP does for a falsy value such as `null`.
///
/// ```
/// use laravel_rust_gravatar_core::{Fallback, Options, Overrides, Size};
///
/// let size = Size::new(200)?;
/// let overrides = Overrides::new().size(size).fallback(Fallback::Identicon).without_extension();
/// let options = overrides.apply(&Options::php_defaults());
///
/// assert_eq!(options.size, Some(size));
/// assert_eq!(options.fallback, Some(Fallback::Identicon));
/// assert_eq!(options.force_extension, None); // cleared
/// # Ok::<(), laravel_rust_gravatar_core::Error>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Overrides {
    size: Option<Option<Size>>,
    fallback: Option<Option<Fallback>>,
    secure: Option<bool>,
    maximum_rating: Option<Option<Rating>>,
    force_default: Option<bool>,
    force_extension: Option<Option<Extension>>,
}

impl Overrides {
    /// No changes.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the image size. PHP: `size`.
    #[must_use]
    pub fn size(mut self, size: Size) -> Self {
        self.size = Some(Some(size));
        self
    }

    /// Leaves the size out, so Gravatar serves its default of 80 pixels.
    #[must_use]
    pub fn without_size(mut self) -> Self {
        self.size = Some(None);
        self
    }

    /// Sets the fallback image. PHP: `fallback`.
    #[must_use]
    pub fn fallback(mut self, fallback: Fallback) -> Self {
        self.fallback = Some(Some(fallback));
        self
    }

    /// Leaves the fallback out, so Gravatar serves its own default image.
    #[must_use]
    pub fn without_fallback(mut self) -> Self {
        self.fallback = Some(None);
        self
    }

    /// Selects the host. PHP: `secure`.
    #[must_use]
    pub fn secure(mut self, secure: bool) -> Self {
        self.secure = Some(secure);
        self
    }

    /// Sets the highest rating to show. PHP: `maximumRating`.
    #[must_use]
    pub fn maximum_rating(mut self, rating: Rating) -> Self {
        self.maximum_rating = Some(Some(rating));
        self
    }

    /// Leaves the rating out, so Gravatar applies its own default rating of `g`.
    #[must_use]
    pub fn without_maximum_rating(mut self) -> Self {
        self.maximum_rating = Some(None);
        self
    }

    /// Always shows the fallback image. PHP: `forceDefault`.
    #[must_use]
    pub fn force_default(mut self, force: bool) -> Self {
        self.force_default = Some(force);
        self
    }

    /// Adds a file extension to the hash. PHP: `forceExtension`.
    #[must_use]
    pub fn force_extension(mut self, extension: Extension) -> Self {
        self.force_extension = Some(Some(extension));
        self
    }

    /// Leaves the file extension out.
    #[must_use]
    pub fn without_extension(mut self) -> Self {
        self.force_extension = Some(None);
        self
    }

    /// These changes with `other`'s changes on top: where `other` touches a setting, it wins.
    #[must_use]
    pub fn merged_with(self, other: Self) -> Self {
        Self {
            size: other.size.or(self.size),
            fallback: other.fallback.or(self.fallback),
            secure: other.secure.or(self.secure),
            maximum_rating: other.maximum_rating.or(self.maximum_rating),
            force_default: other.force_default.or(self.force_default),
            force_extension: other.force_extension.or(self.force_extension),
        }
    }

    /// The settings that result from layering these changes over `base`.
    #[must_use]
    pub fn apply(&self, base: &Options) -> Options {
        Resolved::new(base).layered(self).to_options()
    }
}

/// The settings of one URL, borrowed from the layers they come from, so building a URL doesn't
/// clone them.
#[derive(Clone, Copy)]
pub(crate) struct Resolved<'a> {
    size: Option<Size>,
    fallback: Option<&'a Fallback>,
    secure: bool,
    maximum_rating: Option<Rating>,
    force_default: bool,
    force_extension: Option<&'a Extension>,
}

impl<'a> Resolved<'a> {
    pub(crate) fn new(options: &'a Options) -> Self {
        Self {
            size: options.size,
            fallback: options.fallback.as_ref(),
            secure: options.secure,
            maximum_rating: options.maximum_rating,
            force_default: options.force_default,
            force_extension: options.force_extension.as_ref(),
        }
    }

    /// The settings with these changes layered on top.
    pub(crate) fn layered<'b>(self, overrides: &'b Overrides) -> Resolved<'b>
    where
        'a: 'b,
    {
        Resolved {
            size: overrides.size.unwrap_or(self.size),
            fallback: overrides.fallback.as_ref().map_or(self.fallback, Option::as_ref),
            secure: overrides.secure.unwrap_or(self.secure),
            maximum_rating: overrides.maximum_rating.unwrap_or(self.maximum_rating),
            force_default: overrides.force_default.unwrap_or(self.force_default),
            force_extension: overrides
                .force_extension
                .as_ref()
                .map_or(self.force_extension, Option::as_ref),
        }
    }

    /// The probe of `exists()`: the same settings with `d=404` and without `forcedefault`, so
    /// Gravatar answers `404 Not Found` for an address without an avatar.
    pub(crate) fn probe(self) -> Self {
        Self {
            fallback: Some(&Fallback::NotFound),
            force_default: false,
            ..self
        }
    }

    /// The base URL: the host selected by `secure`, as PHP's private `$publicBaseUrl` and
    /// `$secureBaseUrl` hold it.
    pub(crate) fn write_start(self, out: &mut String) {
        out.push_str(if self.secure {
            SECURE_BASE_URL
        } else {
            PUBLIC_BASE_URL
        });
    }

    /// The hash's file extension and the query string, with the parameters in PHP's order.
    pub(crate) fn write_tail(self, out: &mut String) {
        if let Some(extension) = self.force_extension {
            out.push('.');
            out.push_str(extension.as_str());
        }
        let mut separator = '?';
        if let Some(size) = self.size {
            out.push(separator);
            separator = '&';
            out.push_str("s=");
            let _ = write_u16(out, size.get());
        }
        if let Some(fallback) = self.fallback {
            out.push(separator);
            separator = '&';
            out.push_str("d=");
            php_urlencode(out, fallback.as_str());
        }
        if let Some(rating) = self.maximum_rating {
            out.push(separator);
            separator = '&';
            out.push_str("r=");
            out.push_str(rating.as_str());
        }
        if self.force_default {
            out.push(separator);
            out.push_str("forcedefault=y");
        }
    }

    pub(crate) fn to_options(self) -> Options {
        Options {
            size: self.size,
            fallback: self.fallback.cloned(),
            secure: self.secure,
            maximum_rating: self.maximum_rating,
            force_default: self.force_default,
            force_extension: self.force_extension.cloned(),
        }
    }
}

/// The configuration groups other than `default`, each a set of [`Overrides`] layered over the
/// `default` group when its name is passed to [`Gravatar::url_in`](crate::Gravatar::url_in).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Groups(Arc<BTreeMap<String, Overrides>>);

impl Groups {
    /// No groups.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a group, or replaces one with the same name.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidGroupName`] for `default` (the name of the base group) and for names that
    /// aren't 1 to 64 ASCII letters, digits, `_` or `-`.
    pub fn insert(&mut self, name: impl Into<String>, overrides: Overrides) -> Result<(), Error> {
        let name = name.into();
        if !is_group_name(&name) {
            return Err(Error::InvalidGroupName(name));
        }
        Arc::make_mut(&mut self.0).insert(name, overrides);
        Ok(())
    }

    /// The changes of the group with that name.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Overrides> {
        self.0.get(name)
    }

    /// The group names, in alphabetical order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }

    /// Whether there are no groups.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

fn is_group_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name != "default"
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

/// A Gravatar image URL.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct GravatarUrl(String);

impl fmt::Debug for GravatarUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The path holds the hash of the address, so `Debug` shows the shape of the URL and not
        // the hash. `as_str()` and `Display` show the URL itself.
        let start = self.0.find("/avatar/").map_or(0, |at| at + "/avatar/".len());
        let end = self.0[start..]
            .find(['.', '?'])
            .map_or(self.0.len(), |at| start + at);
        write!(f, "GravatarUrl(\"{}<hash>{}\")", &self.0[..start], &self.0[end..])
    }
}

impl GravatarUrl {
    pub(crate) fn new(url: String) -> Self {
        Self(url)
    }

    /// The URL.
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

impl fmt::Display for GravatarUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for GravatarUrl {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl From<GravatarUrl> for String {
    fn from(url: GravatarUrl) -> Self {
        url.0
    }
}

impl PartialEq<str> for GravatarUrl {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for GravatarUrl {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<String> for GravatarUrl {
    fn eq(&self, other: &String) -> bool {
        self.0 == *other
    }
}

impl PartialEq<GravatarUrl> for String {
    fn eq(&self, other: &GravatarUrl) -> bool {
        *self == other.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FallbackUrl;

    const A: &str = "08168cd80dfd534ab0f10af10f1303fe00af2d43ab5c1432360d137f8197e17a";

    #[test]
    fn builds_the_default_url() {
        let url = Options::php_defaults().url("someone@example.com").unwrap();
        assert_eq!(
            url.as_str(),
            "https://www.gravatar.com/avatar/72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab.jpg?s=80&d=mp&r=g"
        );
    }

    #[test]
    fn writes_parameters_in_php_order() {
        let options = Overrides::new()
            .size(Size::new(2048).unwrap())
            .fallback(Fallback::Url(
                FallbackUrl::parse("https://example.com/~u/*a*/a+b/%20p.jpg").unwrap(),
            ))
            .secure(true)
            .maximum_rating(Rating::X)
            .force_default(true)
            .force_extension(Extension::Png)
            .apply(&Options::php_defaults());
        assert_eq!(
            options.url("a@example.com").unwrap().as_str(),
            format!(
                "https://secure.gravatar.com/avatar/{A}.png?s=2048&d=https%3A%2F%2Fexample.com%2F%7Eu%2F%2Aa%2A%2Fa%2Bb%2F%2520p.jpg&r=x&forcedefault=y"
            )
        );
    }

    #[test]
    fn leaves_out_what_is_cleared() {
        let options = Overrides::new()
            .without_size()
            .without_fallback()
            .without_maximum_rating()
            .without_extension()
            .apply(&Options::php_defaults());
        assert_eq!(
            options.url("a@example.com").unwrap().as_str(),
            format!("https://www.gravatar.com/avatar/{A}")
        );
    }

    #[test]
    fn merges_with_the_other_winning() {
        let base = Overrides::new().size(Size::new(10).unwrap()).secure(true);
        let merged = base
            .clone()
            .merged_with(Overrides::new().size(Size::new(20).unwrap()).without_extension());
        assert_eq!(merged.size, Some(Some(Size::new(20).unwrap())));
        assert_eq!(merged.secure, Some(true));
        assert_eq!(merged.force_extension, Some(None));
        assert_eq!(base.size, Some(Some(Size::new(10).unwrap())));
        assert_eq!(merged.fallback, None);
    }

    #[test]
    fn reads_typed_values() {
        assert_eq!(Size::from_str("2048"), Ok(Size::new(2048).unwrap()));
        for bad in ["0", "65536", "80px", "", "-5", " 80"] {
            assert_eq!(Size::from_str(bad), Err(Error::InvalidSize), "{bad}");
        }
        assert_eq!(Rating::from_str("pg"), Ok(Rating::Pg));
        assert_eq!(Rating::from_str("PG"), Err(Error::InvalidRating));
        assert_eq!(Extension::parse("WebP"), Ok(Extension::Webp));
        assert_eq!(Extension::Jpeg.to_string(), "jpeg");
        for bad in ["", ".png", "a b", "<x>", "php", "html", "0", "jpgpng", "jpeg "] {
            assert_eq!(Extension::parse(bad), Err(Error::InvalidExtension), "{bad:?}");
        }
        assert_eq!(Size::new(1).unwrap().to_string(), "1");
        assert_eq!(Size::new(2048).unwrap().to_string(), "2048");
    }

    #[test]
    fn groups_reject_bad_names() {
        let mut groups = Groups::new();
        assert_eq!(groups.insert("small-secure", Overrides::new()), Ok(()));
        assert_eq!(
            groups.insert("default", Overrides::new()),
            Err(Error::InvalidGroupName("default".into()))
        );
        assert_eq!(
            groups.insert("", Overrides::new()),
            Err(Error::InvalidGroupName(String::new()))
        );
        assert_eq!(
            groups.insert("with space", Overrides::new()),
            Err(Error::InvalidGroupName("with space".into()))
        );
        // A dotted name would reach into a nested key in PHP; here it is one name or nothing.
        for name in ["profile.thumbnail", "literal.dot", ".hidden", "a..b"] {
            assert_eq!(
                groups.insert(name, Overrides::new()),
                Err(Error::InvalidGroupName(name.into())),
                "{name}"
            );
        }
        assert_eq!(groups.names().collect::<Vec<_>>(), ["small-secure"]);
    }

    #[test]
    fn debug_holds_no_hash() {
        let url = Options::php_defaults().url("someone@example.com").unwrap();
        assert_eq!(
            format!("{url:?}"),
            "GravatarUrl(\"https://www.gravatar.com/avatar/<hash>.jpg?s=80&d=mp&r=g\")"
        );
        let bare = Overrides::new()
            .without_extension()
            .without_fallback()
            .apply(&Options::php_defaults());
        assert_eq!(
            format!("{:?}", bare.url("someone@example.com").unwrap()),
            "GravatarUrl(\"https://www.gravatar.com/avatar/<hash>?s=80&r=g\")"
        );
        assert!(
            format!("{url}").contains("72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab")
        );
    }

    #[test]
    fn hashes_into_urls() {
        let options = Options::default();
        assert_eq!(
            options.url_for_hash(&EmailHash::of("a@example.com")),
            options.url("a@example.com").unwrap()
        );
    }
}
