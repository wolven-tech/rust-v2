//! shadcn's `toggle` (Radix Toggle): a two-state button with `aria-pressed`.

use dioxus::prelude::*;

use crate::class::{join, merge};
use crate::primitives::state::use_controllable;

/// `variant` of [`Toggle`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
}

impl ToggleVariant {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
        }
    }
}

/// `size` of [`Toggle`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleSize {
    #[default]
    Default,
    Sm,
    Lg,
}

impl ToggleSize {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
        }
    }
}

/// shadcn's `toggleVariants`.
pub fn toggle_variants(variant: ToggleVariant, size: ToggleSize) -> String {
    join(&[
        "sh:inline-flex sh:items-center sh:justify-center sh:gap-2 sh:rounded-md sh:text-sm sh:font-medium sh:whitespace-nowrap sh:transition-[color,box-shadow] sh:outline-none sh:hover:bg-muted sh:hover:text-muted-foreground sh:focus-visible:border-ring sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:disabled:pointer-events-none sh:disabled:opacity-50 sh:aria-invalid:border-destructive sh:aria-invalid:ring-destructive/20 sh:data-[state=on]:bg-accent sh:data-[state=on]:text-accent-foreground sh:dark:aria-invalid:ring-destructive/40 sh:[&_svg]:pointer-events-none sh:[&_svg]:shrink-0 sh:[&_svg:not([class*='size-'])]:size-4",
        match variant {
            ToggleVariant::Default => "sh:bg-transparent",
            ToggleVariant::Outline => {
                "sh:border sh:border-input sh:bg-transparent sh:shadow-xs sh:hover:bg-accent sh:hover:text-accent-foreground"
            }
        },
        match size {
            ToggleSize::Default => "sh:h-9 sh:min-w-9 sh:px-2",
            ToggleSize::Sm => "sh:h-8 sh:min-w-8 sh:px-1.5",
            ToggleSize::Lg => "sh:h-10 sh:min-w-10 sh:px-2.5",
        },
    ])
}

/// A button that stays pressed or unpressed, such as Bold in a toolbar.
#[component]
pub fn Toggle(
    /// Controlled when `Some`.
    #[props(default)]
    pressed: ReadSignal<Option<bool>>,
    #[props(default)] default_pressed: bool,
    #[props(default)] on_pressed_change: Option<EventHandler<bool>>,
    #[props(default)] variant: ToggleVariant,
    #[props(default)] size: ToggleSize,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let state = use_controllable(pressed, move || default_pressed, on_pressed_change);
    let on = state.get();
    rsx! {
        button {
            r#type: "button",
            "data-slot": "toggle",
            "aria-pressed": on,
            "data-state": if on { "on" } else { "off" },
            "data-disabled": disabled.then_some(""),
            disabled,
            class: merge(&toggle_variants(variant, size), &class),
            onclick: move |_| state.set(!state.peek()),
            ..attributes,
            {children}
        }
    }
}
