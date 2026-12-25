//! Demos for rv2-shadcn: one per component and block module.
//!
//! Layout uses the gallery's own `gl-*` classes only. No app's Tailwind build
//! scans this crate, and `sh:` classes belong to rv2-shadcn alone (ADR 006).

use dioxus::prelude::*;
use rv2_shadcn::ShadcnTheme;

pub mod blocks;
pub mod composite;
pub mod overlays;
pub mod presentational;
pub mod stateful;

/// One demo card, with the crate's stylesheet linked.
#[component]
pub fn Demo(name: &'static str, #[props(default)] wide: bool, children: Element) -> Element {
    let card = if wide {
        "gl-card gl-card-wide"
    } else {
        "gl-card"
    };
    rsx! {
        ShadcnTheme {}
        article { class: "gl-item",
            h3 { "{name}" }
            div { class: "gl-stage",
                div { class: "{card}", {children} }
            }
        }
    }
}
