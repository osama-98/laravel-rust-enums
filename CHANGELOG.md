# Changelog

All notable changes to this project are documented in this file.

## 0.1.0 - 2026-12-02

- `#[derive(Cases)]`: list, look up, parse, compare, and filter an enum's cases by their serde name.
- `#[derive(Translatable)]`: labels per locale from `lang/{locale}/enums.json`, with contexts, placeholder replacements, namespaces, and select options.
- `EnumsServiceProvider`, the `EnumsConfig` section, and the `set_locale_from_header` middleware.
- The `make:enum` command.
- The `rand` feature: `random()` and `random_except()`.
