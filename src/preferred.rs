use laravel::http::Request;

use crate::locale::negotiate;

/// `request.preferred_locale()`: the language the `Accept-Language` header prefers among the ones
/// the application speaks.
///
/// ```ignore
/// use laralocale::PreferredLocale;
///
/// laralocale::set_locale(request.preferred_locale());
/// ```
pub trait PreferredLocale {
    /// The language of `locales()` that the request prefers, honouring q-values, or `APP_LOCALE`
    /// when the header is missing or names none of them. A browser asking for `es-MX` gets `es`.
    fn preferred_locale(&self) -> String;
}

impl PreferredLocale for Request {
    fn preferred_locale(&self) -> String {
        negotiate(&weighted(self.header("accept-language").unwrap_or_default()))
    }
}

/// The values of a header such as `Accept-Language`, lowercased and sorted by quality value,
/// without those that `q=0` rules out. Values of equal quality keep the order they were sent in.
pub(crate) fn weighted(header: &str) -> Vec<String> {
    let mut values: Vec<(String, f32)> = header
        .split(',')
        .filter_map(|item| {
            let mut parts = item.split(';');
            let value = parts.next()?.trim().to_ascii_lowercase();
            let quality = parts
                .filter_map(|parameter| parameter.trim().strip_prefix("q="))
                .find_map(|quality| quality.trim().parse::<f32>().ok())
                .unwrap_or(1.0);

            (!value.is_empty() && quality > 0.0).then_some((value, quality))
        })
        .collect();

    values.sort_by(|a, b| b.1.total_cmp(&a.1));

    values.into_iter().map(|(value, _)| value).collect()
}

#[cfg(test)]
mod tests {
    use super::weighted;

    #[test]
    fn sorts_by_quality_and_keeps_ties_in_order() {
        assert_eq!(weighted("fr;q=0.5, ES-es, en;q=0.8, de"), ["es-es", "de", "en", "fr"]);
    }

    #[test]
    fn drops_zero_weights_and_empty_values() {
        assert_eq!(weighted(", en;q=0, ca;q=0.1"), ["ca"]);
    }
}
