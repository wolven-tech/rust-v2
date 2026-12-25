//! shadcn's `checkbox` (Radix Checkbox): a `role="checkbox"` button with a
//! third, indeterminate state.

use dioxus::prelude::*;

use crate::class::merge;
use crate::icons::{CheckIcon, MinusIcon};
use crate::primitives::state::use_controllable;

/// A checkbox's state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckedState {
    #[default]
    Unchecked,
    Checked,
    Indeterminate,
}

impl CheckedState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unchecked => "unchecked",
            Self::Checked => "checked",
            Self::Indeterminate => "indeterminate",
        }
    }

    fn aria(self) -> &'static str {
        match self {
            Self::Unchecked => "false",
            Self::Checked => "true",
            Self::Indeterminate => "mixed",
        }
    }
}

impl From<bool> for CheckedState {
    fn from(checked: bool) -> Self {
        if checked {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }
}

/// A box that is ticked, unticked, or indeterminate.
#[component]
pub fn Checkbox(
    /// Controlled when `Some`.
    #[props(default)]
    checked: ReadSignal<Option<CheckedState>>,
    #[props(default)] default_checked: CheckedState,
    #[props(default)] on_checked_change: Option<EventHandler<CheckedState>>,
    #[props(default)] id: Option<String>,
    #[props(default)] name: Option<String>,
    #[props(default = "on".to_string())] value: String,
    #[props(default)] disabled: bool,
    #[props(default)] required: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let state = use_controllable(checked, move || default_checked, on_checked_change);
    let current = state.get();
    rsx! {
        button {
            r#type: "button",
            role: "checkbox",
            id,
            "aria-checked": current.aria(),
            "aria-required": required,
            "data-state": current.as_str(),
            "data-slot": "checkbox",
            "data-disabled": disabled.then_some(""),
            disabled,
            class: merge(
                "sh:peer sh:size-4 sh:shrink-0 sh:rounded-[4px] sh:border sh:border-input sh:shadow-xs sh:transition-shadow sh:outline-none sh:focus-visible:border-ring sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:disabled:cursor-not-allowed sh:disabled:opacity-50 sh:aria-invalid:border-destructive sh:aria-invalid:ring-destructive/20 sh:data-[state=checked]:border-primary sh:data-[state=checked]:bg-primary sh:data-[state=checked]:text-primary-foreground sh:dark:bg-input/30 sh:dark:aria-invalid:ring-destructive/40 sh:dark:data-[state=checked]:bg-primary",
                &class,
            ),
            onclick: move |_| {
                let next = match state.peek() {
                    CheckedState::Checked => CheckedState::Unchecked,
                    _ => CheckedState::Checked,
                };
                state.set(next);
            },
            ..attributes,
            if current != CheckedState::Unchecked {
                span {
                    "data-slot": "checkbox-indicator",
                    "data-state": current.as_str(),
                    class: "sh:grid sh:place-content-center sh:text-current sh:transition-none",
                    if current == CheckedState::Indeterminate {
                        MinusIcon { class: "sh:size-3.5" }
                    } else {
                        CheckIcon { class: "sh:size-3.5" }
                    }
                }
            }
        }
        if let (Some(name), CheckedState::Checked) = (name, current) {
            input { r#type: "hidden", name, value }
        }
    }
}
