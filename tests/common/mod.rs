#![allow(dead_code)]

use laralocale::{DetectSource, LaralocaleServiceProvider, LocaleConfig, PreferredLocale, locale, set_locale};
use laravel::config::Config;
use laravel::container::Registrar;
use laravel::foundation::{ApplicationBuilder, ServiceProvider};
use laravel::http::{Middleware, Next, Request, Response};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::view::view;

/// What the tests' routes serve: the locale the request sees.
pub struct Routes;

impl ServiceProvider for Routes {
    fn register(&self, app: &mut Registrar) {
        app.routing().web(|route| {
            route.get("/locale", current);
            route.get("/slow", slow);
            route.get("/switch", switch);
            route.get("/page", page);
            route.get("/preferred", preferred);
            route.get("/negotiated", current).middleware(Negotiate);
            route.get("/ca/locale", current).middleware(UrlPrefix);
            route.get("/ca/page", page).middleware(UrlPrefix);
        });

        app.routing().api(|route| {
            route.get("/locale", current);
            route.get("/detected", current).middleware(laralocale::DetectLocale);
        });
    }
}

async fn preferred(request: Request) -> String {
    request.preferred_locale()
}

/// The middleware of the README: the locale of the request is the one its header prefers.
pub struct Negotiate;

impl Middleware for Negotiate {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        set_locale(request.preferred_locale());

        Ok(next.run(request).await)
    }
}

async fn current() -> String {
    locale()
}

/// Gives other requests the chance to run while this one is in flight.
async fn slow() -> String {
    let before = locale();

    tokio::task::yield_now().await;
    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    tokio::task::yield_now().await;

    format!("{before}:{}", locale())
}

/// Changes the locale in the handler and shows both sides.
async fn switch() -> String {
    let before = locale();

    set_locale("pt-BR");

    format!("{before}>{}", locale())
}

async fn page() -> laravel::Result<laravel::view::Html> {
    view("t::locale", ()).render()
}

/// What Laralang does: set the locale from the URL prefix, after `DetectLocale` ran.
pub struct UrlPrefix;

impl Middleware for UrlPrefix {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if request.path().starts_with("/ca/") {
            set_locale("ca");
        }

        Ok(next.run(request).await)
    }
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(LaralocaleServiceProvider::new().with_detection());
            providers.add(Routes);
        })
        .with_views(|views, _| {
            views.namespace("t", "tests/views");
        })
        .with_config(|config, _| {
            let locale = config.section_mut::<LocaleConfig>();

            locale.supported = ["en", "es", "ca", "pt-BR"].map(str::to_owned).to_vec();
        })
}

/// An application with the default order: query, session, cookie, header.
pub fn app() -> Application {
    configure().create()
}

/// An application that detects from the header first, then the cookie.
pub fn header_first() -> Application {
    with_sources(&[DetectSource::Header, DetectSource::Cookie])
}

/// An application that detects from the session first, then the query.
pub fn session_first() -> Application {
    with_sources(&[DetectSource::Session, DetectSource::Query])
}

/// An application that detects from nothing.
pub fn no_sources() -> Application {
    with_sources(&[])
}

fn with_sources(sources: &[DetectSource]) -> Application {
    let sources = sources.to_vec();

    configure()
        .with_config(move |config: &mut Config, _| {
            config.section_mut::<LocaleConfig>().detect.sources = sources;
        })
        .create()
}

/// An application whose default locale is Catalan and whose cookie and query have other names.
pub fn catalan() -> Application {
    configure()
        .with_env("APP_LOCALE", "ca")
        .with_env("APP_FALLBACK_LOCALE", "es")
        .with_config(|config, _| {
            let detect = &mut config.section_mut::<LocaleConfig>().detect;

            detect.cookie = "lang".to_owned();
            detect.query = "lang".to_owned();
            detect.session = "lang".to_owned();
        })
        .create()
}

/// An application with no `supported` list.
pub fn unlisted() -> Application {
    configure()
        .with_config(|config, _| {
            config.section_mut::<LocaleConfig>().supported = Vec::new();
        })
        .create()
}

/// An application whose provider does not detect: it only gives each request a scope, as the
/// framework's own localization does, and the application sets the locale itself.
pub fn manual() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(LaralocaleServiceProvider::new());
            providers.add(Routes);
        })
        .with_config(|config, _| {
            config.section_mut::<LocaleConfig>().supported = ["en", "es"].map(str::to_owned).to_vec();
        })
        .create()
}

/// The same, with a default locale that has a file of its own.
pub fn spanish() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_BASE_PATH", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures"))
        .with_env("APP_LOCALE", "es")
        .with_providers(|providers| {
            providers.add(LaralocaleServiceProvider::new());
            providers.add(Routes);
        })
        .create()
}

/// An application with no `supported` list and a `lang` directory with `es`, `ca` and `pt_BR`.
pub fn translated() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_BASE_PATH", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures"))
        .with_env("APP_FALLBACK_LOCALE", "es")
        .with_providers(|providers| {
            providers.add(LaralocaleServiceProvider::new());
            providers.add(Routes);
        })
        .create()
}

/// `assert_see` matches a substring, and a locale such as `en` is a substring of too much.
pub trait AssertsBody {
    fn assert_body(&self, expected: &str) -> &Self;
}

impl AssertsBody for TestResponse {
    fn assert_body(&self, expected: &str) -> &Self {
        self.assert_ok();
        assert_eq!(self.text(), expected);

        self
    }
}
