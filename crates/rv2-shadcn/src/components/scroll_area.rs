//! shadcn's `scroll-area` (Radix ScrollArea).
//!
//! Port losses: Radix hides the native scrollbar and draws its own thumb,
//! sized and moved in JS. Here the viewport scrolls natively with a thin
//! scrollbar; [`ScrollBar`] only sets which axis may scroll.

use dioxus::prelude::*;

pub use super::orientation::Orientation;
use crate::class::merge;

#[derive(Clone, Copy)]
struct ScrollContext {
    horizontal: Signal<bool>,
}

/// A region that scrolls inside a fixed size, with a slim scrollbar.
#[component]
pub fn ScrollArea(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let horizontal = use_signal(|| false);
    use_context_provider(|| ScrollContext { horizontal });
    let overflow = if horizontal() {
        "overflow: auto;"
    } else {
        "overflow-y: auto; overflow-x: hidden;"
    };
    rsx! {
        div {
            "data-slot": "scroll-area",
            class: merge("sh:relative", &class),
            ..attributes,
            div {
                "data-slot": "scroll-area-viewport",
                tabindex: "0",
                style: "{overflow} scrollbar-width: thin;",
                class: "sh:size-full sh:rounded-[inherit] sh:transition-[color,box-shadow] sh:outline-none sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:focus-visible:outline-1",
                {children}
            }
        }
    }
}

/// Lets a scroll area also scroll along `orientation`.
#[component]
pub fn ScrollBar(#[props(default = Orientation::Vertical)] orientation: Orientation) -> Element {
    if let Some(mut context) = try_use_context::<ScrollContext>()
        && orientation == Orientation::Horizontal
        && !*context.horizontal.peek()
    {
        context.horizontal.set(true);
    }
    rsx! {
        span {
            "data-slot": "scroll-area-scrollbar",
            "data-orientation": orientation.as_str(),
            hidden: true,
        }
    }
}
