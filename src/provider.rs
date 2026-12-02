use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::detect::DetectLocale;

/// Wires the current locale into the application: the configuration, the `DetectLocale`
/// middleware in the `web` group and the `locale()` function in the views.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(LaralocaleServiceProvider::new());
/// })
/// ```
#[derive(Debug, Clone, Default)]
pub struct LaralocaleServiceProvider {
    without_middleware: bool,
}

impl LaralocaleServiceProvider {
    /// A provider that adds `DetectLocale` to the `web` group.
    pub fn new() -> Self {
        Self::default()
    }

    /// Do not add `DetectLocale` to any group. Use it when you attach the middleware yourself,
    /// such as to the `api` group or to a few routes.
    #[must_use]
    pub fn without_middleware(mut self) -> Self {
        self.without_middleware = true;

        self
    }
}

impl ServiceProvider for LaralocaleServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        if !self.without_middleware {
            app.middleware().web(|web| {
                if !web.contains::<DetectLocale>() {
                    web.append(DetectLocale);
                }
            });
        }

        #[cfg(feature = "minijinja")]
        app.views().minijinja(|environment| {
            environment.add_function("locale", crate::get_locale);
        });
    }
}
