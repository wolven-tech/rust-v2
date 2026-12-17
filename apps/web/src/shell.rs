//! The header and footer around every public page.

use dioxus::prelude::*;
use rv2_ui::{Footer, FooterColumn, NavLink, PageEntrance, ProductHeader};

use crate::{PUBLIC_APP_URL, PUBLIC_PRODUCT_NAME};

#[component]
pub(crate) fn Shell(current: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "min-h-screen bg-surface text-ink",
            ProductHeader {
                brand: PUBLIC_PRODUCT_NAME,
                brand_subtitle: "Rust product foundation",
                items: vec![
                    NavLink::route("home", "Home", "/"),
                    NavLink::route("motion", "Motion", "/motion"),
                    NavLink::route("kit", "Kit", "/kit"),
                    NavLink::route("components", "Components", "/components"),
                    NavLink::route("about", "About", "/about"),
                ],
                current: current,
                action: NavLink::new("Open app", PUBLIC_APP_URL),
            }
            main { PageEntrance { {children} } }
            Footer {
                columns: vec![
                    FooterColumn::new(
                        "Product",
                        vec![
                            NavLink::new("How it works", "/#how-it-works"),
                            NavLink::new("Pricing", "/#pricing"),
                            NavLink::new("FAQ", "/#faq"),
                        ],
                    ),
                    FooterColumn::new(
                        "Legal",
                        vec![
                            NavLink::new("Privacy", "/privacy"),
                            NavLink::new("Terms", "/terms"),
                        ],
                    ),
                    FooterColumn::new(
                        "Elsewhere",
                        vec![NavLink::new("AllSource", "https://github.com/all-source-os/all-source").external()],
                    ),
                ],
                note: rsx! {
                    p { "Built on AllSource. One datastore, one language, no TypeScript in the data path." }
                },
            }
        }
    }
}
