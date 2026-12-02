mod common;

use laravel::testing::TestRequest;
use laravel::testing::prelude::*;

use common::{AssertsBody as _, app, header_first, no_sources, session_first};

#[laravel::test(app = app)]
async fn a_request_without_signals_gets_the_default(app: Application) {
    app.get("/locale").await.assert_ok().assert_body("en");
}

#[laravel::test(app = app)]
async fn the_query_string_sets_the_locale(app: Application) {
    app.get("/locale?locale=es").await.assert_body("es");
}

#[laravel::test(app = app)]
async fn the_query_is_percent_decoded_and_the_last_value_wins(app: Application) {
    app.get("/locale?locale=ca&locale=pt%2DBR").await.assert_body("pt-BR");
}

#[laravel::test(app = app)]
async fn the_session_sets_the_locale(app: Application) {
    app.get("/locale")
        .with_session(json!({ "locale": "ca" }))
        .await
        .assert_body("ca");
}

#[laravel::test(app = app)]
async fn the_cookie_sets_the_locale(app: Application) {
    app.get("/locale").cookie("locale", "es").await.assert_body("es");
}

#[laravel::test(app = app)]
async fn accept_language_sets_the_locale(app: Application) {
    app.get("/locale")
        .header("accept-language", "es-ES,es;q=0.9,en;q=0.8")
        .await
        .assert_body("es");
}

#[laravel::test(app = app)]
async fn accept_language_honours_q_values(app: Application) {
    app.get("/locale")
        .header("accept-language", "fr;q=0.9, ca;q=0.8, es;q=0.7, en;q=0.1")
        .await
        .assert_body("ca");

    app.get("/locale")
        .header("accept-language", "en;q=0.1, es;q=0.7")
        .await
        .assert_body("es");
}

#[laravel::test(app = app)]
async fn accept_language_ignores_a_zero_weight_and_the_wildcard(app: Application) {
    app.get("/locale")
        .header("accept-language", "es;q=0, *;q=0.5, ca;q=0.2")
        .await
        .assert_body("ca");
}

#[laravel::test(app = app)]
async fn a_region_matches_the_supported_language_and_the_reverse(app: Application) {
    app.get("/locale?locale=es-MX").await.assert_body("es");
    app.get("/locale?locale=pt").await.assert_body("pt-BR");
    app.get("/locale?locale=PT_br").await.assert_body("pt-BR");
    app.get("/locale?locale=ES").await.assert_body("es");
}

#[laravel::test(app = app)]
async fn the_default_order_is_query_session_cookie_header(app: Application) {
    fn everything(request: TestRequest) -> TestRequest {
        request
            .with_session(json!({ "locale": "ca" }))
            .cookie("locale", "es")
            .header("accept-language", "pt-BR")
    }

    everything(app.get("/locale?locale=en")).await.assert_body("en");
    everything(app.get("/locale")).await.assert_body("ca");
    app.get("/locale")
        .cookie("locale", "es")
        .header("accept-language", "pt-BR")
        .await
        .assert_body("es");
    app.get("/locale")
        .header("accept-language", "pt-BR")
        .await
        .assert_body("pt-BR");
}

#[laravel::test(app = header_first)]
async fn the_order_is_configurable(app: Application) {
    app.get("/locale?locale=ca")
        .cookie("locale", "es")
        .header("accept-language", "pt-BR")
        .await
        .assert_body("pt-BR");

    app.get("/locale?locale=ca")
        .cookie("locale", "es")
        .await
        .assert_body("es");
}

#[laravel::test(app = session_first)]
async fn sources_left_out_of_the_order_are_not_read(app: Application) {
    app.get("/locale?locale=ca")
        .with_session(json!({ "locale": "es" }))
        .await
        .assert_body("es");

    app.get("/locale?locale=ca")
        .cookie("locale", "es")
        .header("accept-language", "pt-BR")
        .await
        .assert_body("ca");
}

#[laravel::test(app = no_sources)]
async fn with_no_sources_every_request_gets_the_default(app: Application) {
    app.get("/locale?locale=es")
        .cookie("locale", "ca")
        .header("accept-language", "pt-BR")
        .await
        .assert_body("en");
}

#[laravel::test(app = app)]
async fn an_unsupported_locale_is_skipped_for_the_next_source(app: Application) {
    app.get("/locale?locale=fr")
        .with_session(json!({ "locale": "de" }))
        .cookie("locale", "it")
        .header("accept-language", "fr, es;q=0.5")
        .await
        .assert_body("es");
}

#[laravel::test(app = app)]
async fn when_nothing_is_supported_the_default_applies(app: Application) {
    app.get("/locale?locale=fr")
        .cookie("locale", "de")
        .header("accept-language", "it, ja;q=0.5")
        .await
        .assert_body("en");

    app.get("/locale?locale=")
        .header("accept-language", "garbage;;;q=")
        .await
        .assert_body("en");
}

#[laravel::test(app = common::catalan)]
async fn the_default_and_the_names_come_from_the_configuration(app: Application) {
    app.get("/locale").await.assert_body("ca");
    app.get("/locale?locale=es").await.assert_body("ca");
    app.get("/locale?lang=es").await.assert_body("es");
    app.get("/locale").cookie("lang", "pt-BR").await.assert_body("pt-BR");
    app.get("/locale")
        .with_session(json!({ "lang": "en" }))
        .await
        .assert_body("en");
}

#[laravel::test(app = common::unlisted)]
async fn without_a_supported_list_only_the_default_is_supported(app: Application) {
    app.get("/locale?locale=es").await.assert_body("en");
    app.get("/locale?locale=EN").await.assert_body("en");
}

#[laravel::test(app = common::manual)]
async fn the_middleware_is_not_added_when_the_provider_is_told_not_to(app: Application) {
    app.get("/locale?locale=es").await.assert_body("en");
    app.get("/api/detected?locale=es").await.assert_body("es");
}

#[laravel::test(app = app)]
async fn the_api_group_has_no_detection_unless_you_add_it(app: Application) {
    app.get("/api/locale?locale=es").await.assert_body("en");
    app.get("/api/detected?locale=es").await.assert_body("es");
}
