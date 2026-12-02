mod common;

use laralocale::{candidates, fallback_locale, locale, locales, negotiate, set_locale, with_locale};
use laravel::testing::prelude::*;

use common::{AssertsBody as _, manual, spanish, translated};

fn tags(tags: &[&str]) -> Vec<String> {
    tags.iter().map(|tag| (*tag).to_owned()).collect()
}

#[tokio::test]
async fn outside_an_application_the_language_is_english() {
    assert_eq!(locales(), ["en"]);
    assert_eq!(negotiate(&tags(&["es"])), "en");
    assert_eq!(candidates("pt_BR"), ["pt_BR", "pt", "en"]);
}

#[laravel::test(app = translated)]
async fn locales_are_the_default_and_the_files_of_the_lang_directory(app: Application) {
    app.scope(async || {
        assert_eq!(locales(), ["en", "ca", "es", "pt_BR"]);
    })
    .await;
}

#[laravel::test(app = spanish)]
async fn the_default_locale_comes_first_and_is_not_repeated(app: Application) {
    app.scope(async || {
        assert_eq!(locales(), ["es", "ca", "pt_BR"]);
    })
    .await;
}

#[laravel::test(app = manual)]
async fn the_supported_list_replaces_the_directory(app: Application) {
    app.scope(async || {
        assert_eq!(locales(), ["en", "es"]);
    })
    .await;
}

#[laravel::test(app = translated)]
async fn negotiate_matches_regions_in_both_directions(app: Application) {
    app.scope(async || {
        assert_eq!(negotiate(&tags(&["es-mx"])), "es");
        assert_eq!(negotiate(&tags(&["pt"])), "pt_BR");
        assert_eq!(negotiate(&tags(&["PT-br"])), "pt_BR");
        assert_eq!(negotiate(&tags(&["ca", "es"])), "ca");
        assert_eq!(negotiate(&tags(&["fr", "de", "es"])), "es");
    })
    .await;
}

#[laravel::test(app = translated)]
async fn negotiate_returns_the_default_when_nothing_matches(app: Application) {
    app.scope(async || {
        assert_eq!(negotiate(&tags(&["fr", "de"])), "en");
        assert_eq!(negotiate(&[]), "en");
        assert_eq!(negotiate(&tags(&["*"])), "en");
        assert_eq!(negotiate(&tags(&["*", "es"])), "en");
    })
    .await;
}

#[laravel::test(app = translated)]
async fn candidates_drop_regions_and_repeats(app: Application) {
    app.scope(async || {
        assert_eq!(fallback_locale(), "es");
        assert_eq!(candidates("pt_BR"), ["pt_BR", "pt", "es"]);
        assert_eq!(candidates("es"), ["es"]);
        assert_eq!(candidates("pt-br"), ["pt-br", "pt", "es"]);
    })
    .await;
}

#[laravel::test(app = translated)]
async fn preferred_locale_negotiates_the_header_with_q_values(app: Application) {
    app.get("/preferred").await.assert_body("en");
    app.get("/preferred")
        .header("accept-language", "fr;q=0.9, es-MX;q=0.8, ca;q=0.7")
        .await
        .assert_body("es");
    app.get("/preferred")
        .header("accept-language", "pt;q=0.5, ca;q=0.9")
        .await
        .assert_body("ca");
    app.get("/preferred")
        .header("accept-language", "pt-BR,pt;q=0.9,en;q=0.8")
        .await
        .assert_body("pt_BR");
    app.get("/preferred")
        .header("accept-language", "es;q=0, fr")
        .await
        .assert_body("en");
}

#[laravel::test(app = translated)]
async fn a_middleware_sets_the_locale_from_the_preferred_one(app: Application) {
    app.get("/negotiated").await.assert_body("en");
    app.get("/negotiated")
        .header("accept-language", "es-ES,es;q=0.9")
        .await
        .assert_body("es");
}

#[laravel::test(app = translated)]
async fn set_locale_takes_a_str_or_a_string(app: Application) {
    app.scope(async || {
        with_locale("es", async {
            set_locale("ca");
            assert_eq!(locale(), "ca");

            set_locale(String::from("pt_BR"));
            assert_eq!(locale(), "pt_BR");
        })
        .await;
    })
    .await;
}
