//! shadcn's `switch` (Radix Switch): a `role="switch"` button.

use dioxus::prelude::*;

use crate::class::merge;
use crate::primitives::state::use_controllable;

/// `size` of [`Switch`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwitchSize {
    #[default]
    Default,
    Sm,
}

/// An on/off control for a setting that applies at once.
#[component]
pub fn Switch(
    /// Controlled when `Some`.
    #[props(default)]
    checked: ReadSignal<Option<bool>>,
    #[props(default)] default_checked: bool,
    #[props(default)] on_checked_change: Option<EventHandler<bool>>,
    #[props(default)] size: SwitchSize,
    #[props(default)] id: Option<String>,
    #[props(default)] name: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let state = use_controllable(checked, move || default_checked, on_checked_change);
    let on = state.get();
    let data_state = if on { "checked" } else { "unchecked" };
    let size = match size {
        SwitchSize::Default => "default",
        SwitchSize::Sm => "sm",
    };
    rsx! {
        button {
            r#type: "button",
            role: "switch",
            id,
            "aria-checked": on,
            "data-state": data_state,
            "data-slot": "switch",
            "data-size": size,
            "data-disabled": disabled.then_some(""),
            disabled,
            class: merge(
                "sh:peer sh:group/switch sh:inline-flex sh:shrink-0 sh:items-center sh:rounded-full sh:border sh:border-transparent sh:shadow-xs sh:transition-all sh:outline-none sh:focus-visible:border-ring sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:disabled:cursor-not-allowed sh:disabled:opacity-50 sh:data-[size=default]:h-[1.15rem] sh:data-[size=default]:w-8 sh:data-[size=sm]:h-3.5 sh:data-[size=sm]:w-6 sh:data-[state=checked]:bg-primary sh:data-[state=unchecked]:bg-input sh:dark:data-[state=unchecked]:bg-input/80",
                &class,
            ),
            onclick: move |_| state.set(!state.peek()),
            ..attributes,
            span {
                "data-slot": "switch-thumb",
                "data-state": data_state,
                class: "sh:pointer-events-none sh:block sh:rounded-full sh:bg-background sh:ring-0 sh:transition-transform sh:group-data-[size=default]/switch:size-4 sh:group-data-[size=sm]/switch:size-3 sh:data-[state=checked]:translate-x-[calc(100%-2px)] sh:data-[state=unchecked]:translate-x-0 sh:dark:data-[state=checked]:bg-primary-foreground sh:dark:data-[state=unchecked]:bg-foreground",
            }
        }
        if let (Some(name), true) = (name, on) {
            input { r#type: "hidden", name, value: "on" }
        }
    }
}
