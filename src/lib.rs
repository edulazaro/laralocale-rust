//! The current locale for Laravel Rust.
//!
//! Laravel keeps the locale on the application (`App::getLocale`, `App::setLocale`). Laravel Rust
//! 0.1 has no localization, so this crate provides it: the same four functions, a scope for jobs
//! and commands, and a middleware that detects the locale of each request.
//!
//! ```ignore
//! laralocale::get_locale();            // "en" outside a request, the request's locale inside one
//! laralocale::set_locale("es");        // for the rest of the request
//! laralocale::is_locale("es");         // true
//! laralocale::get_fallback_locale();   // "en"
//!
//! laralocale::with_locale("ca", async { send_the_newsletter().await }).await;
//! ```
//!
//! The locale lives in a task-local, so every request has its own and requests never see each
//! other's. Packages that translate, such as Laratext, Laralang and Larablog, read it with
//! [`get_locale`] and need nothing else from this crate.
//!
//! It is the Laravel Rust counterpart of the locale that Laravel itself holds in PHP, and it
//! targets Laravel Rust 0.1 (beta), whose API it follows until 1.0.

pub mod config;
pub mod detect;
pub mod locale;
pub mod provider;

pub use config::{DetectSettings, DetectSource, LocaleConfig};
pub use detect::DetectLocale;
pub use locale::{get_fallback_locale, get_locale, is_locale, set_locale, with_locale};
pub use provider::LaralocaleServiceProvider;
