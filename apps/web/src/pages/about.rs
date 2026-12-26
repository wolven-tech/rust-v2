//! `/about`.

use dioxus::prelude::*;
use rv2_ui::{
    Container, Divider, Eyebrow, Heading, HeadingSize, NavLink, NavigationRail, ProcessRail,
    ProcessStep, Section, Text, Tone, Width,
};

use rv2_kit::blocks::expandable_panel_strip::{ExpandablePanelStrip, StripPanel};

use crate::PUBLIC_PRODUCT_NAME;
use crate::shell::{Page, PageSection};

#[component]
pub(crate) fn About() -> Element {
    rsx! {
        Page {
            title: format!("About | {PUBLIC_PRODUCT_NAME}"),
            description: format!("Architecture and boundaries of the {PUBLIC_PRODUCT_NAME} AllSource, Axum, and Dioxus product foundation."),
            current: "about",
            Section {
                Container { width: Width::Prose,
                    Eyebrow { "Product foundation" }
                    Heading { level: 1, size: HeadingSize::Display, "About {PUBLIC_PRODUCT_NAME}" }
                    Text { class: "mt-4", tone: Tone::Muted,
                        "One Cargo workspace: Axum API, public Dioxus site, browser app, and \
                         AllSource underneath. Product identity stays outside shared crates."
                    }
                    NavigationRail {
                        label: "About sections",
                        items: vec![
                            NavLink::new("01 Foundation", "#foundation"),
                            NavLink::new("02 Browser boundary", "#boundary"),
                            NavLink::new("03 Release gate", "#release"),
                        ],
                    }
                }
            }
            Section {
                Container {
                    ExpandablePanelStrip {
                        heading: "What is in the workspace",
                        intro: "Four parts, one Cargo workspace.",
                        preview_label: "Open",
                        panels: vec![
                            panel("api", "apps/api", "The Axum API, and the only server process.",
                                "Every write appends an event to AllSource; every read is a fold."),
                            panel("web", "apps/web", "This site, rendered to static HTML.",
                                "Dioxus with server-side generation; no server runs in production."),
                            panel("app", "apps/app", "The authenticated dashboard.",
                                "A client-rendered Dioxus app that reaches the API over REST."),
                            panel("allsource", "AllSource", "The only datastore.",
                                "WAL, Parquet and an in-memory index; no relational database."),
                        ],
                    }
                }
            }
            Divider {}
            PageSection {
                id: "foundation",
                width: Width::Prose,
                title: "Foundation",
                lede: "Events are immutable, read models are replayable, and one Rust type \
                       graph crosses server and browser boundaries.",
            }
            PageSection {
                id: "boundary",
                class: "bg-ground",
                width: Width::Prose,
                title: "Browser boundary",
                lede: "UI, domain, API types, client, and grounded AI contracts compile to \
                       wasm32. Server-only transport remains unreachable from both apps.",
            }
            PageSection {
                id: "release",
                title: "Release gate",
                lede: "Starter release moves through explicit build, stage, and production proof.",
                div { class: "mt-6",
                    ProcessRail {
                        label: "Release process",
                        steps: vec![
                            ProcessStep::new("Build", "Compile Rust and CSS"),
                            ProcessStep::new("Stage", "Validate product identity"),
                            ProcessStep::new("Deploy", "Use checked-in provider config"),
                            ProcessStep::new("Prove", "Check routes and real task"),
                        ],
                    }
                }
            }
        }
    }
}

fn panel(id: &str, title: &str, caption: &str, body: &str) -> StripPanel {
    StripPanel {
        id: id.to_string(),
        title: title.to_string(),
        caption: caption.to_string(),
        preview: rsx! {
            Text { class: "flex h-full items-center p-8 text-lg", tone: Tone::Muted, "{body}" }
        },
    }
}
