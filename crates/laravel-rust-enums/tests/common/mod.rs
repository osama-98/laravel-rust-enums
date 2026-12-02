#![allow(dead_code, reason = "each test file uses a different part of the shared app")]

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_enums::{Cases, EnumsServiceProvider, Translatable, locale};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Cases, Translatable)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Pending,
    InTransit,
    Delivered,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Cases, Translatable)]
#[serde(rename_all = "lowercase")]
#[enums(namespace = "billing")]
pub enum Plan {
    Free,
    Pro,
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("ENUMS_LOCALES", "en,ar")])
        .with_providers(|providers| {
            providers.add(EnumsServiceProvider::new(laravel::embed!("tests/lang")).namespace("billing"));
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(locale::set_locale_from_header);
            });
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/status", async || OrderStatus::Pending.trans());
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
