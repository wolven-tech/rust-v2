//! shadcn's `skeleton`.

use dioxus::prelude::*;

use crate::class::merge;

/// A pulsing placeholder shown while content loads.
#[component]
pub fn Skeleton(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "skeleton",
            class: merge("sh:animate-pulse sh:rounded-md sh:bg-accent", &class),
            ..attributes,
            {children}
        }
    }
}
