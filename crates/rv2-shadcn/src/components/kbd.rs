//! shadcn's `kbd`.

use dioxus::prelude::*;

use crate::class::merge;

/// A keyboard key or shortcut chip.
#[component]
pub fn Kbd(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        kbd {
            "data-slot": "kbd",
            class: merge("sh:pointer-events-none sh:inline-flex sh:h-5 sh:w-fit sh:min-w-5 sh:items-center sh:justify-center sh:gap-1 sh:rounded-sm sh:bg-muted sh:px-1 sh:font-sans sh:text-xs sh:font-medium sh:text-muted-foreground sh:select-none sh:[&_svg:not([class*='size-'])]:size-3 sh:[[data-slot=tooltip-content]_&]:bg-background/20 sh:[[data-slot=tooltip-content]_&]:text-background sh:dark:[[data-slot=tooltip-content]_&]:bg-background/10", &class),
            ..attributes,
            {children}
        }
    }
}

/// Several keys of one shortcut, side by side.
#[component]
pub fn KbdGroup(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        kbd {
            "data-slot": "kbd-group",
            class: merge("sh:inline-flex sh:items-center sh:gap-1", &class),
            ..attributes,
            {children}
        }
    }
}
