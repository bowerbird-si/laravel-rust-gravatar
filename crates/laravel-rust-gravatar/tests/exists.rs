//! `exists()` against faked answers: the request it sends and the errors it reports.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test setup fails on invalid input"
)]

use laravel::container::Inject;
use laravel::http::Method;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel_rust_gravatar as adapter;
use laravel_rust_gravatar::{Error, ExistsError, Gravatar, Overrides, Timeout};

mod support;

const HASH: &str = "72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab";
const SOMEONE: &str = "someone@example.com";
const PROBE: &str = "https://www.gravatar.com/avatar/72497f475e4f76d0b28f57c73a084ece576d170874eba3ee2609d9afe4b71aab.jpg?s=80&d=404&r=g";

async fn service() -> Inject<Gravatar> {
    laravel::resolve::<Gravatar>().await.unwrap()
}

fn keeps_the_other_settings() -> Application {
    support::builder(&[
        ("GRAVATAR_SIZE", "128"),
        ("GRAVATAR_SECURE", "true"),
        ("GRAVATAR_MAXIMUM_RATING", "pg"),
        ("GRAVATAR_FORCE_EXTENSION", "png"),
    ])
    .create()
}

#[laravel::test(app = support::app)]
async fn exists_sends_one_head_request_with_d_404(_app: Application) {
    let http = client::fake().with("*", 200).prevent_stray_requests();
    assert!(service().await.exists(SOMEONE).await.unwrap());
    http.assert_sent(|request| request.method() == Method::HEAD && request.url() == PROBE);
    http.assert_sent_count(1);
}

#[laravel::test(app = support::app)]
async fn exists_is_false_on_404(_app: Application) {
    let _http = client::fake().with("*", 404).prevent_stray_requests();
    assert!(!service().await.exists(SOMEONE).await.unwrap());
}

#[laravel::test(app = support::app)]
async fn exists_drops_forcedefault_from_the_probe(_app: Application) {
    // PHP kept `forcedefault=y`, so Gravatar answered 404 for every address.
    let http = client::fake().with("*", 200).prevent_stray_requests();
    let forced = Gravatar::new(
        adapter::core::Gravatar::new(Overrides::new().force_default(true)),
        Timeout::DEFAULT,
    );
    assert!(forced.url(SOMEONE).unwrap().as_str().ends_with("&forcedefault=y"));
    assert!(forced.exists(SOMEONE).await.unwrap());
    http.assert_sent(|request| request.url() == PROBE);
}

#[laravel::test(app = support::app)]
async fn exists_reports_other_statuses(_app: Application) {
    // PHP called every status but one containing "200" "no avatar". (A real response can't carry
    // a status like 5200; the core tests cover that mapping.)
    for status in [201, 204, 302, 400, 429, 500, 503] {
        let _http = client::fake().with("*", status).prevent_stray_requests();
        assert_eq!(
            service().await.exists(SOMEONE).await,
            Err(ExistsError::UnexpectedStatus(status)),
            "{status}"
        );
    }
}

#[laravel::test(app = support::app)]
async fn exists_reports_a_failed_request_and_names_no_hash(_app: Application) {
    let _http = client::fake()
        .with("*", client::failed_connection())
        .prevent_stray_requests();
    let error = service().await.exists(SOMEONE).await.unwrap_err();
    let ExistsError::Unreachable(message) = &error else {
        panic!("{error:?}")
    };
    assert!(!format!("{error:?}").contains(HASH), "{error:?}");
    assert!(!message.contains(HASH), "{message}");
}

#[laravel::test(app = support::app)]
async fn exists_rejects_an_invalid_address_without_a_request(_app: Application) {
    let http = client::fake().prevent_stray_requests();
    assert_eq!(
        service().await.exists("not an email").await,
        Err(ExistsError::Invalid(Error::InvalidEmail))
    );
    http.assert_nothing_sent();
}

#[laravel::test(app = keeps_the_other_settings)]
async fn the_probe_keeps_size_rating_extension_and_host(_app: Application) {
    let http = client::fake().with("*", 404).prevent_stray_requests();
    assert!(!service().await.exists(SOMEONE).await.unwrap());
    http.assert_sent(|request| {
        request.url() == format!("https://secure.gravatar.com/avatar/{HASH}.png?s=128&d=404&r=pg")
    });
}

#[laravel::test(app = support::app)]
async fn the_exists_helper_matches_the_service(_app: Application) {
    let _http = client::fake().with("*", 200).prevent_stray_requests();
    assert!(adapter::exists(SOMEONE).await.unwrap());
    assert_eq!(
        adapter::exists("not an email").await.unwrap_err().to_string(),
        "Please specify a valid email address"
    );
}
