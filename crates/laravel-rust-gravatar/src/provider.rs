//! The service provider. PHP: `Creativeorange\Gravatar\GravatarServiceProvider`.

use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::Gravatar;
use crate::config::GravatarConfig;

/// Registers the `gravatar` configuration, the [`Gravatar`] service and, with the default
/// `minijinja` feature, the `gravatar` template function. With `oxblade` enabled, it also
/// registers the Blade helper and image component for `oxblade_laravel::BladeServiceProvider`.
///
/// PHP discovers the provider through Composer and publishes `config/gravatar.php`. Here the
/// application registers it in its builder and configures the package with environment variables
/// and the `gravatar` configuration section:
///
/// ```
/// use laravel::Application;
/// use laravel_rust_gravatar::GravatarServiceProvider;
///
/// let _builder = Application::configure().with_providers(|providers| {
///     providers.add(GravatarServiceProvider);
/// });
/// ```
///
/// PHP's `boot()` publishes the configuration file and its `provides()` returns an empty array;
/// neither has an equivalent here.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GravatarServiceProvider;

impl ServiceProvider for GravatarServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);

        #[cfg(feature = "oxblade")]
        oxblade_laravel::try_register_blade_extensions(config, |builder, config| {
            Ok(crate::blade::register(
                builder,
                config.section::<GravatarConfig>().core(),
            ))
        });
    }

    fn register(&self, app: &mut Registrar) {
        // PHP: `$this->app->singleton('gravatar', ...)`. The factory runs the first time the
        // service is resolved, so it sees the application's final configuration.
        app.singleton(|app: Container| async move {
            Ok(Gravatar::from_config(app.config().section::<GravatarConfig>()))
        });

        #[cfg(feature = "minijinja")]
        {
            let gravatar = app.config().section::<GravatarConfig>().core();
            app.views()
                .minijinja(move |env| crate::views::register(env, gravatar.clone()));
        }
    }
}
