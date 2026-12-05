//! Applications with the provider registered, as a consuming application builds them.

use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel_rust_gravatar::GravatarServiceProvider;

/// A testing application with the provider, the given environment variables and a view namespace
/// that holds the test templates.
pub fn builder(env: &[(&str, &str)]) -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(env.iter().copied())
        .with_providers(|providers| {
            providers.add(GravatarServiceProvider);
        })
        .with_views(|views, _| {
            views.namespace("gravatar-test", laravel::embed!("tests/views"));
        })
}

/// The application with no variable set, so PHP's shipped defaults apply.
pub fn app() -> Application {
    builder(&[]).create()
}
