//! The URL builder. PHP: the `Gravatar` class, a singleton in Laravel's container.

use std::sync::Arc;

use crate::email::{is_valid_email, sha256_of, write_hex};
use crate::options::{GravatarUrl, Resolved};
use crate::{EmailHash, Error, Extension, Fallback, Groups, Options, Overrides, Rating, Size};

/// Where the images come from. PHP: the private `$publicBaseUrl`.
pub const PUBLIC_BASE_URL: &str = "https://www.gravatar.com/avatar/";

/// Where the images come from with `secure = true`. PHP: the private `$secureBaseUrl`.
pub const SECURE_BASE_URL: &str = "https://secure.gravatar.com/avatar/";

/// Builds Gravatar image URLs from a `default` group and, optionally, named groups.
///
/// PHP: `new Gravatar()` with `config('gravatar')`. The builder is immutable and cheap to clone,
/// so one instance serves every request, and nothing is remembered between calls. PHP's singleton
/// remembered the last `fallback()`.
///
/// ```
/// use laravel_rust_gravatar_core::{Gravatar, Groups, Overrides, Size};
///
/// let mut groups = Groups::new();
/// groups.insert("thumbnail", Overrides::new().size(Size::new(48)?))?;
/// let gravatar = Gravatar::default().groups(groups);
///
/// assert_eq!(
///     gravatar.url("someone@example.com")?,
///     "https://www.gravatar.com/avatar/72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab.jpg?s=80&d=mp&r=g"
/// );
/// assert!(gravatar.url_in("someone@example.com", "thumbnail")?.as_str().ends_with(".jpg?s=48&d=mp&r=g"));
/// assert!(gravatar.url_in("someone@example.com", "missing").is_err());
/// # Ok::<(), laravel_rust_gravatar_core::Error>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Gravatar {
    default: Arc<Options>,
    groups: Groups,
}

impl Gravatar {
    /// A builder whose `default` group is PHP's shipped settings with `default` layered over them.
    pub fn new(default: impl Into<Overrides>) -> Self {
        Self {
            default: Arc::new(default.into().apply(&Options::php_defaults())),
            groups: Groups::new(),
        }
    }

    /// The same builder with the named configuration groups. PHP: the other keys of
    /// `config/gravatar.php`.
    #[must_use]
    pub fn groups(self, groups: Groups) -> Self {
        Self { groups, ..self }
    }

    /// The resolved `default` group.
    #[must_use]
    pub fn default_options(&self) -> &Options {
        &self.default
    }

    /// The names of the configuration groups, in alphabetical order.
    pub fn group_names(&self) -> impl Iterator<Item = &str> {
        self.groups.names()
    }

    /// The settings of a group: the `default` group for `None` or `"default"`, otherwise the named
    /// group layered over it, with `overrides` on top.
    fn resolved<'a>(
        &'a self,
        group: Option<&'a str>,
        overrides: Option<&'a Overrides>,
    ) -> Result<Resolved<'a>, Error> {
        let layered = |resolved: Resolved<'a>| match overrides {
            Some(overrides) => resolved.layered(overrides),
            None => resolved,
        };
        let base = Resolved::new(&self.default);
        match group {
            None | Some("default") => Ok(layered(base)),
            Some(name) => {
                let Some(group) = self.groups.get(name) else {
                    return Err(Error::UnknownGroup(name.to_owned()));
                };
                Ok(layered(base.layered(group)))
            }
        }
    }

    /// The settings of a group: the `default` group for `"default"`, or a named group layered over it.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownGroup`] when no group has that name.
    pub fn options(&self, group: &str) -> Result<Options, Error> {
        Ok(self.resolved(Some(group), None)?.to_options())
    }

    /// The URL for an email address under the `default` group. PHP: `Gravatar::get($email)`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidEmail`] when the address isn't valid.
    pub fn url(&self, email: &str) -> Result<GravatarUrl, Error> {
        if !is_valid_email(email) {
            return Err(Error::InvalidEmail);
        }
        let mut out = String::with_capacity(112);
        let resolved = Resolved::new(&self.default);
        resolved.write_start(&mut out);
        write_hex(&mut out, &sha256_of(email));
        resolved.write_tail(&mut out);
        Ok(GravatarUrl::new(out))
    }

    /// The URL for an email address under a named configuration group. PHP:
    /// `Gravatar::get($email, $group)`. `"default"` selects the `default` group.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidEmail`] when the address isn't valid, then [`Error::UnknownGroup`] when no
    /// group has that name. PHP validates the email first as well.
    pub fn url_in(&self, email: &str, group: &str) -> Result<GravatarUrl, Error> {
        if !is_valid_email(email) {
            return Err(Error::InvalidEmail);
        }
        let resolved = self.resolved(Some(group), None)?;
        let mut out = String::with_capacity(112);
        resolved.write_start(&mut out);
        write_hex(&mut out, &sha256_of(email));
        resolved.write_tail(&mut out);
        Ok(GravatarUrl::new(out))
    }

    /// The URL for a hash under the `default` group, without validating an address: for a hash
    /// computed elsewhere or stored with your users.
    #[must_use]
    pub fn url_for_hash(&self, hash: &EmailHash) -> GravatarUrl {
        let mut out = String::with_capacity(112);
        let resolved = Resolved::new(&self.default);
        resolved.write_start(&mut out);
        out.push_str(hash.as_str());
        resolved.write_tail(&mut out);
        GravatarUrl::new(out)
    }

    /// The URL `exists()` requests: the `default` group with `d=404` and without `forcedefault`, so
    /// Gravatar answers `404 Not Found` when it has no avatar for the address at the configured
    /// rating. The size, rating, extension and host stay, as in PHP.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidEmail`] when the address isn't valid.
    pub fn exists_url(&self, email: &str) -> Result<GravatarUrl, Error> {
        if !is_valid_email(email) {
            return Err(Error::InvalidEmail);
        }
        let mut out = String::with_capacity(112);
        let resolved = Resolved::new(&self.default);
        resolved.write_start(&mut out);
        write_hex(&mut out, &sha256_of(email));
        resolved.probe().write_tail(&mut out);
        Ok(GravatarUrl::new(out))
    }

    /// Starts a URL with changes of its own, layered over the `default` group or a
    /// [`group`](PendingUrl::group). PHP: the array passed to `Gravatar::get($email, [...])`.
    ///
    /// ```
    /// # use laravel_rust_gravatar_core::{Fallback, Gravatar, Size};
    /// # fn main() -> Result<(), laravel_rust_gravatar_core::Error> {
    /// let gravatar = Gravatar::default();
    /// let url = gravatar.with().size(Size::new(64)?).fallback(Fallback::Retro).url("someone@example.com")?;
    /// assert!(url.as_str().ends_with(".jpg?s=64&d=retro&r=g"));
    /// # Ok(())
    /// # }
    /// ```
    pub fn with(&self) -> PendingUrl {
        PendingUrl {
            gravatar: self.clone(),
            group: None,
            overrides: Overrides::new(),
        }
    }

    /// Starts a URL with another fallback image, which applies to that URL only. PHP:
    /// `Gravatar::fallback($fallback)->get($email)`.
    ///
    /// ```
    /// # use laravel_rust_gravatar_core::{Fallback, Gravatar};
    /// # fn main() -> Result<(), laravel_rust_gravatar_core::Error> {
    /// let gravatar = Gravatar::default();
    /// let with_fallback = gravatar.fallback(Fallback::Identicon).url("someone@example.com")?;
    /// assert!(with_fallback.as_str().ends_with("?s=80&d=identicon&r=g"));
    /// // The next call is unaffected.
    /// assert!(gravatar.url("someone@example.com")?.as_str().ends_with("?s=80&d=mp&r=g"));
    /// # Ok(())
    /// # }
    /// ```
    pub fn fallback(&self, fallback: Fallback) -> PendingUrl {
        self.with().fallback(fallback)
    }
}

/// A URL with changes of its own. PHP: `Gravatar::fallback(...)` followed by
/// `Gravatar::get($email, [...])`.
///
/// Start one with [`Gravatar::with`] or [`Gravatar::fallback`]. The settings are the `default`
/// group, then the [`group`](PendingUrl::group), then the changes made here, in order: a later
/// change replaces an earlier one on the same setting. Nothing is stored on the [`Gravatar`].
#[derive(Debug, Clone)]
#[must_use]
pub struct PendingUrl {
    gravatar: Gravatar,
    group: Option<String>,
    overrides: Overrides,
}

impl PendingUrl {
    /// The named configuration group the changes are layered over. PHP: the group passed to
    /// `Gravatar::get($email, $group)`. `"default"` selects the `default` group.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Sets the image size in pixels, from 1 to 2048. PHP: `size`.
    pub fn size(mut self, size: Size) -> Self {
        self.overrides = self.overrides.size(size);
        self
    }

    /// Leaves the size out, so Gravatar serves its default of 80 pixels.
    pub fn without_size(mut self) -> Self {
        self.overrides = self.overrides.without_size();
        self
    }

    /// Sets the image for an address without an avatar. PHP: `fallback`.
    pub fn fallback(mut self, fallback: Fallback) -> Self {
        self.overrides = self.overrides.fallback(fallback);
        self
    }

    /// Leaves the fallback out, so Gravatar serves its own default image.
    pub fn without_fallback(mut self) -> Self {
        self.overrides = self.overrides.without_fallback();
        self
    }

    /// Selects `secure.gravatar.com` (`true`) or `www.gravatar.com` (`false`). PHP: `secure`.
    pub fn secure(mut self, secure: bool) -> Self {
        self.overrides = self.overrides.secure(secure);
        self
    }

    /// Sets the highest rating to show. PHP: `maximumRating`.
    pub fn maximum_rating(mut self, rating: Rating) -> Self {
        self.overrides = self.overrides.maximum_rating(rating);
        self
    }

    /// Leaves the rating out, so Gravatar applies its own default rating of `g`.
    pub fn without_maximum_rating(mut self) -> Self {
        self.overrides = self.overrides.without_maximum_rating();
        self
    }

    /// Always shows the fallback image. PHP: `forceDefault`.
    pub fn force_default(mut self, force: bool) -> Self {
        self.overrides = self.overrides.force_default(force);
        self
    }

    /// Adds a file extension to the hash. PHP: `forceExtension`.
    pub fn force_extension(mut self, extension: Extension) -> Self {
        self.overrides = self.overrides.force_extension(extension);
        self
    }

    /// Leaves the file extension out.
    pub fn without_extension(mut self) -> Self {
        self.overrides = self.overrides.without_extension();
        self
    }

    /// Layers more changes over the ones already made.
    pub fn overrides(mut self, overrides: Overrides) -> Self {
        self.overrides = self.overrides.merged_with(overrides);
        self
    }

    fn resolved(&self) -> Result<Resolved<'_>, Error> {
        self.gravatar
            .resolved(self.group.as_deref(), Some(&self.overrides))
    }

    /// The resolved settings of the URL.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownGroup`] when no group has the name given to [`group`](PendingUrl::group).
    pub fn options(&self) -> Result<Options, Error> {
        Ok(self.resolved()?.to_options())
    }

    /// The URL for an email address.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidEmail`] when the address isn't valid, then [`Error::UnknownGroup`] when no
    /// group has the name given to [`group`](PendingUrl::group).
    pub fn url(&self, email: &str) -> Result<GravatarUrl, Error> {
        if !is_valid_email(email) {
            return Err(Error::InvalidEmail);
        }
        let mut out = String::with_capacity(112);
        let resolved = self.resolved()?;
        resolved.write_start(&mut out);
        write_hex(&mut out, &sha256_of(email));
        resolved.write_tail(&mut out);
        Ok(GravatarUrl::new(out))
    }

    /// The URL for a hash, without validating an address.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownGroup`] when no group has the name given to [`group`](PendingUrl::group).
    pub fn url_for_hash(&self, hash: &EmailHash) -> Result<GravatarUrl, Error> {
        let mut out = String::with_capacity(112);
        let resolved = self.resolved()?;
        resolved.write_start(&mut out);
        out.push_str(hash.as_str());
        resolved.write_tail(&mut out);
        Ok(GravatarUrl::new(out))
    }
}

/// Turns the status of an `exists()` probe into an answer: `200` means the address has an avatar
/// and `404` means it has none at the probe's rating: the probe keeps the configured rating, and
/// Gravatar answers `404` when the user's image is rated above it. Any other status is `None`:
/// Gravatar answers nothing else for a
/// well-formed probe, and a redirect, an error or a rate limit isn't an answer.
///
/// PHP searched for the text `200` anywhere in the first status line, so a `5200` counted as found.
///
/// ```
/// use laravel_rust_gravatar_core::exists_from_status;
///
/// assert_eq!(exists_from_status(200), Some(true));
/// assert_eq!(exists_from_status(404), Some(false));
/// assert_eq!(exists_from_status(5200), None);
/// ```
#[must_use]
pub const fn exists_from_status(status: u16) -> Option<bool> {
    match status {
        200 => Some(true),
        404 => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "08168cd80dfd534ab0f10af10f1303fe00af2d43ab5c1432360d137f8197e17a";
    const B: &str = "e8f39b3e1382367d6d41ab34dc270d4e7533f978c9e9a775dfe2185b2f96b96c";

    fn thumbnail() -> Groups {
        let mut groups = Groups::new();
        groups
            .insert(
                "thumbnail",
                Overrides::new().size(Size::new(48).unwrap()).secure(true),
            )
            .unwrap();
        groups
            .insert("bare", Overrides::new().without_extension().without_fallback())
            .unwrap();
        groups
    }

    #[test]
    fn default_is_php_default() {
        let gravatar = Gravatar::default();
        assert_eq!(gravatar.default_options(), &Options::php_defaults());
        assert_eq!(gravatar.group_names().count(), 0);
        let url = format!("https://www.gravatar.com/avatar/{A}.jpg?s=80&d=mp&r=g");
        assert_eq!(gravatar.url("a@example.com").unwrap().as_str(), url);
        assert_eq!(gravatar.url_in("a@example.com", "default").unwrap().as_str(), url);
        assert_eq!(gravatar.with().url("a@example.com").unwrap().as_str(), url);
        assert_eq!(gravatar.options("default").unwrap(), Options::php_defaults());
    }

    #[test]
    fn named_groups_layer_over_default() {
        let gravatar = Gravatar::default().groups(thumbnail());
        assert_eq!(
            gravatar.url_in("a@example.com", "thumbnail").unwrap().as_str(),
            format!("https://secure.gravatar.com/avatar/{A}.jpg?s=48&d=mp&r=g")
        );
        assert_eq!(
            gravity(&gravatar, "bare"),
            format!("https://www.gravatar.com/avatar/{A}?s=80&r=g")
        );
        assert_eq!(gravatar.group_names().collect::<Vec<_>>(), ["bare", "thumbnail"]);
        // A group doesn't change the default group or other calls.
        assert_eq!(
            gravatar.url("b@example.com").unwrap().as_str(),
            format!("https://www.gravatar.com/avatar/{B}.jpg?s=80&d=mp&r=g")
        );
    }

    fn gravity(gravatar: &Gravatar, group: &str) -> String {
        gravatar.url_in("a@example.com", group).unwrap().into_string()
    }

    #[test]
    fn unknown_group_is_a_typed_error_after_email_validation() {
        let gravatar = Gravatar::default().groups(thumbnail());
        assert_eq!(
            gravatar.url_in("a@example.com", "missing"),
            Err(Error::UnknownGroup("missing".into()))
        );
        assert_eq!(
            gravatar.url_in("a@example.com", "DEFAULT"),
            Err(Error::UnknownGroup("DEFAULT".into()))
        );
        // PHP checks the email before it looks the group up.
        assert_eq!(
            gravatar.url_in("not an email", "missing"),
            Err(Error::InvalidEmail)
        );
        assert_eq!(
            gravatar.with().group("missing").url("a@example.com"),
            Err(Error::UnknownGroup("missing".into()))
        );
        assert_eq!(
            gravatar.options("missing"),
            Err(Error::UnknownGroup("missing".into()))
        );
        assert!(gravatar.options("thumbnail").unwrap().size == Some(Size::new(48).unwrap()));
    }

    #[test]
    fn pending_changes_layer_last_and_do_not_stick() {
        let gravatar = Gravatar::default().groups(thumbnail());
        let pending = gravatar
            .fallback(Fallback::Retro)
            .group("thumbnail")
            .size(Size::new(64).unwrap())
            .fallback(Fallback::Blank);
        assert_eq!(
            pending.url("a@example.com").unwrap().as_str(),
            format!("https://secure.gravatar.com/avatar/{A}.jpg?s=64&d=blank&r=g")
        );
        assert_eq!(pending.options().unwrap().size, Some(Size::new(64).unwrap()));
        // The same builder gives the same URL again; the base is untouched.
        assert_eq!(pending.url("a@example.com"), pending.url("a@example.com"));
        assert_eq!(
            gravatar.url("a@example.com").unwrap().as_str(),
            format!("https://www.gravatar.com/avatar/{A}.jpg?s=80&d=mp&r=g")
        );
    }

    #[test]
    fn probe_clears_forcedefault_and_sets_404() {
        let forced = Gravatar::new(Overrides::new().force_default(true));
        assert!(
            forced
                .url("a@example.com")
                .unwrap()
                .as_str()
                .ends_with("&forcedefault=y")
        );
        assert_eq!(
            forced.exists_url("a@example.com").unwrap().as_str(),
            format!("https://www.gravatar.com/avatar/{A}.jpg?s=80&d=404&r=g")
        );
        // exists() keeps the size, rating, extension and host.
        let custom = Gravatar::new(
            Overrides::new()
                .size(Size::new(128).unwrap())
                .secure(true)
                .maximum_rating(Rating::Pg)
                .force_extension(Extension::Png),
        );
        assert_eq!(
            custom.exists_url("a@example.com").unwrap().as_str(),
            format!("https://secure.gravatar.com/avatar/{A}.png?s=128&d=404&r=pg")
        );
        assert_eq!(forced.exists_url("not an email"), Err(Error::InvalidEmail));
    }

    #[test]
    fn hashes_build_urls_without_validation() {
        let gravatar = Gravatar::default();
        let hash = EmailHash::of("a@example.com");
        assert_eq!(
            gravatar.url_for_hash(&hash),
            gravatar.url("a@example.com").unwrap()
        );
        assert_eq!(
            gravatar.with().url_for_hash(&hash).unwrap(),
            gravatar.url("a@example.com").unwrap()
        );
        let md5 = EmailHash::from_hex("0bc83cb571cd1c50ba520f5fef2337b8").unwrap();
        assert!(
            gravatar
                .url_for_hash(&md5)
                .as_str()
                .contains("/avatar/0bc83cb571cd1c50ba520f5fef2337b8.jpg")
        );
    }

    #[test]
    fn maps_statuses() {
        assert_eq!(exists_from_status(200), Some(true));
        assert_eq!(exists_from_status(404), Some(false));
        for status in [201, 301, 302, 400, 429, 500, 5200] {
            assert_eq!(exists_from_status(status), None);
        }
    }

    #[test]
    fn new_layers_over_php_defaults() {
        let gravatar = Gravatar::new(Overrides::new().secure(true).without_extension());
        assert_eq!(
            gravatar.url("a@example.com").unwrap().as_str(),
            format!("https://secure.gravatar.com/avatar/{A}?s=80&d=mp&r=g")
        );
    }
}
