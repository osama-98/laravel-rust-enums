//! The [`Translator`]: enum labels for every locale, read from JSON translation files.

use std::collections::HashMap;
use std::sync::Arc;

use laravel::embed::Embedded;
use serde_json::Value;

use crate::config::EnumsConfig;

/// Enum labels for every locale, read once from JSON translation files.
///
/// A translation file holds the labels of one locale, nested by translation key and case
/// value:
///
/// ```json
/// { "order_statuses": { "pending": "Pending", "pending_short": "Pend." } }
/// ```
///
/// The [service provider](crate::EnumsServiceProvider) reads `lang/{locale}/enums.json` and
/// `lang/{namespace}/{locale}/enums.json`, and [`Translatable`](crate::Translatable) uses the
/// result. Build one yourself to translate outside an application:
///
/// ```
/// use laravel_enums::Translator;
///
/// let translator = Translator::new("en")
///     .with_json("en", None, r#"{"order_statuses": {"pending": "Pending"}}"#)?
///     .with_json("ar", None, r#"{"order_statuses": {"pending": "قيد الانتظار"}}"#)?;
///
/// assert_eq!(translator.get("ar", None, "order_statuses.pending"), Some("قيد الانتظار"));
/// assert_eq!(translator.get("fr", None, "order_statuses.pending"), Some("Pending"));
/// # Ok::<(), laravel_enums::TranslationError>(())
/// ```
///
/// Cloning a translator is cheap: clones share their labels.
#[derive(Debug, Clone)]
pub struct Translator {
    inner: Arc<Inner>,
}

#[derive(Debug, Clone)]
struct Inner {
    locale: String,
    fallback_locale: String,
    locales: Vec<String>,
    /// Labels by namespace (`""` for the root catalog), then locale, then dotted key.
    catalogs: HashMap<String, HashMap<String, HashMap<String, String>>>,
}

impl Translator {
    /// An empty translator whose default and fallback locale is `locale`.
    pub fn new(locale: impl Into<String>) -> Self {
        let locale = locale.into();
        Self {
            inner: Arc::new(Inner {
                fallback_locale: locale.clone(),
                locales: vec![locale.clone()],
                locale,
                catalogs: HashMap::new(),
            }),
        }
    }

    /// Reads the translation files of every configured locale from `lang`, an embedded
    /// `lang/` directory, for the root catalog and each of `namespaces`. A missing file is
    /// skipped.
    ///
    /// # Errors
    ///
    /// Fails when a file isn't valid UTF-8 or JSON, or holds a label that isn't a string.
    pub fn from_embedded(
        lang: &Embedded,
        config: &EnumsConfig,
        namespaces: &[String],
    ) -> Result<Self, TranslationError> {
        let mut translator = Self::new(config.locale.clone())
            .with_fallback_locale(config.fallback_locale.clone())
            .with_locales(config.locales.clone());

        let roots = std::iter::once(None).chain(namespaces.iter().map(|namespace| Some(namespace.as_str())));
        for namespace in roots {
            for locale in &config.locales {
                let path = match namespace {
                    Some(namespace) => format!("{namespace}/{locale}/enums.json"),
                    None => format!("{locale}/enums.json"),
                };
                let Some(bytes) = lang.get(&path) else { continue };
                let json = std::str::from_utf8(bytes)
                    .map_err(|_| TranslationError::new(&path, "the file isn't valid UTF-8".to_owned()))?;
                translator = translator.with_file(locale, namespace, &path, json)?;
            }
        }

        Ok(translator)
    }

    /// Sets the locale to fall back to when a label is missing.
    #[must_use]
    pub fn with_fallback_locale(mut self, locale: impl Into<String>) -> Self {
        Arc::make_mut(&mut self.inner).fallback_locale = locale.into();
        self
    }

    /// Sets the locales the application supports.
    #[must_use]
    pub fn with_locales<I>(mut self, locales: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        Arc::make_mut(&mut self.inner).locales = locales.into_iter().map(Into::into).collect();
        self
    }

    /// Adds the labels of one translation file, given as JSON. Labels already present for the
    /// same locale and namespace are replaced.
    ///
    /// # Errors
    ///
    /// Fails when `json` isn't a JSON object of objects and strings.
    pub fn with_json(self, locale: &str, namespace: Option<&str>, json: &str) -> Result<Self, TranslationError> {
        let source = match namespace {
            Some(namespace) => format!("{namespace}/{locale}/enums.json"),
            None => format!("{locale}/enums.json"),
        };
        self.with_file(locale, namespace, &source, json)
    }

    fn with_file(
        mut self,
        locale: &str,
        namespace: Option<&str>,
        source: &str,
        json: &str,
    ) -> Result<Self, TranslationError> {
        let value: Value =
            serde_json::from_str(json).map_err(|error| TranslationError::new(source, error.to_string()))?;
        let Value::Object(object) = value else {
            return Err(TranslationError::new(
                source,
                "the file must hold a JSON object".to_owned(),
            ));
        };

        let lines = Arc::make_mut(&mut self.inner)
            .catalogs
            .entry(namespace.unwrap_or_default().to_owned())
            .or_default()
            .entry(locale.to_owned())
            .or_default();
        for (key, value) in object {
            flatten(source, key, value, lines)?;
        }

        Ok(self)
    }

    /// The label for `key` in `locale`, or in the fallback locale when `locale` has none.
    pub fn get(&self, locale: &str, namespace: Option<&str>, key: &str) -> Option<&str> {
        self.get_exact(locale, namespace, key)
            .or_else(|| self.get_exact(&self.inner.fallback_locale, namespace, key))
    }

    fn get_exact(&self, locale: &str, namespace: Option<&str>, key: &str) -> Option<&str> {
        self.inner
            .catalogs
            .get(namespace.unwrap_or_default())?
            .get(locale)?
            .get(key)
            .map(String::as_str)
    }

    /// The default locale.
    pub fn locale(&self) -> &str {
        &self.inner.locale
    }

    /// The locale used when a label is missing.
    pub fn fallback_locale(&self) -> &str {
        &self.inner.fallback_locale
    }

    /// The locales the application supports.
    pub fn locales(&self) -> &[String] {
        &self.inner.locales
    }
}

/// Adds the strings under `value` to `lines`, keyed by their dotted path.
fn flatten(
    source: &str,
    key: String,
    value: Value,
    lines: &mut HashMap<String, String>,
) -> Result<(), TranslationError> {
    match value {
        Value::String(line) => {
            lines.insert(key, line);
            Ok(())
        }
        Value::Object(object) => {
            for (child, value) in object {
                flatten(source, format!("{key}.{child}"), value, lines)?;
            }
            Ok(())
        }
        _ => Err(TranslationError::new(
            source,
            format!("`{key}` must be a string or an object"),
        )),
    }
}

/// A translation file that couldn't be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid translation file `{source_file}`: {reason}")]
pub struct TranslationError {
    source_file: String,
    reason: String,
}

impl TranslationError {
    fn new(source_file: &str, reason: String) -> Self {
        Self {
            source_file: source_file.to_owned(),
            reason,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn translator() -> Translator {
        Translator::new("en")
            .with_locales(["en", "ar"])
            .with_json("en", None, r#"{"statuses": {"active": "Active", "draft": "Draft"}}"#)
            .unwrap()
            .with_json("ar", None, r#"{"statuses": {"active": "نشط"}}"#)
            .unwrap()
            .with_json("en", Some("billing"), r#"{"plans": {"pro": "Pro"}}"#)
            .unwrap()
    }

    #[test]
    fn reads_nested_keys() {
        assert_eq!(translator().get("ar", None, "statuses.active"), Some("نشط"));
    }

    #[test]
    fn falls_back_to_the_fallback_locale() {
        assert_eq!(translator().get("ar", None, "statuses.draft"), Some("Draft"));
    }

    #[test]
    fn keeps_namespaces_apart() {
        let translator = translator();
        assert_eq!(translator.get("en", Some("billing"), "plans.pro"), Some("Pro"));
        assert_eq!(translator.get("en", None, "plans.pro"), None);
    }

    #[test]
    fn reports_malformed_json_with_the_file() {
        let error = Translator::new("en").with_json("en", None, "{").unwrap_err();
        assert!(
            error
                .to_string()
                .starts_with("invalid translation file `en/enums.json`"),
            "{error}"
        );
    }

    #[test]
    fn rejects_labels_that_are_not_strings() {
        let error = Translator::new("en")
            .with_json("en", None, r#"{"statuses": {"active": 1}}"#)
            .unwrap_err();
        assert!(
            error.to_string().contains("`statuses.active` must be a string"),
            "{error}"
        );
    }

    #[test]
    fn rejects_files_that_are_not_objects() {
        let error = Translator::new("en")
            .with_json("en", Some("billing"), "[]")
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            "invalid translation file `billing/en/enums.json`: the file must hold a JSON object"
        );
    }
}
