use laravel::config::Section;

/// Where `DetectLocale` looks for the locale of a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectSource {
    /// The session value named by `detect.session`.
    Session,
    /// The cookie named by `detect.cookie`.
    Cookie,
    /// The `Accept-Language` header, honouring q-values.
    Header,
    /// The query string parameter named by `detect.query`.
    Query,
}

/// How `DetectLocale` detects the locale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectSettings {
    /// The sources to try, in order. The first one that yields a supported locale wins.
    pub sources: Vec<DetectSource>,
    /// The session key.
    pub session: String,
    /// The cookie name.
    pub cookie: String,
    /// The query string parameter.
    pub query: String,
}

impl Default for DetectSettings {
    fn default() -> Self {
        Self {
            sources: vec![
                DetectSource::Query,
                DetectSource::Session,
                DetectSource::Cookie,
                DetectSource::Header,
            ],
            session: "locale".to_owned(),
            cookie: "locale".to_owned(),
            query: "locale".to_owned(),
        }
    }
}

/// The package's configuration, the equivalent of Laravel's `app.locale` and `app.fallback_locale`
/// plus the `supported` and `detect` settings.
///
/// `locale` and `fallback_locale` read `APP_LOCALE` and `APP_FALLBACK_LOCALE`, as Laravel's
/// `config/app.php` does. The rest is set in `src/app.rs` with `with_config`.
#[derive(Debug, Clone, Section)]
pub struct LocaleConfig {
    /// The default locale: what `get_locale` returns outside a request, and what a request gets
    /// when nothing it carries names a supported locale.
    #[env("APP_LOCALE", default = "en")]
    pub locale: String,

    /// The locale translations fall back to. `get_fallback_locale` returns it.
    #[env("APP_FALLBACK_LOCALE", default = "en")]
    pub fallback_locale: String,

    /// The locales `DetectLocale` accepts. Empty means only `locale`.
    pub supported: Vec<String>,

    /// How `DetectLocale` detects the locale.
    pub detect: DetectSettings,
}

impl LocaleConfig {
    /// The supported locale that a detected value stands for, spelled as `supported` spells it.
    ///
    /// The comparison ignores case and treats `_` as `-`. A value such as `es-ES` matches `es-ES`
    /// exactly, then a supported `es`, then the first supported locale of the same language, such
    /// as `es-MX`.
    pub fn match_supported(&self, candidate: &str) -> Option<String> {
        let supported: Vec<&str> = if self.supported.is_empty() {
            vec![self.locale.as_str()]
        } else {
            self.supported.iter().map(String::as_str).collect()
        };
        let wanted = normalize(candidate);

        if wanted.is_empty() {
            return None;
        }

        let primary = wanted.split('-').next().unwrap_or_default();
        let found =
            |predicate: &dyn Fn(&str) -> bool| supported.iter().find(|locale| predicate(&normalize(locale))).copied();

        found(&|locale| locale == wanted)
            .or_else(|| found(&|locale| locale == primary))
            .or_else(|| found(&|locale| locale.split('-').next() == Some(primary)))
            .map(str::to_owned)
    }
}

fn normalize(locale: &str) -> String {
    locale.trim().replace('_', "-").to_lowercase()
}
