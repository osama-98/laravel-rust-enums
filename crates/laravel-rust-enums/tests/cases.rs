use laravel_enums::{Cases, UnknownCase};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Cases)]
#[serde(rename_all = "kebab-case")]
enum Status {
    Draft,
    InReview,
    #[serde(rename = "live")]
    Published,
    Archived,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Cases)]
enum Plain {
    FirstCase,
    #[serde(rename(serialize = "second", deserialize = "second"), alias = "two")]
    SecondCase,
}

macro_rules! assert_values_match_serde {
    ($ty:ty) => {
        for case in <$ty>::cases() {
            assert_eq!(
                serde_json::to_value(case).unwrap(),
                serde_json::json!(case.value()),
                "{case:?}"
            );
        }
    };
}

#[test]
fn values_match_serde_for_every_rename_rule() {
    macro_rules! rule {
        ($name:ident, $rule:literal) => {
            #[derive(Clone, Copy, Debug, Serialize, Cases)]
            #[serde(rename_all = $rule)]
            enum $name {
                InProgress,
                Done,
            }
            assert_values_match_serde!($name);
        };
    }
    rule!(Lower, "lowercase");
    rule!(Upper, "UPPERCASE");
    rule!(Pascal, "PascalCase");
    rule!(Camel, "camelCase");
    rule!(Snake, "snake_case");
    rule!(ScreamingSnake, "SCREAMING_SNAKE_CASE");
    rule!(Kebab, "kebab-case");
    rule!(ScreamingKebab, "SCREAMING-KEBAB-CASE");
    assert_values_match_serde!(Status);
    assert_values_match_serde!(Plain);
}

#[test]
fn lists_cases_names_and_values() {
    assert_eq!(
        Status::cases(),
        [Status::Draft, Status::InReview, Status::Published, Status::Archived]
    );
    assert_eq!(Status::names(), ["Draft", "InReview", "Published", "Archived"]);
    assert_eq!(Status::values(), ["draft", "in-review", "live", "archived"]);
    assert_eq!(Status::pairs()[2], ("live", "Published"));
    assert_eq!(Plain::values(), ["FirstCase", "second"]);
}

#[test]
fn parses_and_prints_values() {
    assert_eq!(Status::from_value("live"), Some(Status::Published));
    assert_eq!(Status::from_value("Published"), None);
    assert_eq!("in-review".parse::<Status>(), Ok(Status::InReview));
    assert_eq!(Status::Published.to_string(), "live");
    assert_eq!(Status::Published.as_ref(), "live");

    let error: UnknownCase = "nope".parse::<Status>().unwrap_err();
    assert_eq!(error.to_string(), "`nope` is not a valid `Status` value");
    assert_eq!(error.value(), "nope");
}

#[test]
fn compares_with_cases_and_values() {
    assert!(Status::Draft.is_value("draft"));
    assert!(Status::Draft.is_any([Status::Draft, Status::Archived]));
    assert!(Status::Draft.is_any(["archived", "draft"]));
    assert!(Status::Draft.is_not_any([Status::Published]));
    assert!(Status::Draft.is_not_any(Vec::<&str>::new()));
}

#[test]
fn filters_cases() {
    assert_eq!(
        Status::only(["live", "draft", "missing"]),
        [Status::Draft, Status::Published]
    );
    assert_eq!(
        Status::except([Status::Draft, Status::Archived]),
        [Status::InReview, Status::Published]
    );
    assert_eq!(
        Status::matching("*R*"),
        [Status::Draft, Status::InReview, Status::Archived]
    );
    assert_eq!(Status::not_matching("*r*"), [Status::Published]);
    assert_eq!(Status::starts_with("IN"), [Status::InReview]);
    assert_eq!(Status::ends_with("ed"), [Status::Archived]);
    assert_eq!(Status::contains("-"), [Status::InReview]);
    assert_eq!(Status::matching("zzz"), []);
}

#[cfg(feature = "rand")]
#[test]
fn picks_random_cases() {
    assert!(Status::random().is_some());
    assert_eq!(
        Status::random_except(["draft", "in-review", "live"]),
        Some(Status::Archived)
    );
    assert_eq!(Status::random_except(Status::values()), None);
}

#[test]
fn derive_errors_are_reported() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/*.rs");
}
