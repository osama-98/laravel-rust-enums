//! Translatable enums for [Laravel Rust](https://laravel.com/rust/docs).
//!
//! Derive [`Cases`] to list an enum's cases and look them up by value, and [`Translatable`] to
//! give each case a label in every locale, read from `lang/{locale}/enums.json`:
//!
//! ```
//! use laravel_enums::{Cases, Translatable};
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Cases, Translatable)]
//! #[serde(rename_all = "snake_case")]
//! pub enum OrderStatus {
//!     Pending,
//!     Shipped,
//! }
//!
//! assert_eq!(OrderStatus::values(), ["pending", "shipped"]);
//! assert_eq!(OrderStatus::Shipped.trans_key(), "enums.order_statuses.shipped");
//! ```
//!
//! Add Laravel's own `#[derive(Enum)]` too to store the enum in a model: both derives use the
//! case's serde name as its value.
//!
//! Install the [`EnumsServiceProvider`] in `src/app.rs` so `trans()` and `options()` read
//! your translations, and add the [`locale::set_locale_from_header`] middleware, or call
//! [`locale::set`], to translate each request in its user's language.

#![warn(missing_docs)]

mod cases;
mod commands;
mod config;
pub mod locale;
mod provider;
mod translate;
mod translator;
mod wildcard;

pub use cases::{Cases, UnknownCase};
pub use commands::make_enum;
pub use config::EnumsConfig;
pub use provider::EnumsServiceProvider;
pub use translate::{EnumOption, Trans, Translatable};
pub use translator::{TranslationError, Translator};

/// Derives [`Cases`] for a fieldless enum, along with `Display`, `FromStr` and `AsRef<str>`.
///
/// Each case's value is its serde name, so `#[serde(rename_all = "...")]` and
/// `#[serde(rename = "...")]` apply.
pub use laravel_rust_enums_macros::Cases;

/// Derives [`Translatable`].
///
/// - `#[enums(key = "...")]` sets the key the labels live under. It defaults to the type's
///   name without a trailing `Enum`, in `snake_case`, made plural: `OrderStatus` reads
///   `order_statuses`.
/// - `#[enums(namespace = "...")]` reads the labels from `lang/{namespace}/{locale}/enums.json`.
pub use laravel_rust_enums_macros::Translatable;

// The derives refer to this crate as `::laravel_enums`, which needs this alias inside it.
extern crate self as laravel_enums;
