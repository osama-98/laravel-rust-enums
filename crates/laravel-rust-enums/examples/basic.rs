//! Translates an enum outside an application, with a translator built from JSON.
//!
//! Run it with `cargo run --example basic`.

use laravel::prelude::*;
use laravel_enums::{Cases, Trans, Translatable, Translator};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, Cases, Translatable)]
#[serde(rename_all = "snake_case")]
enum OrderStatus {
    Pending,
    InTransit,
    Delivered,
}

fn main() -> Result<(), laravel_enums::TranslationError> {
    let translator = Translator::new("en")
        .with_locales(["en", "ar"])
        .with_json(
            "en",
            None,
            r#"{"order_statuses": {"pending": "Pending", "in_transit": "In transit"}}"#,
        )?
        .with_json("ar", None, r#"{"order_statuses": {"pending": "قيد الانتظار"}}"#)?;

    println!("values:  {:?}", OrderStatus::values());
    for status in OrderStatus::cases() {
        let en = status.trans_using(&translator, &Trans::new().locale("en"));
        let ar = status.trans_using(&translator, &Trans::new().locale("ar"));
        println!("{:<10} en: {en:<12} ar: {ar}", status.value());
    }
    println!("parsed:  {:?}", "in_transit".parse::<OrderStatus>());
    Ok(())
}
