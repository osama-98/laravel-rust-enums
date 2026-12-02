#![allow(clippy::unused_async, reason = "laravel::test runs each test as an async function")]

mod common;

use common::{OrderStatus, Plan};
use laravel::testing::prelude::*;
use laravel_enums::{EnumOption, Trans, Translatable, locale};

#[laravel::test(app = common::create)]
async fn translates_in_the_default_locale(_app: Application) {
    assert_eq!(OrderStatus::Pending.trans(), "Pending");
}

#[laravel::test(app = common::create)]
async fn translates_in_the_locale_set_for_the_request(_app: Application) {
    locale::set("ar");

    assert_eq!(OrderStatus::Pending.trans(), "قيد الانتظار");
    assert_eq!(locale::current().as_deref(), Some("ar"));
}

#[laravel::test(app = common::create)]
async fn falls_back_to_the_fallback_locale_then_the_value(_app: Application) {
    assert_eq!(OrderStatus::Delivered.trans_in("ar"), "Delivered :count times");
    assert_eq!(OrderStatus::InTransit.trans_in("fr"), "In transit");
    assert_eq!(Plan::Free.trans(), "free");
}

#[laravel::test(app = common::create)]
async fn applies_contexts_and_replacements(_app: Application) {
    assert_eq!(OrderStatus::Pending.trans_with(&Trans::new().context("short")), "Pend.");
    assert_eq!(
        OrderStatus::InTransit.trans_with(&Trans::new().context("short")),
        "in_transit"
    );
    assert_eq!(
        OrderStatus::Delivered.trans_with(&Trans::new().replace("count", 3)),
        "Delivered 3 times"
    );
}

#[laravel::test(app = common::create)]
async fn reads_namespaced_translations(_app: Application) {
    assert_eq!(Plan::Pro.trans_key(), "billing::enums.plans.pro");
    assert_eq!(Plan::Pro.trans_in("ar"), "الخطة الاحترافية");
}

#[laravel::test(app = common::create)]
async fn lists_every_supported_locale(_app: Application) {
    let all = OrderStatus::Pending.all_trans();

    assert_eq!(all.len(), 2);
    assert_eq!(all["en"], "Pending");
    assert_eq!(all["ar"], "قيد الانتظار");
}

#[laravel::test(app = common::create)]
async fn builds_select_options(_app: Application) {
    assert_eq!(
        OrderStatus::options_in("ar")[..2],
        [
            EnumOption {
                value: "pending",
                label: "قيد الانتظار".to_owned()
            },
            EnumOption {
                value: "in_transit",
                label: "قيد الشحن".to_owned()
            },
        ]
    );
    assert_eq!(
        serde_json::to_value(OrderStatus::Pending.option()).unwrap(),
        serde_json::json!({"value": "pending", "label": "Pending"})
    );
}

#[laravel::test(app = common::create)]
async fn the_middleware_picks_the_locale_from_the_header(app: Application) {
    app.get("/status")
        .header("accept-language", "ar-SA,en;q=0.5")
        .await
        .assert_ok()
        .assert_see("قيد الانتظار");
    app.get("/status")
        .header("accept-language", "fr")
        .await
        .assert_ok()
        .assert_see("Pending");
}

#[laravel::test]
async fn a_malformed_translation_file_stops_the_application_from_booting() {
    let error = laravel::Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(laravel_enums::EnumsServiceProvider::new(laravel::embed!(
                "tests/broken_lang"
            )));
        })
        .create()
        .boot()
        .await
        .expect_err("booting should fail")
        .to_string();

    assert!(error.contains("`order_statuses.pending` must be a string"), "{error}");
}

#[test]
fn returns_the_value_outside_the_application() {
    assert_eq!(OrderStatus::Pending.trans(), "pending");
    assert!(OrderStatus::Pending.all_trans().is_empty());
    assert_eq!(locale::current(), None);
}
