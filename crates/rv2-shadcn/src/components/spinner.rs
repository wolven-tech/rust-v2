//! shadcn's `spinner`.

use dioxus::prelude::*;

use crate::class::merge;
use crate::icons::Loader2Icon;

/// A spinning loading indicator, announced as status "Loading".
#[component]
pub fn Spinner(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        span { role: "status", "aria-label": "Loading", "data-slot": "spinner", class: "sh:inline-flex",
            Loader2Icon { class: merge("sh:size-4 sh:animate-spin", &class) }
        }
    }
}
