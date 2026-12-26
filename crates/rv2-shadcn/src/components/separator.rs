//! shadcn's `separator` (Radix Separator).

use dioxus::prelude::*;

pub use super::orientation::Orientation;
use crate::class::merge;

/// A thin rule between groups of content, horizontal or vertical.
///
/// `decorative` (the default) hides it from assistive technology; otherwise
/// it is a `role="separator"` with `aria-orientation`.
#[component]
pub fn Separator(
    #[props(default)] orientation: Orientation,
    #[props(default = true)] decorative: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let role = if decorative { "none" } else { "separator" };
    let aria_orientation =
        (!decorative && orientation == Orientation::Vertical).then_some("vertical");
    rsx! {
        div {
            "data-slot": "separator",
            "data-orientation": orientation.as_str(),
            role,
            "aria-orientation": aria_orientation,
            class: merge(
                "sh:shrink-0 sh:bg-border sh:data-[orientation=horizontal]:h-px sh:data-[orientation=horizontal]:w-full sh:data-[orientation=vertical]:h-full sh:data-[orientation=vertical]:w-px",
                &class,
            ),
            ..attributes,
        }
    }
}
