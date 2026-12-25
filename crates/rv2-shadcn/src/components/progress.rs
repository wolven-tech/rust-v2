//! shadcn's `progress` (Radix Progress).

use dioxus::prelude::*;

use crate::class::merge;

/// A bar showing how far a task has got, `value` out of `max`.
///
/// With no `value` it is indeterminate (`data-state="indeterminate"`).
#[component]
pub fn Progress(
    #[props(default)] value: Option<f64>,
    #[props(default = 100.0)] max: f64,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let max = if max > 0.0 { max } else { 100.0 };
    let value = value.map(|value| value.clamp(0.0, max));
    let state = match value {
        None => "indeterminate",
        Some(value) if value >= max => "complete",
        Some(_) => "loading",
    };
    let percent = value.map_or(0.0, |value| value / max * 100.0);
    rsx! {
        div {
            "data-slot": "progress",
            role: "progressbar",
            "aria-valuemin": "0",
            "aria-valuemax": "{max}",
            "aria-valuenow": value.map(|value| value.to_string()),
            "data-state": state,
            "data-max": "{max}",
            class: merge("sh:relative sh:h-2 sh:w-full sh:overflow-hidden sh:rounded-full sh:bg-primary/20", &class),
            ..attributes,
            div {
                "data-slot": "progress-indicator",
                "data-state": state,
                class: "sh:h-full sh:w-full sh:flex-1 sh:bg-primary sh:transition-all",
                style: "transform: translateX(-{100.0 - percent}%);",
            }
        }
    }
}
