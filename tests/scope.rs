mod common;

use laralocale::{get_fallback_locale, get_locale, is_locale, set_locale, with_locale};
use laravel::testing::prelude::*;

use common::{AssertsBody as _, app, catalan};

#[tokio::test]
async fn outside_an_application_the_defaults_are_english() {
    assert_eq!(get_locale(), "en");
    assert_eq!(get_fallback_locale(), "en");
    assert!(is_locale("en"));
    assert!(!is_locale("es"));
}

#[tokio::test]
async fn set_locale_outside_a_scope_is_ignored() {
    set_locale("es");

    assert_eq!(get_locale(), "en");
}

#[laravel::test(app = app)]
async fn outside_a_request_the_application_defaults_apply(app: Application) {
    app.scope(async || {
        assert_eq!(get_locale(), "en");
        assert_eq!(get_fallback_locale(), "en");
    })
    .await;
}

#[laravel::test(app = catalan)]
async fn the_configured_defaults_apply_outside_a_request(app: Application) {
    app.scope(async || {
        assert_eq!(get_locale(), "ca");
        assert_eq!(get_fallback_locale(), "es");
        assert!(is_locale("ca"));
    })
    .await;
}

#[laravel::test(app = app)]
async fn with_locale_scopes_a_job_or_a_command(app: Application) {
    app.scope(async || {
        let result = with_locale("es", async {
            assert_eq!(get_locale(), "es");
            assert!(is_locale("es"));

            tokio::task::yield_now().await;

            get_locale()
        })
        .await;

        assert_eq!(result, "es");
        assert_eq!(get_locale(), "en");
    })
    .await;
}

#[laravel::test(app = app)]
async fn with_locale_nests_and_set_locale_stays_inside_the_scope(app: Application) {
    app.scope(async || {
        with_locale("es", async {
            with_locale("ca", async {
                set_locale("pt-BR");

                assert_eq!(get_locale(), "pt-BR");
            })
            .await;

            assert_eq!(get_locale(), "es");

            set_locale("ca");
        })
        .await;

        assert_eq!(get_locale(), "en");
    })
    .await;
}

#[laravel::test(app = app)]
async fn the_fallback_locale_does_not_follow_the_current_one(app: Application) {
    app.scope(async || {
        with_locale("es", async {
            assert_eq!(get_fallback_locale(), "en");
        })
        .await;
    })
    .await;
}

#[laravel::test(app = app)]
async fn set_locale_in_the_handler_changes_the_rest_of_the_request(app: Application) {
    app.get("/switch").await.assert_body("en>pt-BR");
    app.get("/switch?locale=es").await.assert_body("es>pt-BR");
}

#[laravel::test(app = app)]
async fn set_locale_does_not_outlive_the_request(app: Application) {
    app.get("/switch").await.assert_ok();
    app.get("/locale").await.assert_body("en");

    app.scope(async || assert_eq!(get_locale(), "en")).await;
}

#[laravel::test(app = app)]
async fn a_later_middleware_can_override_the_detected_locale(app: Application) {
    app.get("/ca/locale").await.assert_body("ca");
    app.get("/ca/locale?locale=es").await.assert_body("ca");
    app.get("/locale?locale=es").await.assert_body("es");
}

#[laravel::test(app = app)]
async fn concurrent_requests_do_not_see_each_others_locale(app: Application) {
    let (spanish, catalan, portuguese, default, switched) = tokio::join!(
        async { app.get("/slow?locale=es").await.text() },
        async { app.get("/slow").header("accept-language", "ca").await.text() },
        async { app.get("/slow").cookie("locale", "pt-BR").await.text() },
        async { app.get("/slow").await.text() },
        async { app.get("/switch?locale=ca").await.text() },
    );

    assert_eq!(spanish, "es:es");
    assert_eq!(catalan, "ca:ca");
    assert_eq!(portuguese, "pt-BR:pt-BR");
    assert_eq!(default, "en:en");
    assert_eq!(switched, "ca>pt-BR");
}

#[laravel::test(app = app)]
async fn a_scope_around_the_test_does_not_leak_into_requests(app: Application) {
    with_locale("pt-BR", async {
        app.get("/locale").await.assert_body("en");
        app.get("/locale?locale=es").await.assert_body("es");

        assert_eq!(get_locale(), "pt-BR");
    })
    .await;
}

#[laravel::test(app = app)]
async fn views_call_locale(app: Application) {
    app.get("/page").await.assert_see("<p>en</p>");
    app.get("/page?locale=ca").await.assert_see("<p>ca</p>");
    app.get("/ca/page").await.assert_see("<p>ca</p>");
}
