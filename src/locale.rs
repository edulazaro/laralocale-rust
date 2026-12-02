use std::cell::RefCell;
use std::future::Future;

use laravel::context::Context;

use crate::config::LocaleConfig;

tokio::task_local! {
    static CURRENT: RefCell<String>;
}

/// The locale of the current request or scope.
///
/// Inside a request that went through `DetectLocale`, or inside `with_locale`, it is the locale
/// of that unit of work. Anywhere else it is the configured default, `locale` in `LocaleConfig`.
pub fn get_locale() -> String {
    CURRENT
        .try_with(|current| current.borrow().clone())
        .unwrap_or_else(|_| configured(|config| config.locale.clone()))
}

/// Change the locale for the rest of the current request or scope.
///
/// Every `get_locale` after it, in the handler, the views and the middleware that run later,
/// returns the new locale. Other requests are not affected. Nothing is validated: the locale
/// does not have to be a supported one.
///
/// Outside a request or `with_locale` there is nowhere to keep the locale, so the call is ignored
/// and a warning is logged.
pub fn set_locale(locale: &str) {
    let stored = CURRENT.try_with(|current| *current.borrow_mut() = locale.to_owned());

    if stored.is_err() {
        tracing::warn!(
            locale,
            "set_locale was called outside a request or with_locale and was ignored"
        );
    }
}

/// Whether the current locale is exactly this one.
pub fn is_locale(locale: &str) -> bool {
    get_locale() == locale
}

/// The configured fallback locale, `fallback_locale` in `LocaleConfig`.
pub fn get_fallback_locale() -> String {
    configured(|config| config.fallback_locale.clone())
}

/// Run a future with a locale, for jobs, commands and tests.
///
/// The locale applies to the future and to what it awaits, and is gone when it ends. Scopes nest,
/// and a `set_locale` inside one does not leak into the one around it. A task you spawn with
/// `tokio::spawn` does not inherit it: wrap its future in `with_locale` as well.
///
/// ```ignore
/// laralocale::with_locale("es", async {
///     assert_eq!(laralocale::get_locale(), "es");
/// })
/// .await;
/// ```
pub async fn with_locale<F: Future>(locale: impl Into<String>, future: F) -> F::Output {
    CURRENT.scope(RefCell::new(locale.into()), future).await
}

/// Reads a setting of the application's `LocaleConfig`, or of the defaults when there is no
/// application, such as in a plain `tokio` test.
fn configured(read: impl Fn(&LocaleConfig) -> String) -> String {
    if Context::current().is_none() {
        return read(&LocaleConfig::default());
    }

    let config = laravel::config();

    match config.get::<LocaleConfig>() {
        Some(section) => read(section),
        None => read(&LocaleConfig::default()),
    }
}
