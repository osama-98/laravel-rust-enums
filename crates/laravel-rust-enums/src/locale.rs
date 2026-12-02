//! The locale of the current request, command, or job.
//!
//! The locale lives in Laravel's [`laravel::context`], so a queued job dispatched from a
//! request translates in that request's locale. Set it in a middleware, or let
//! [`set_locale_from_header`] pick it from the `Accept-Language` header.

use laravel::context::{self, Context};
use laravel::http::{Next, Request, Response, middleware};

use crate::config::EnumsConfig;

const KEY: &str = "laravel_enums.locale";

/// Sets the locale for the rest of the current request, command, or job.
///
/// # Panics
///
/// Panics outside the application, like Laravel's own context helpers.
pub fn set(locale: &str) {
    context::add_hidden(KEY, locale);
}

/// The locale to translate in: the one [`set`] for the current request, or else the
/// configured default.
///
/// Returns `None` outside the application.
pub fn current() -> Option<String> {
    Context::current()?;
    context::get_hidden(KEY).or_else(|| {
        laravel::config()
            .get::<EnumsConfig>()
            .map(|config| config.locale.clone())
    })
}

/// A middleware that sets the locale to the best match for the request's `Accept-Language`
/// header among [`EnumsConfig::locales`]. Requests without a supported language keep the
/// default locale.
///
/// Add it to the `web` or `api` group in `src/app.rs`:
///
/// ```ignore
/// .with_middleware(|middleware, _| {
///     middleware.web(|web| {
///         web.append(laravel_enums::locale::set_locale_from_header);
///     });
/// })
/// ```
#[middleware]
pub async fn set_locale_from_header(
    config: laravel::config::Section<EnumsConfig>,
    request: Request,
    next: Next,
) -> Response {
    if let Some(locale) = request
        .header("accept-language")
        .and_then(|header| negotiate(header, &config.locales))
    {
        set(&locale);
    }

    next.run(request).await
}

/// Picks the supported locale with the highest quality in an `Accept-Language` header. A
/// regional tag such as `ar-SA` also matches the supported locale `ar`.
fn negotiate(header: &str, supported: &[String]) -> Option<String> {
    let mut best: Option<(f32, &String)> = None;

    for range in header.split(',') {
        let mut parts = range.split(';');
        let tag = parts.next().unwrap_or_default().trim();
        let quality = parts
            .find_map(|part| part.trim().strip_prefix("q="))
            .and_then(|q| q.trim().parse::<f32>().ok())
            .unwrap_or(1.0);
        if quality <= 0.0 || tag.is_empty() {
            continue;
        }

        let primary = tag.split(['-', '_']).next().unwrap_or(tag);
        let found = supported
            .iter()
            .find(|locale| locale.eq_ignore_ascii_case(tag))
            .or_else(|| supported.iter().find(|locale| locale.eq_ignore_ascii_case(primary)));

        // Only a strictly higher quality replaces the best, so earlier ranges win ties.
        if let Some(locale) = found
            && best.is_none_or(|(best_quality, _)| quality > best_quality)
        {
            best = Some((quality, locale));
        }
    }

    best.map(|(_, locale)| locale.clone())
}

#[cfg(test)]
mod tests {
    use super::negotiate;

    fn supported() -> Vec<String> {
        vec!["en".to_owned(), "ar".to_owned(), "pt-BR".to_owned()]
    }

    #[test]
    fn picks_the_highest_quality_supported_locale() {
        assert_eq!(
            negotiate("fr;q=0.9, ar;q=0.8, en;q=0.5", &supported()).as_deref(),
            Some("ar")
        );
    }

    #[test]
    fn matches_a_regional_tag_to_its_language() {
        assert_eq!(negotiate("ar-SA", &supported()).as_deref(), Some("ar"));
    }

    #[test]
    fn prefers_an_exact_regional_match() {
        assert_eq!(negotiate("pt-BR", &supported()).as_deref(), Some("pt-BR"));
    }

    #[test]
    fn keeps_header_order_on_ties() {
        assert_eq!(negotiate("en, ar", &supported()).as_deref(), Some("en"));
    }

    #[test]
    fn ignores_rejected_and_unsupported_locales() {
        assert_eq!(negotiate("ar;q=0, fr", &supported()), None);
        assert_eq!(negotiate("", &supported()), None);
    }
}
