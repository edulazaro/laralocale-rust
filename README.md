![Laralocale for Laravel Rust](art/banner.png)

# Laralocale for Laravel Rust

<p align="center">
    <a href="https://github.com/edulazaro/laralocale-rust/actions/workflows/tests.yml"><img src="https://github.com/edulazaro/laralocale-rust/actions/workflows/tests.yml/badge.svg" alt="Tests"></a>
    <a href="https://crates.io/crates/laralocale"><img src="https://img.shields.io/crates/v/laralocale" alt="Crates.io"></a>
    <a href="https://crates.io/crates/laralocale"><img src="https://img.shields.io/crates/d/laralocale" alt="Downloads"></a>
    <a href="https://docs.rs/laralocale"><img src="https://img.shields.io/docsrs/laralocale" alt="Docs.rs"></a>
    <a href="https://github.com/edulazaro/laralocale-rust/blob/main/LICENSE.md"><img src="https://img.shields.io/crates/l/laralocale" alt="License"></a>
</p>

The current locale, per request.

In Laravel, `App::getLocale()` and `App::setLocale()` hold the locale the application is speaking
right now, and every package that translates, formats or builds URLs reads it. Laravel Rust 0.1 has
no localization, so this crate provides that piece, with the same names:

```rust
laralocale::get_locale();            // "en" outside a request, the request's locale inside one
laralocale::set_locale("es");        // for the rest of the request
laralocale::is_locale("es");         // true
laralocale::get_fallback_locale();   // "en"
```

A middleware detects the locale of each request from the session, a cookie, the `Accept-Language`
header or the query string, and keeps only the locales you support. A request never sees the locale
of another one.

There is no PHP package behind it: Laravel itself holds the locale in PHP. It is the shared base of
the Laravel Rust ports of Laratext, Laralang and Larablog, and it works on its own. **It targets
Laravel Rust 0.1, which is in beta, and its API follows the framework's changes until 1.0.**

## Installation

```bash
cargo add laralocale
```

Register the service provider in `src/app.rs`, and list the locales you support:

```rust
use laralocale::{LaralocaleServiceProvider, LocaleConfig};
use laravel::Application;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(LaralocaleServiceProvider::new());
        })
        .with_config(|config, _| {
            config.section_mut::<LocaleConfig>().supported = ["en", "es", "ca"].map(str::to_owned).to_vec();
        })
}
```

The provider adds the configuration, the `DetectLocale` middleware at the end of the `web` group
(after the session starts) and the `locale()` function in the views.

## Reading and changing the locale

```rust
use laralocale::{get_fallback_locale, get_locale, is_locale, set_locale};

async fn home() -> String {
    if is_locale("es") {
        return "Hola".to_owned();
    }

    format!("Hello, in {}", get_locale())
}
```

`set_locale` changes the locale for the rest of the request, whoever calls it: a handler, or a
middleware that runs after `DetectLocale`, such as one that reads the locale from the URL prefix.
Nothing is validated, so it accepts a locale that is not in `supported`.

`get_fallback_locale` returns the configured `fallback_locale`, the one translations fall back to.
It does not follow the current locale.

Outside a request, `get_locale` returns the configured `locale`, and `set_locale` has nowhere to
keep the value, so it logs a warning and does nothing. Use `with_locale` there.

## Jobs, commands and tests

```rust
laralocale::with_locale("es", async {
    send_the_newsletter().await?;

    Ok::<_, laravel::Error>(())
})
.await?;
```

`with_locale` runs a future in a locale and restores the previous one when it ends. Scopes nest, and
a `set_locale` inside one does not leak into the one around it.

The locale is a `tokio` task-local. A task started with `tokio::spawn` does not inherit it, and
neither does `laravel::task::spawn`: wrap the spawned future in `with_locale` too.

## Detecting the locale

`DetectLocale` tries the `detect.sources` in order and takes the first value that is a supported
locale. A value that is not supported is skipped, and when no source yields one the request gets
`locale`.

| Source | Reads |
| --- | --- |
| `Query` | The `detect.query` parameter, `?locale=es` by default. The last one wins |
| `Session` | The `detect.session` key of the session |
| `Cookie` | The `detect.cookie` cookie |
| `Header` | `Accept-Language`, best q-value first. `q=0` and `*` are ignored |

Values are compared without regard to case, and `_` counts as `-`. `es-MX` matches a supported `es`,
`pt` matches a supported `pt-BR`, and the locale you get back is spelled as in `supported`.

The default order is query, session, cookie, header: what the visitor asked for in this request,
then what they chose before, then what their browser prefers. Change it:

```rust
use laralocale::{DetectSource, LocaleConfig};

config.section_mut::<LocaleConfig>().detect.sources = vec![DetectSource::Header];
```

The middleware only reads. It does not remember the locale: to keep a choice, put it in the session
or in a cookie yourself, under the names in `detect`.

**Cookies on the `web` group are encrypted.** The cookie must be one your application set (for
example `response.with_cookie(Cookie::new("locale", "es"))`), because a plain cookie that fails to
decrypt reads as absent. To let a plain cookie, such as one a script writes, through, exclude it:

```rust
middleware.replace(EncryptCookies::except(["locale"]));
```

### Where it runs

The provider puts `DetectLocale` in the `web` group, because the session only exists there. For the
`api` group, or a single route, attach it yourself:

```rust
Application::configure().with_middleware(|middleware, _| {
    middleware.api(|api| {
        api.append(laralocale::DetectLocale);
    });
})
```

Use `LaralocaleServiceProvider::new().without_middleware()` to add it nowhere.

A request that does not go through `DetectLocale` has no locale of its own: `get_locale` returns the
default, and `set_locale` is ignored. Wrap the request in `DetectLocale` or `with_locale`.

## Templates

```html
<html lang="{{ locale() }}">
```

`locale()` is `get_locale()`. It needs the `minijinja` feature, which is on by default, and
the `minijinja` feature of Laravel Rust, which is also on by default.

## Configuration

`LocaleConfig` is the configuration section. Set it with `with_config`:

| Key | Default | |
| --- | --- | --- |
| `locale` | `en` | The default locale. Read from `APP_LOCALE` |
| `fallback_locale` | `en` | The locale translations fall back to. Read from `APP_FALLBACK_LOCALE` |
| `supported` | `[]` | The locales `DetectLocale` accepts. Empty means only `locale` |
| `detect.sources` | query, session, cookie, header | The sources, in order |
| `detect.session` | `locale` | The session key |
| `detect.cookie` | `locale` | The cookie name |
| `detect.query` | `locale` | The query parameter |

## For other packages

A package that translates reads the locale and nothing else:

```rust
let locale = laralocale::get_locale();
```

A middleware that sets the locale from the URL prefix, as Laralang does, calls `set_locale` before
passing the request on, and every `get_locale` after it, in the handler and in the views, returns
the new value for that request only.

## Testing

```rust
#[laravel::test(app = app)]
async fn the_header_sets_the_locale(app: Application) {
    app.get("/")
        .header("accept-language", "es-ES,es;q=0.9,en;q=0.8")
        .await
        .assert_see("es");
}
```

Test requests send cookies as plain text, whatever the encryption of the group, so a test with
`.cookie("locale", "es")` works even where a browser's plain cookie would not. Use
`app.scope(async || { with_locale("es", async { .. }).await })` for code that runs outside a
request.

## Differences from Laravel

There is no PHP package to differ from, so these are the differences from Laravel's own locale API.

- **Free functions, not `App::` methods.** `App::getLocale()` is `laralocale::get_locale()`, and
  likewise `set_locale`, `is_locale` and `get_fallback_locale`. `App::currentLocale()` has no
  equivalent. `with_locale` replaces `App::withLocale()`, and takes a future instead of a closure.
- **The configuration is a typed section**, `LocaleConfig`, not `config('app.locale')`. Laravel
  Rust 0.1 has no `locale` in its `app` configuration. `locale` and `fallback_locale` read
  `APP_LOCALE` and `APP_FALLBACK_LOCALE`, as Laravel's `config/app.php` does.
- **The locale is per task, not per process.** In PHP each request is a process, so the application
  holds the locale. Here the server handles requests concurrently, so each request carries its own
  in a task-local, and a spawned task does not inherit it.
- **`set_locale` needs a scope.** Outside a request or `with_locale` there is nowhere to keep the
  locale, so the call is ignored with a warning, where Laravel would change the application.
- **Detection is built in.** Laravel has no such middleware: Laralang's `SetBrowserLocale` and
  `SetSessionLocale` do this in PHP. This crate has the detection, and leaves the URL prefix to
  Laralang.
- **No Blade directive.** The `locale()` function is the template side.
- **Laravel Rust has no localization or translations** in 0.1, so this crate only holds the locale.
  Translating is Laratext's job.

## Sponsors

Laralocale for Laravel Rust is supported by the following sponsors. Thank you for keeping it growing:

<p>
  <a href="https://kenodo.com"><img src="art/logo-kenodo.png" width="24" alt="Kenodo"></a>&nbsp;<a href="https://kenodo.com">Kenodo</a>&nbsp;&nbsp;&nbsp;&nbsp;
  <a href="https://andorradev.com"><img src="art/logo-andorradev.png" width="24" alt="AndorraDev"></a>&nbsp;<a href="https://andorradev.com">AndorraDev</a>
</p>

## Author

Created by [Edu Lazaro](https://edulazaro.com)

## License

Laralocale for Laravel Rust is open-sourced software licensed under the [MIT license](LICENSE.md).
