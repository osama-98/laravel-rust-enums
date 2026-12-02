<div align="center">

![Laravel Rust Enums](.github/logo.svg)

[![Latest Version on crates.io](https://img.shields.io/crates/v/laravel-rust-enums.svg?style=flat-square)](https://crates.io/crates/laravel-rust-enums)
[![Documentation](https://img.shields.io/docsrs/laravel-rust-enums?style=flat-square)](https://docs.rs/laravel-rust-enums)
[![Total Downloads](https://img.shields.io/crates/d/laravel-rust-enums.svg?style=flat-square)](https://crates.io/crates/laravel-rust-enums)
[![License](https://img.shields.io/crates/l/laravel-rust-enums.svg?style=flat-square)](LICENSE.md)

</div>

# Translate Rust Enums in Laravel Rust

A [Laravel Rust](https://laravel.com/rust/docs) package that gives your enums first-class translation support, select-option helpers, and safe lookup and filtering — all through two derive macros.

It's the Rust version of [`osama-98/laravel-enum-translatable`](https://github.com/osama-98/laravel-enum-translatable) for PHP Laravel.

---

## Table of Contents

- [Requirements](#requirements)
- [Installation](#installation)
- [Quick Start](#quick-start)
- [Configuration](#configuration)
- [Available Derives](#available-derives)
- [Generating Enums](#generating-enums)
- [Usage](#usage)
  - [Translation Key Convention](#translation-key-convention)
  - [The Current Locale](#the-current-locale)
  - [Translatable](#translatable)
  - [Cases](#cases)
- [Real-World Examples](#real-world-examples)
- [Coming from the PHP Package](#coming-from-the-php-package)
- [Testing](#testing)
- [Changelog](#changelog)
- [Credits](#credits)
- [License](#license)

---

## Requirements

- Rust 1.99 or higher
- Laravel Rust (`laravel-rust`) 0.1

---

## Installation

Install the package with Cargo:

```bash
cargo add laravel-rust-enums
```

Register the service provider in `src/app.rs`, passing it your application's `lang` directory:

```rust
use laravel_enums::EnumsServiceProvider;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(EnumsServiceProvider::new(laravel::embed!("lang")));
        })
        // ...
}
```

`laravel::embed!` compiles your translation files into the binary, so nothing is read from disk at runtime. A malformed translation file stops the application from booting, so you find out at deploy time rather than on a user's request.

So that Cargo rebuilds when a translation file changes, add this line to your application's `build.rs`:

```rust
println!("cargo::rerun-if-changed=lang");
```

---

## Quick Start

**Step 1.** Generate an enum with the `make:enum` command:

```bash
laravel make:enum OrderStatus
```

**Step 2.** Define your cases:

```rust
use laravel::prelude::*;
use laravel_enums::{Cases, Translatable};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, Cases, Translatable)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Pending,
    Shipped,
    Delivered,
}
```

**Step 3.** Add the labels in `lang/en/enums.json`:

```json
{
    "order_statuses": {
        "pending": "Pending",
        "shipped": "Shipped",
        "delivered": "Delivered"
    }
}
```

**Step 4.** Use the enum in your application:

```rust
OrderStatus::Pending.trans();        // "Pending"
OrderStatus::Pending.trans_in("ar"); // "قيد الانتظار"
OrderStatus::options();              // [EnumOption { value: "pending", label: "Pending" }, ...]
```

---

## Configuration

Configure the package with environment variables in your `.env` file:

| Variable | Default | Description |
| --- | --- | --- |
| `ENUMS_LOCALE` | `en` | The locale used when the request hasn't set one |
| `ENUMS_FALLBACK_LOCALE` | `en` | The locale used when a label is missing |
| `ENUMS_LOCALES` | `en` | The supported locales, comma-separated |

```dotenv
ENUMS_LOCALES=en,ar,es
```

You may also change the configuration in `src/app.rs`:

```rust
use laravel_enums::EnumsConfig;

Application::configure()
    .with_config(|config, _| {
        config.section_mut::<EnumsConfig>().locales = vec!["en".into(), "ar".into()];
    })
```

### Namespaces

In a larger application, you may keep each module's labels in its own folder. Give the enum a namespace:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, Cases, Translatable)]
#[serde(rename_all = "snake_case")]
#[enums(namespace = "billing")]
pub enum Plan {
    Free,
    Pro,
}
```

Put its labels in `lang/billing/{locale}/enums.json`, and register the namespace with the provider:

```rust
EnumsServiceProvider::new(laravel::embed!("lang")).namespace("billing")
```

---

## Available Derives

| Derive | Description |
| --- | --- |
| `Cases` | List, look up, parse, compare, and filter cases. Also implements `Display`, `FromStr`, and `AsRef<str>` |
| `Translatable` | Translated labels, select options, and translation keys. Requires `Cases` |

Add Laravel's own `Enum` derive as well to store the enum in a model or accept it as validated input. All three derives agree on each case's value: its serde name.

`Cases` works on enums whose variants have no fields. Laravel Rust stores enums by their serde name, so integer-backed enums aren't supported.

---

## Generating Enums

```bash
# Translatable enum (default)
laravel make:enum OrderStatus

# Cases only, without translations
laravel make:enum OrderStatus --arrayable

# Nested in a subdirectory
laravel make:enum admin/UserStatus
# Generates: src/enums/admin/user_status.rs

# Replace an existing file
laravel make:enum OrderStatus --force
```

A trailing `Enum` is dropped from the name, so `OrderStatusEnum` generates `OrderStatus`. After generating the file, declare its module with `pub mod ...;` in the parent `mod.rs`, as the command reminds you.

---

## Usage

All examples in this section use the following enum definition:

```rust
use laravel::prelude::*;
use laravel_enums::{Cases, Translatable};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, Cases, Translatable)]
#[serde(rename_all = "snake_case")]
pub enum CourseStatus {
    Draft,
    Pending,
    Published,
}
```

### Translation Key Convention

The translation key is derived automatically from the enum's name by applying the following rules:

1. Strip the `Enum` suffix
2. Convert to `snake_case`
3. Pluralise
4. Nest under the `enums` key

```
CourseStatus  =>  enums.course_statuses
```

To use a different key, set it with `#[enums(key = "...")]`:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, Cases, Translatable)]
#[enums(key = "statuses")]
pub enum CourseStatus { /* ... */ }
```

Create one `enums.json` translation file per locale inside your `lang/` directory:

```
lang/
├── en/
│   └── enums.json
└── ar/
    └── enums.json
```

```json
// lang/en/enums.json
{
    "course_statuses": {
        "draft": "Draft",
        "draft_description": ":name is currently in draft mode.",
        "pending": "Pending",
        "pending_description": ":name is currently pending review.",
        "published": "Published",
        "published_description": "Your post has been published."
    }
}
```

```json
// lang/ar/enums.json
{
    "course_statuses": {
        "draft": "مسودة",
        "draft_description": ":name في وضع المسودة حاليًا.",
        "pending": "قيد المراجعة",
        "pending_description": ":name قيد المراجعة حاليًا.",
        "published": "منشور",
        "published_description": "تم نشر المنشور."
    }
}
```

---

### The Current Locale

Laravel Rust has no application locale yet, so this package keeps the locale of each request in the request's [context](https://laravel.com/rust/docs/0.x/context). A queued job dispatched from the request starts with the same locale.

Add the `set_locale_from_header` middleware to pick the locale from the `Accept-Language` header. It chooses the best match among your supported locales, so `ar-SA` selects `ar`:

```rust
use laravel_enums::locale;

Application::configure()
    .with_middleware(|middleware, _| {
        middleware.web(|web| {
            web.append(locale::set_locale_from_header);
        });
    })
```

Or set the locale yourself, such as from the user's profile:

```rust
laravel_enums::locale::set(&user.locale);
```

`locale::current()` returns the locale in use. Requests that don't set one use `ENUMS_LOCALE`.

---

### Translatable

#### `trans()` · `trans_in(locale)`

Returns the translated label for the case, in the current locale or in the given one. Falls back to the fallback locale's label, then to the case's value, if no translation is found.

```rust
let status = CourseStatus::Draft;

status.trans();       // "Draft"   (current locale)
status.trans_in("ar"); // "مسودة"
status.trans_in("en"); // "Draft"
```

#### `trans_with(&Trans)`

Translates with options. `context` appends a suffix to the translation key, enabling multiple label variants per case:

```rust
use laravel_enums::Trans;

CourseStatus::Published.trans_with(&Trans::new().context("description"));
// "Your post has been published."
```

`replace` fills the label's placeholders, as Laravel's `__()` helper does. `:Name` and `:NAME` give the value capitalised and uppercased:

```rust
CourseStatus::Draft.trans_with(&Trans::new().context("description").replace("name", "Course A"));
// "Course A is currently in draft mode."
```

`locale` translates in another locale:

```rust
CourseStatus::Draft.trans_with(&Trans::new().locale("ar").context("description").replace("name", "Course A"));
// "Course A في وضع المسودة حاليًا."
```

#### `all_trans()`

Returns the label in each locale listed in `ENUMS_LOCALES`.

```rust
CourseStatus::Draft.all_trans();
// {"ar": "مسودة", "en": "Draft"}
```

#### `options()` · `options_in(locale)`

Returns every case as an `EnumOption` holding its value and translated label. `EnumOption` serializes as `{"value": ..., "label": ...}`, ready for a select input.

```rust
CourseStatus::options();
// [
//     EnumOption { value: "draft", label: "Draft" },
//     EnumOption { value: "pending", label: "Pending" },
//     EnumOption { value: "published", label: "Published" },
// ]

CourseStatus::options_in("ar");
// [
//     EnumOption { value: "draft", label: "مسودة" },
//     EnumOption { value: "pending", label: "قيد المراجعة" },
//     EnumOption { value: "published", label: "منشور" },
// ]
```

#### `option()`

Returns the case as an `EnumOption`.

```rust
CourseStatus::Draft.option();
// EnumOption { value: "draft", label: "Draft" }
```

#### `trans_key()` · `TRANS_KEY`

Returns the case's full translation key, and the enum's key.

```rust
CourseStatus::Draft.trans_key(); // "enums.course_statuses.draft"
CourseStatus::TRANS_KEY;         // "course_statuses"
Plan::Pro.trans_key();           // "billing::enums.plans.pro"
```

#### `trans_using(&Translator, &Trans)`

`trans()` reads your translations through the application, so outside it, such as in a unit test without an application, it returns the case's value. Build a `Translator` to translate there:

```rust
use laravel_enums::{Trans, Translator};

let translator = Translator::new("en")
    .with_json("en", None, r#"{"course_statuses": {"draft": "Draft"}}"#)?;

CourseStatus::Draft.trans_using(&translator, &Trans::new()); // "Draft"
```

---

### Cases

#### `names()` · `values()` · `pairs()`

```rust
CourseStatus::names();  // ["Draft", "Pending", "Published"]
CourseStatus::values(); // ["draft", "pending", "published"]
CourseStatus::pairs();  // [("draft", "Draft"), ("pending", "Pending"), ("published", "Published")]
```

`cases()` returns every case, and `name()` and `value()` return one case's identifier and value.

#### `from_value(value)` · `parse()`

Look a case up by its value. `from_value` returns an `Option`, and `parse` returns a `Result` whose error names the enum and the value:

```rust
CourseStatus::from_value("draft");      // Some(CourseStatus::Draft)
CourseStatus::from_value("unknown");    // None

"draft".parse::<CourseStatus>();        // Ok(CourseStatus::Draft)
"unknown".parse::<CourseStatus>();      // Err: "`unknown` is not a valid `CourseStatus` value"

CourseStatus::Draft.to_string();        // "draft"
```

#### `only(values)` · `except(values)`

Filter cases by cases or values:

```rust
CourseStatus::only(["draft", "published"]);
// [CourseStatus::Draft, CourseStatus::Published]

CourseStatus::except([CourseStatus::Draft]);
// [CourseStatus::Pending, CourseStatus::Published]
```

#### `matching(pattern)` · `not_matching(pattern)`

Filter cases by a wildcard pattern on their value, where `*` matches any characters. Matching ignores case.

```rust
CourseStatus::matching("p*");     // [CourseStatus::Pending, CourseStatus::Published]
CourseStatus::not_matching("p*"); // [CourseStatus::Draft]
```

#### `starts_with(prefix)` · `ends_with(suffix)` · `contains(needle)`

```rust
CourseStatus::starts_with("pub"); // [CourseStatus::Published]
CourseStatus::ends_with("ing");   // [CourseStatus::Pending]
CourseStatus::contains("ft");     // [CourseStatus::Draft]
```

#### `is_value(value)` · `is_any(values)` · `is_not_any(values)`

Compare a case with a value, or with several cases or values. To compare two cases, use `==`:

```rust
let status = CourseStatus::Draft;

status == CourseStatus::Draft;                                  // true
status.is_value("draft");                                       // true
status.is_any([CourseStatus::Draft, CourseStatus::Pending]);    // true
status.is_any(["pending", "published"]);                        // false
status.is_not_any([CourseStatus::Published]);                   // true
```

#### `random()` · `random_except(values)`

Enable the `rand` feature to pick a random case:

```bash
cargo add laravel-rust-enums --features rand
```

```rust
CourseStatus::random();                          // Some(CourseStatus::Pending)
CourseStatus::random_except([CourseStatus::Draft]); // Some(CourseStatus::Published)
```

Both return `None` when no case is left.

---

## Real-World Examples

### Model

Store the enum in a model column. Laravel saves the case's value, such as `"draft"`, in a text column:

```rust
#[model]
pub struct Course {
    pub id: i64,
    pub title: String,
    pub status: CourseStatus,
}

let course = create!(Course { title: "Rust 101", status: CourseStatus::Draft }).await?;
course.status.trans(); // "Draft"

let drafts = Course::query().filter(Course::status.eq(CourseStatus::Draft)).get().await?;
```

### JSON API

Use `option()` to return the value and its label in an API response:

```rust
#[derive(Serialize)]
pub struct CourseResource {
    id: i64,
    title: String,
    status: EnumOption,
}

pub async fn show(course: Course) -> Json<CourseResource> {
    Json(CourseResource {
        id: course.id,
        title: course.title,
        status: course.status.option(),
        // {"value": "draft", "label": "Draft"}
    })
}
```

### Select Dropdown

Pass every case to an Inertia page as translated options for a select component:

```rust
pub async fn create() -> Page {
    inertia::render("Courses/Create", props! { statuses => CourseStatus::options() })
}
```

### Validated Input

Laravel validates the enum field for you: it accepts only the cases' values.

```rust
#[laravel::input]
#[validate(authenticated)]
pub struct StoreCourse {
    #[validate(required, max_length(255))]
    title: String,
    status: CourseStatus,
}

pub async fn store(Valid(input): Valid<StoreCourse>) -> laravel::Result<Redirect> {
    create!(Course { title: input.title, status: input.status }).await?;

    Ok(Redirect::back())
}
```

---

## Coming from the PHP Package

| PHP | Rust |
| --- | --- |
| `use EnumTranslatable;` | `#[derive(Cases, Translatable)]` |
| `use EnumArrayable;` | `#[derive(Cases)]` |
| `use EnumWrappable;` | Built in: `from_value`, `parse`, `==` |
| `Status::wrap($value)` | `Status::from_value(value)` or `value.parse::<Status>()` |
| `$status->is(Status::ACTIVE)` · `isNot` | `status == Status::Active` · `!=` |
| `isAny` · `isNotAny` | `is_any` · `is_not_any` |
| `toArray()` · `toCollection()` | `pairs()` |
| `toArrayTrans()` · `toTransCollection()` | `options()` |
| `object()` | `option()` |
| `trans($locale, $context, $replace)` | `trans_with(&Trans::new().locale(..).context(..).replace(..))` |
| `randomCase()` · `randomValue()` | `random()` (with the `rand` feature) |
| `getTransKey()` · `transKey()` | `TRANS_KEY` · `trans_key()` |
| `lang/{locale}/enums.php` | `lang/{locale}/enums.json` |
| `config('laravel-enums.supported_locales')` | `ENUMS_LOCALES` |
| `modular_enabled` + namespace resolver | `#[enums(namespace = "...")]` |
| `make:enum --int` · `--wrappable` | Not needed: enums are stored by their serde name, and comparison is built into Rust |

---

## Testing

```bash
cargo test --workspace --all-features
```

---

## Changelog

Please refer to [CHANGELOG.md](CHANGELOG.md) for a detailed list of changes in each release.

---

## Credits

- [Osama Sadah](https://github.com/osama-98)
- [All Contributors](../../contributors)

---

## License

This package is open-sourced software licensed under the [MIT License](LICENSE.md).
