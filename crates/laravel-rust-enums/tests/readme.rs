#![allow(clippy::unused_async, reason = "laravel::test runs each test as an async function")]

//! Checks the outputs the README shows.

mod common;

use common::Plan;
use laravel::testing::prelude::*;
use laravel_enums::{Cases, EnumOption, Trans, Translatable, Translator};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Cases, Translatable)]
#[serde(rename_all = "snake_case")]
enum CourseStatus {
    Draft,
    Pending,
    Published,
}

fn option(value: &'static str, label: &str) -> EnumOption {
    EnumOption {
        value,
        label: label.to_owned(),
    }
}

#[laravel::test(app = common::create)]
async fn translatable_examples(_app: Application) {
    let status = CourseStatus::Draft;
    assert_eq!(status.trans(), "Draft");
    assert_eq!(status.trans_in("ar"), "مسودة");
    assert_eq!(status.trans_in("en"), "Draft");

    assert_eq!(
        CourseStatus::Published.trans_with(&Trans::new().context("description")),
        "Your post has been published."
    );
    assert_eq!(
        CourseStatus::Draft.trans_with(&Trans::new().context("description").replace("name", "Course A")),
        "Course A is currently in draft mode."
    );
    assert_eq!(
        CourseStatus::Draft.trans_with(
            &Trans::new()
                .locale("ar")
                .context("description")
                .replace("name", "Course A")
        ),
        "Course A في وضع المسودة حاليًا."
    );

    assert_eq!(
        format!("{:?}", CourseStatus::Draft.all_trans()),
        r#"{"ar": "مسودة", "en": "Draft"}"#
    );
    assert_eq!(
        CourseStatus::options(),
        [
            option("draft", "Draft"),
            option("pending", "Pending"),
            option("published", "Published")
        ]
    );
    assert_eq!(
        CourseStatus::options_in("ar"),
        [
            option("draft", "مسودة"),
            option("pending", "قيد المراجعة"),
            option("published", "منشور")
        ]
    );
    assert_eq!(CourseStatus::Draft.option(), option("draft", "Draft"));

    assert_eq!(CourseStatus::Draft.trans_key(), "enums.course_statuses.draft");
    assert_eq!(CourseStatus::TRANS_KEY, "course_statuses");
    assert_eq!(Plan::Pro.trans_key(), "billing::enums.plans.pro");
}

#[test]
fn trans_using_example() {
    let translator = Translator::new("en")
        .with_json("en", None, r#"{"course_statuses": {"draft": "Draft"}}"#)
        .unwrap();

    assert_eq!(CourseStatus::Draft.trans_using(&translator, &Trans::new()), "Draft");
}

#[test]
fn cases_examples() {
    assert_eq!(CourseStatus::names(), ["Draft", "Pending", "Published"]);
    assert_eq!(CourseStatus::values(), ["draft", "pending", "published"]);
    assert_eq!(
        CourseStatus::pairs(),
        [("draft", "Draft"), ("pending", "Pending"), ("published", "Published")]
    );

    assert_eq!(CourseStatus::from_value("draft"), Some(CourseStatus::Draft));
    assert_eq!(CourseStatus::from_value("unknown"), None);
    assert_eq!("draft".parse::<CourseStatus>(), Ok(CourseStatus::Draft));
    assert_eq!(
        "unknown".parse::<CourseStatus>().unwrap_err().to_string(),
        "`unknown` is not a valid `CourseStatus` value"
    );
    assert_eq!(CourseStatus::Draft.to_string(), "draft");

    assert_eq!(
        CourseStatus::only(["draft", "published"]),
        [CourseStatus::Draft, CourseStatus::Published]
    );
    assert_eq!(
        CourseStatus::except([CourseStatus::Draft]),
        [CourseStatus::Pending, CourseStatus::Published]
    );
    assert_eq!(
        CourseStatus::matching("p*"),
        [CourseStatus::Pending, CourseStatus::Published]
    );
    assert_eq!(CourseStatus::not_matching("p*"), [CourseStatus::Draft]);
    assert_eq!(CourseStatus::starts_with("pub"), [CourseStatus::Published]);
    assert_eq!(CourseStatus::ends_with("ing"), [CourseStatus::Pending]);
    assert_eq!(CourseStatus::contains("ft"), [CourseStatus::Draft]);

    let status = CourseStatus::Draft;
    assert!(status.is_value("draft"));
    assert!(status.is_any([CourseStatus::Draft, CourseStatus::Pending]));
    assert!(!status.is_any(["pending", "published"]));
    assert!(status.is_not_any([CourseStatus::Published]));
}
