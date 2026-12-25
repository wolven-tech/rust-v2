//! shadcn's `aspect-ratio` (Radix AspectRatio).

use dioxus::prelude::*;

use crate::class::merge;

/// A box that keeps `ratio` (width over height) whatever its width.
#[component]
pub fn AspectRatio(
    #[props(default = 1.0)] ratio: f64,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ratio = if ratio > 0.0 { ratio } else { 1.0 };
    rsx! {
        div { style: "position: relative; width: 100%; padding-bottom: {100.0 / ratio}%;",
            div {
                "data-slot": "aspect-ratio",
                style: "position: absolute; inset: 0;",
                class: merge("", &class),
                ..attributes,
                {children}
            }
        }
    }
}
