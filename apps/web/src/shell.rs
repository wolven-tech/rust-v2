//! The header and footer around every public page, the page frame that pairs
//! them with the page's `<head>`, and the section scaffold the pages repeat.

use dioxus::prelude::*;
use rv2_ui::{
    ArrowLink, Container, Eyebrow, Footer, FooterColumn, Heading, HeadingSize, NavLink,
    PageEntrance, ProductHeader, Section, Space, Text, Tone, Width,
};

use crate::head::DiscoveryHead;
use crate::router::Route;
use crate::{PUBLIC_APP_URL, PUBLIC_PRODUCT_NAME};

#[component]
pub(crate) fn Shell(current: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "min-h-screen bg-surface text-ink",
            ProductHeader {
                brand: PUBLIC_PRODUCT_NAME,
                brand_subtitle: "Rust product foundation",
                items: vec![
                    NavLink::route("home", "Home", Route::Home {}.to_string()),
                    NavLink::route("motion", "Motion", Route::Motion {}.to_string()),
                    NavLink::route("kit", "Kit", Route::Kit {}.to_string()),
                    NavLink::route("components", "Components", Route::ComponentsIndex {}.to_string()),
                    NavLink::route("about", "About", Route::About {}.to_string()),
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

/// One public page: its `<head>`, then `Shell` with `current` marked in the nav.
#[component]
pub(crate) fn Page(
    title: String,
    description: String,
    current: &'static str,
    children: Element,
) -> Element {
    rsx! {
        DiscoveryHead { title, description }
        Shell { current, {children} }
    }
}

/// A titled page section: an optional eyebrow, the heading, an optional muted
/// lede, then the body.
#[component]
pub(crate) fn PageSection(
    #[props(default, into)] id: Option<String>,
    #[props(default)] class: String,
    #[props(default)] space: Space,
    #[props(default)] width: Width,
    #[props(default, into)] eyebrow: Option<String>,
    title: String,
    #[props(default, into)] lede: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        Section { id, class, space,
            Container { width,
                if let Some(eyebrow) = eyebrow {
                    Eyebrow { "{eyebrow}" }
                }
                Heading { "{title}" }
                if let Some(lede) = lede {
                    Text { class: "mt-2", tone: Tone::Muted, "{lede}" }
                }
                {children}
            }
        }
    }
}

/// Any address no route claims. Staging renders it once as `404.html`, which
/// the static host serves for every miss, so it is never a page to index.
#[component]
pub(crate) fn NotFound(segments: Vec<String>) -> Element {
    let path = format!("/{}", segments.join("/"));
    rsx! {
        DiscoveryHead {
            title: format!("Page not found | {PUBLIC_PRODUCT_NAME}"),
            description: format!("Nothing here has the address {path}."),
            noindex: true,
        }
        Shell { current: "",
            Section {
                Container { width: Width::Prose,
                    Heading { level: 1, size: HeadingSize::Display, "Page not found" }
                    Text { class: "mt-4", tone: Tone::Muted, "Nothing here has the address {path}." }
                    ArrowLink { class: "mt-6", href: Route::Home {}.to_string(), "Back to the home page" }
                }
            }
        }
    }
}
