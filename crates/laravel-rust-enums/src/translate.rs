//! The [`Translatable`] trait: an enum case's label in any locale.

use std::collections::BTreeMap;

use laravel::context::Context;
use serde::Serialize;

use crate::cases::Cases;
use crate::config::EnumsConfig;
use crate::locale;
use crate::provider::Translations;
use crate::translator::Translator;

/// An enum whose cases have translated labels.
///
/// Derive it with `#[derive(Translatable)]` next to [`Cases`]. The labels of `OrderStatus` live
/// under the `order_statuses` key of each locale's `lang/{locale}/enums.json`: the type's
/// name without a trailing `Enum`, in `snake_case`, made plural. Change the key with
/// `#[enums(key = "...")]`, and read the labels from `lang/{namespace}/{locale}/enums.json`
/// with `#[enums(namespace = "...")]`.
///
/// When a label is missing in the requested locale, the fallback locale's label is used, and
/// when that is missing too, the case's [value](Cases::value).
///
/// ```
/// use laravel_enums::{Cases, Trans, Translatable, Translator};
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Cases, Translatable)]
/// #[serde(rename_all = "snake_case")]
/// enum OrderStatus {
///     Pending,
///     Shipped,
/// }
///
/// let translator = Translator::new("en").with_json(
///     "en",
///     None,
///     r#"{"order_statuses": {"pending": "Pending", "shipped": ":count shipped"}}"#,
/// )?;
///
/// assert_eq!(OrderStatus::Pending.trans_key(), "enums.order_statuses.pending");
/// assert_eq!(OrderStatus::Pending.trans_using(&translator, &Trans::new()), "Pending");
/// assert_eq!(OrderStatus::Shipped.trans_using(&translator, &Trans::new().replace("count", 3)), "3 shipped");
/// # Ok::<(), laravel_enums::TranslationError>(())
/// ```
pub trait Translatable: Cases {
    /// The key the enum's labels live under, such as `"order_statuses"`.
    const TRANS_KEY: &'static str;

    /// The namespace the enum's labels are read from, if any.
    const NAMESPACE: Option<&'static str> = None;

    /// The case's full translation key, such as `"enums.order_statuses.pending"`, or
    /// `"billing::enums.plans.pro"` for an enum in the `billing` namespace.
    fn trans_key(&self) -> String {
        match Self::NAMESPACE {
            Some(namespace) => format!("{namespace}::enums.{}.{}", Self::TRANS_KEY, self.value()),
            None => format!("enums.{}.{}", Self::TRANS_KEY, self.value()),
        }
    }

    /// The case's label in the current locale.
    ///
    /// Outside the application, or before the [service provider](crate::EnumsServiceProvider)
    /// is installed, it returns the case's value. Use [`trans_using`](Self::trans_using) there.
    fn trans(&self) -> String {
        self.trans_with(&Trans::new())
    }

    /// The case's label in `locale`.
    fn trans_in(&self, locale: &str) -> String {
        self.trans_with(&Trans::new().locale(locale))
    }

    /// The case's label with the given options.
    fn trans_with(&self, options: &Trans) -> String {
        match current_translator() {
            Some(translator) => self.trans_using(&translator, options),
            None => self.value().to_owned(),
        }
    }

    /// The case's label from `translator`, with the given options.
    fn trans_using(&self, translator: &Translator, options: &Trans) -> String {
        let locale = options.locale.clone().or_else(locale::current);
        let locale = locale.as_deref().unwrap_or_else(|| translator.locale());
        let key = match &options.context {
            Some(context) => format!("{}.{}_{context}", Self::TRANS_KEY, self.value()),
            None => format!("{}.{}", Self::TRANS_KEY, self.value()),
        };

        match translator.get(locale, Self::NAMESPACE, &key) {
            Some(line) => replace_placeholders(line, &options.replace),
            None => self.value().to_owned(),
        }
    }

    /// The case's label in each supported locale, keyed by locale.
    fn all_trans(&self) -> BTreeMap<String, String> {
        let Some(translator) = current_translator() else {
            return BTreeMap::new();
        };
        translator
            .locales()
            .iter()
            .map(|locale| {
                (
                    locale.clone(),
                    self.trans_using(&translator, &Trans::new().locale(locale)),
                )
            })
            .collect()
    }

    /// The case as a select option: its value and its label in the current locale.
    fn option(&self) -> EnumOption {
        EnumOption {
            value: self.value(),
            label: self.trans(),
        }
    }

    /// Every case as a select option, labelled in the current locale.
    fn options() -> Vec<EnumOption> {
        Self::CASES.iter().map(Self::option).collect()
    }

    /// Every case as a select option, labelled in `locale`.
    fn options_in(locale: &str) -> Vec<EnumOption> {
        Self::CASES
            .iter()
            .map(|case| EnumOption {
                value: case.value(),
                label: case.trans_in(locale),
            })
            .collect()
    }
}

/// An enum case as a select option, ready to pass to a view or an Inertia page.
///
/// It serializes as `{"value": "pending", "label": "Pending"}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EnumOption {
    /// The case's value.
    pub value: &'static str,
    /// The case's translated label.
    pub label: String,
}

/// Options for [`Translatable::trans_with`]: the locale, a context, and placeholder
/// replacements.
///
/// ```
/// use laravel_enums::Trans;
///
/// let options = Trans::new().locale("ar").context("short").replace("count", 3);
/// # let _ = options;
/// ```
#[derive(Debug, Clone, Default)]
pub struct Trans {
    locale: Option<String>,
    context: Option<String>,
    replace: Vec<(String, String)>,
}

impl Trans {
    /// Options that translate in the current locale, without a context or replacements.
    pub fn new() -> Self {
        Self::default()
    }

    /// Translates in `locale` instead of the current locale.
    #[must_use]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Reads the label stored under `{value}_{context}`, such as `pending_short` for the
    /// context `short`.
    #[must_use]
    pub fn context(mut self, context: impl Into<String>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// Replaces the `:key` placeholder with `value`. As in Laravel, `:Key` and `:KEY` are
    /// replaced with the value capitalised and uppercased.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "taking the value lets callers pass numbers and strings alike"
    )]
    pub fn replace(mut self, key: impl Into<String>, value: impl ToString) -> Self {
        self.replace.push((key.into(), value.to_string()));
        self
    }
}

/// The application's translator, when inside an application that installed the
/// [service provider](crate::EnumsServiceProvider).
fn current_translator() -> Option<Translator> {
    Context::current()?;
    let config = laravel::config();
    let translations = config.get::<Translations>()?;
    translations.load(config.get::<EnumsConfig>()?).ok().cloned()
}

/// Replaces `:key`, `:Key` and `:KEY` placeholders, longest keys first so `:count` doesn't
/// clip `:counter`.
fn replace_placeholders(line: &str, replace: &[(String, String)]) -> String {
    if replace.is_empty() {
        return line.to_owned();
    }

    let mut pairs: Vec<&(String, String)> = replace.iter().collect();
    pairs.sort_by_key(|(key, _)| std::cmp::Reverse(key.len()));

    let mut line = line.to_owned();
    for (key, value) in pairs {
        line = line
            .replace(&format!(":{}", capitalize(key)), &capitalize(value))
            .replace(&format!(":{}", key.to_uppercase()), &value.to_uppercase())
            .replace(&format!(":{key}"), value);
    }
    line
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
        items
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn replaces_placeholders_in_every_case() {
        let line = replace_placeholders(":name, :Name, :NAME", &pairs(&[("name", "omar")]));
        assert_eq!(line, "omar, Omar, OMAR");
    }

    #[test]
    fn replaces_longer_keys_first() {
        let line = replace_placeholders(":counter / :count", &pairs(&[("count", "1"), ("counter", "2")]));
        assert_eq!(line, "2 / 1");
    }

    #[test]
    fn leaves_lines_without_replacements_alone() {
        assert_eq!(replace_placeholders("Pending :x", &[]), "Pending :x");
    }
}
