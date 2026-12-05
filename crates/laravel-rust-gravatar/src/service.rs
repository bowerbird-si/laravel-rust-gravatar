//! The `Gravatar` service: URL building and the `exists()` probe. PHP: the `gravatar` binding in
//! Laravel's container, which the facade resolves.

use std::fmt;

use laravel::http::client::{self, Client};
use laravel::time::ExactDuration;
use laravel_rust_gravatar_core as core;
use laravel_rust_gravatar_core::{EmailHash, Fallback, GravatarUrl, PendingUrl};

use crate::config::Timeout;

/// Builds Gravatar image URLs and asks Gravatar whether an address has an avatar. PHP: the `gravatar`
/// singleton, resolved from the container or through the facade.
///
/// Register [`GravatarServiceProvider`](crate::GravatarServiceProvider) and inject the service, or
/// call the helpers in this crate's root. Without an application, build one from
/// [`GravatarConfig`](crate::GravatarConfig).
///
/// ```
/// use laravel_rust_gravatar::{Gravatar, GravatarConfig};
///
/// let gravatar = Gravatar::from_config(&GravatarConfig::from_env(&laravel::config::Env::default()));
/// assert_eq!(
///     gravatar.url("someone@example.com")?,
///     "https://www.gravatar.com/avatar/72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab.jpg?s=80&d=mp&r=g"
/// );
/// # Ok::<(), laravel_rust_gravatar::Error>(())
/// ```
#[derive(Clone)]
pub struct Gravatar {
    core: core::Gravatar,
    client: Client,
    timeout: Timeout,
}

impl fmt::Debug for Gravatar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Gravatar")
            .field("core", &self.core)
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

impl Gravatar {
    /// A service that waits `timeout` for Gravatar's answer to `exists()`.
    pub fn new(core: core::Gravatar, timeout: Timeout) -> Self {
        Self {
            core,
            client: probe_client(),
            timeout,
        }
    }

    /// A service configured as the application's `gravatar` section says.
    pub fn from_config(config: &crate::config::GravatarConfig) -> Self {
        Self::new(config.core(), config.timeout)
    }

    /// The URL builder, for everything this service doesn't repeat.
    #[must_use]
    pub const fn core(&self) -> &core::Gravatar {
        &self.core
    }

    /// How long `exists()` waits for an answer.
    #[must_use]
    pub const fn timeout(&self) -> Timeout {
        self.timeout
    }

    /// The URL for an email address under the `default` group. PHP: `Gravatar::get($email)`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidEmail`](core::Error::InvalidEmail) when the address isn't valid.
    pub fn url(&self, email: &str) -> Result<GravatarUrl, core::Error> {
        self.core.url(email)
    }

    /// The URL for an email address under a named configuration group. PHP:
    /// `Gravatar::get($email, $group)`.
    ///
    /// # Errors
    ///
    /// [`core::Error::InvalidEmail`] when the address isn't valid, then
    /// [`core::Error::UnknownGroup`] when no group has that name.
    pub fn url_in(&self, email: &str, group: &str) -> Result<GravatarUrl, core::Error> {
        self.core.url_in(email, group)
    }

    /// The URL for a hash computed elsewhere, without validating an address.
    pub fn url_for_hash(&self, hash: &EmailHash) -> GravatarUrl {
        self.core.url_for_hash(hash)
    }

    /// The URL `exists()` requests, without sending it: `d=404` and no `forcedefault`.
    ///
    /// # Errors
    ///
    /// [`core::Error::InvalidEmail`] when the address isn't valid.
    pub fn exists_url(&self, email: &str) -> Result<GravatarUrl, core::Error> {
        self.core.exists_url(email)
    }

    /// Starts a URL with changes of its own. PHP: the array passed to `Gravatar::get($email, [...])`.
    pub fn with(&self) -> PendingUrl {
        self.core.with()
    }

    /// Starts a URL with another fallback image, which applies to that URL only. PHP:
    /// `Gravatar::fallback($fallback)->get($email)`.
    pub fn fallback(&self, fallback: Fallback) -> PendingUrl {
        self.core.fallback(fallback)
    }

    /// Whether Gravatar has an avatar for an email address. PHP: `Gravatar::exists($email)`.
    ///
    /// The service sends one `HEAD` request to the probe URL, which carries `d=404`, follows no
    /// redirect and waits [`timeout`](Gravatar::timeout). `200` means the address has an avatar
    /// and `404` means it has none at the configured rating: the probe keeps that rating, and
    /// Gravatar answers `404` when the user's image is rated above it.
    ///
    /// # Errors
    ///
    /// [`ExistsError::Invalid`] when the address isn't valid, and nothing is requested.
    /// [`ExistsError::TimedOut`], [`ExistsError::Unreachable`] or [`ExistsError::UnexpectedStatus`]
    /// when Gravatar gives no answer. A failed request is never reported as `false`.
    pub async fn exists(&self, email: &str) -> Result<bool, ExistsError> {
        let url = self.core.exists_url(email)?;
        self.probe(url.as_str()).await
    }

    /// Sends the probe to `url` and reads Gravatar's answer from its status.
    async fn probe(&self, url: &str) -> Result<bool, ExistsError> {
        let request = self
            .client
            .head(url)
            .timeout(ExactDuration::from(self.timeout.duration()));
        let response = request
            .await
            .map_err(|error| ExistsError::of(&error, url, self.timeout))?;
        match core::exists_from_status(response.status().as_u16()) {
            Some(found) => Ok(found),
            None => Err(ExistsError::UnexpectedStatus(response.status().as_u16())),
        }
    }
}

/// The client `exists()` sends with: it follows no redirect and the transport retries nothing, so
/// one call is one request and a redirect isn't mistaken for an answer.
fn probe_client() -> Client {
    Client::new().configure_transport(|transport| {
        transport
            .redirect(client::reqwest::redirect::Policy::none())
            .retry(client::reqwest::retry::never())
    })
}

/// Why `exists()` couldn't say whether an address has an avatar.
///
/// No message contains the probe URL: its path holds the hash of the email address.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ExistsError {
    /// The email address isn't valid. PHP throws `InvalidEmailException` before making a request.
    #[error(transparent)]
    Invalid(#[from] core::Error),

    /// Gravatar didn't answer within the configured timeout. PHP waited for its socket timeout and
    /// then returned `false`.
    #[error("Gravatar did not answer within {0}")]
    TimedOut(Timeout),

    /// Gravatar couldn't be reached: no connection, a DNS or TLS failure, or a request that couldn't
    /// be sent. PHP returned `false` for all of these.
    #[error("{0}")]
    Unreachable(String),

    /// Gravatar answered with a status other than `200` and `404`, a redirect or a rate limit for
    /// example. PHP called every status but one containing `200` "no avatar", whatever the cause.
    #[error("Gravatar answered with HTTP {0} instead of 200 or 404")]
    UnexpectedStatus(u16),
}

impl ExistsError {
    /// The error for a request that got no usable response, with the probe URL removed from the
    /// client's message.
    fn of(error: &client::Error, url: &str, timeout: Timeout) -> Self {
        if error.is_timeout() {
            return Self::TimedOut(timeout);
        }
        let message = error.to_string();
        let without_query = url.split(['?', '#']).next().unwrap_or(url);
        Self::Unreachable(
            message
                .replace(url, "Gravatar")
                .replace(without_query, "Gravatar"),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::Duration;

    use super::*;

    const HASH: &str = "72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab";
    const SOMEONE: &str = "https://www.gravatar.com/avatar/72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab.jpg?s=80&d=mp&r=g";

    fn service() -> Gravatar {
        Gravatar::new(core::Gravatar::default(), Timeout::from_secs(1).unwrap())
    }

    #[test]
    fn delegates_url_building() {
        let service = service();
        assert_eq!(service.url("someone@example.com").unwrap().as_str(), SOMEONE);
        assert_eq!(service.url("not an email"), Err(core::Error::InvalidEmail));
        assert!(
            service
                .fallback(Fallback::Retro)
                .url("someone@example.com")
                .unwrap()
                .as_str()
                .contains("&d=retro&")
        );
        assert_eq!(service.timeout(), Timeout::from_secs(1).unwrap());
        assert_eq!(service.core().default_options(), &core::Options::php_defaults());
    }

    #[test]
    fn error_messages_hold_no_hash() {
        let cases = [
            (
                ExistsError::TimedOut(Timeout::DEFAULT),
                "Gravatar did not answer within 5s",
            ),
            (
                ExistsError::Unreachable("the HTTP request to Gravatar failed: dns error".into()),
                "the HTTP request to Gravatar failed: dns error",
            ),
            (
                ExistsError::UnexpectedStatus(302),
                "Gravatar answered with HTTP 302 instead of 200 or 404",
            ),
        ];
        for (error, message) in cases {
            assert_eq!(error.to_string(), message);
            assert!(!format!("{error:?}").contains(HASH));
        }
    }

    /// A local HTTP server that answers every request with `response`, or never answers when
    /// `response` is `None`. Returns its base URL and the thread's handle.
    fn server(response: Option<&'static str>) -> (String, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut buffer = [0u8; 2048];
                let _ = stream.read(&mut buffer);
                if let Some(response) = response {
                    let _ = stream.write_all(response.as_bytes());
                }
                // With no response, hold the connection open until the client gives up.
                std::thread::sleep(Duration::from_secs(3));
            }
        });
        (base, handle)
    }

    fn test_app() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = test_app)]
    async fn probe_reads_the_status_and_follows_no_redirect(app: laravel::Application) {
        let (base, _server) = server(Some(
            "HTTP/1.1 302 Found\r\nLocation: /elsewhere\r\nContent-Length: 0\r\n\r\n",
        ));
        app.scope(async || {
            let service = service();
            assert_eq!(
                service.probe(&format!("{base}/redirect")).await,
                Err(ExistsError::UnexpectedStatus(302))
            );
        })
        .await;
    }

    #[laravel::test(app = test_app)]
    async fn probe_times_out(app: laravel::Application) {
        let (base, _server) = server(None);
        app.scope(async || {
            let service = Gravatar::new(core::Gravatar::default(), Timeout::from_secs(1).unwrap());
            assert_eq!(
                service.probe(&format!("{base}/hang")).await,
                Err(ExistsError::TimedOut(Timeout::from_secs(1).unwrap()))
            );
        })
        .await;
    }

    #[laravel::test(app = test_app)]
    async fn probe_answers_found_or_not(app: laravel::Application) {
        let (base, _server) = server(Some("HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n"));
        app.scope(async || {
            assert_eq!(service().probe(&format!("{base}/hit")).await, Ok(true));
        })
        .await;
    }
}
