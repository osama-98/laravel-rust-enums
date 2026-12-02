//! The [`EnumsConfig`] section.

use laravel::config::Section;

/// The package's configuration, read from the environment.
///
/// Change it in `src/app.rs` with
/// `config.section_mut::<EnumsConfig>()` inside `with_config`.
#[derive(Debug, Clone, Section)]
pub struct EnumsConfig {
    /// The locale used when the request hasn't [set](crate::locale::set) one.
    #[env("ENUMS_LOCALE", default = "en")]
    pub locale: String,

    /// The locale used when a label is missing in the requested locale.
    #[env("ENUMS_FALLBACK_LOCALE", default = "en")]
    pub fallback_locale: String,

    /// The locales the application supports. Translation files are loaded for these locales,
    /// and [`all_trans`](crate::Translatable::all_trans) returns a label for each of them.
    #[env("ENUMS_LOCALES", separator = ",", default = vec!["en".to_owned()])]
    pub locales: Vec<String>,
}
