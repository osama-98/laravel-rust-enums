//! The [`EnumsServiceProvider`].

use std::sync::OnceLock;

use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::embed::Embedded;
use laravel::foundation::ServiceProvider;

use crate::config::EnumsConfig;
use crate::translator::{TranslationError, Translator};

/// Installs the package: the [`EnumsConfig`] section, the translations, and the `make:enum`
/// command.
///
/// Pass it your application's embedded `lang` directory in `src/app.rs`:
///
/// ```ignore
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(laravel_enums::EnumsServiceProvider::new(laravel::embed!("lang")));
///     })
/// ```
///
/// The translation files are read once, when the application boots, so a malformed file stops
/// the application from starting.
#[derive(Debug, Clone)]
pub struct EnumsServiceProvider {
    lang: Embedded,
    namespaces: Vec<String>,
}

impl EnumsServiceProvider {
    /// The provider for the translation files in `lang`, an embedded `lang/` directory.
    pub fn new(lang: Embedded) -> Self {
        Self {
            lang,
            namespaces: Vec::new(),
        }
    }

    /// Also reads the translations of `namespace`, from `lang/{namespace}/{locale}/enums.json`.
    #[must_use]
    pub fn namespace(mut self, namespace: impl Into<String>) -> Self {
        self.namespaces.push(namespace.into());
        self
    }
}

impl ServiceProvider for EnumsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        config.set(Translations {
            lang: self.lang,
            namespaces: self.namespaces.clone(),
            loaded: OnceLock::new(),
        });
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
    }

    fn boot(&self, app: &Container) -> impl Future<Output = laravel::Result<()>> + Send {
        let config = app.config();
        let loaded = config.section::<Translations>().load(config.section::<EnumsConfig>());
        std::future::ready(loaded.map(|_| ()).map_err(laravel::Error::from))
    }
}

/// The application's translations, read on first use with its final [`EnumsConfig`], which
/// may differ from the provider's defaults after the application's own `with_config`.
#[derive(Debug)]
pub(crate) struct Translations {
    lang: Embedded,
    namespaces: Vec<String>,
    loaded: OnceLock<Result<Translator, TranslationError>>,
}

impl Translations {
    pub(crate) fn load(&self, config: &EnumsConfig) -> Result<&Translator, TranslationError> {
        self.loaded
            .get_or_init(|| Translator::from_embedded(&self.lang, config, &self.namespaces))
            .as_ref()
            .map_err(Clone::clone)
    }
}
