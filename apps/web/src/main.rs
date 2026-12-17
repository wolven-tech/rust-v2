//! The public marketing site.
//!
//! **D8: Dioxus fullstack in SSG mode**, built with `dx build --web --ssg` and
//! deployed as static files. It is different from `apps/app` because it is
//! public and needs crawlable HTML — a CSR SPA hands a search engine an empty
//! `<div>`.
//!
//! OQ-10 is resolved: exact workspace invocation, static route discovery, and
//! release staging are exercised by `cargo xtask stage-web`.

#![allow(non_snake_case)]

mod collection;
mod head;
mod kit_catalogue;
mod kit_records;
mod kit_templates;
mod library;
mod pages;
mod router;
mod shell;

use dioxus::prelude::*;

const PUBLIC_SITE_URL: &str = match option_env!("PUBLIC_SITE_URL") {
    Some(url) => url,
    None => "http://localhost:4401",
};
const PUBLIC_APP_URL: &str = match option_env!("PUBLIC_APP_URL") {
    Some(url) => url,
    None => "http://localhost:4402",
};
const PUBLIC_PRODUCT_NAME: &str = match option_env!("PUBLIC_PRODUCT_NAME") {
    Some(name) => name,
    None => "rust-v2",
};
const PUBLIC_PRODUCT_SUMMARY: &str = match option_env!("PUBLIC_PRODUCT_SUMMARY") {
    Some(summary) => summary,
    None => "All-Rust product foundation with Dioxus, Axum, and AllSource.",
};
const PUBLIC_SOCIAL_IMAGE_URL: &str = match option_env!("PUBLIC_SOCIAL_IMAGE_URL") {
    Some(url) => url,
    None => "http://localhost:4401/og.png",
};

fn main() {
    dioxus::LaunchBuilder::new()
        .with_cfg(server_only! {
            dioxus::server::ServeConfig::builder()
                .incremental(
                    dioxus::server::IncrementalRendererConfig::new()
                        .static_dir(
                            std::env::current_exe()
                                .expect("SSG build has a current executable")
                                .parent()
                                .expect("SSG executable has a parent directory")
                                .join("public"),
                        )
                        .clear_cache(false),
                )
                .enable_out_of_order_streaming()
        })
        .launch(router::App);
}
