//! Links the crate's compiled stylesheets.

use dioxus::prelude::*;

const SHADCN: Asset = asset!("/assets/shadcn.css");
const BASE: Asset = asset!("/assets/shadcn-base.css");

/// Links rv2-shadcn's stylesheet, and Tailwind's preflight when `base` is set.
///
/// Render once near the root. Leave `base` off in an rv2 app: its own Tailwind
/// build already ships preflight.
#[component]
pub fn ShadcnTheme(#[props(default)] base: bool) -> Element {
    rsx! {
        if base {
            document::Link { rel: "stylesheet", href: BASE }
        }
        document::Link { rel: "stylesheet", href: SHADCN }
    }
}
