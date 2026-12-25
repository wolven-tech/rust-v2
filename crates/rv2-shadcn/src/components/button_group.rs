//! shadcn's `button-group`.
//!
//! Port losses: `ButtonGroupText`'s `asChild` is not ported.

use dioxus::prelude::*;

pub use super::orientation::Orientation;
use super::separator::Separator;
use crate::class::{join, merge};

const BASE: &str = "sh:flex sh:w-fit sh:items-stretch sh:has-[&>[data-slot=button-group]]:gap-2 sh:[&>*]:focus-visible:relative sh:[&>*]:focus-visible:z-10 sh:has-[select[aria-hidden=true]:last-child]:[&>[data-slot=select-trigger]:last-of-type]:rounded-r-md sh:[&>[data-slot=select-trigger]:not([class*='w-'])]:w-fit sh:[&>input]:flex-1";

fn orientation_class(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => {
            "sh:[&>*:not(:first-child)]:rounded-l-none sh:[&>*:not(:first-child)]:border-l-0 sh:[&>*:not(:last-child)]:rounded-r-none"
        }
        Orientation::Vertical => {
            "sh:flex-col sh:[&>*:not(:first-child)]:rounded-t-none sh:[&>*:not(:first-child)]:border-t-0 sh:[&>*:not(:last-child)]:rounded-b-none"
        }
    }
}

/// Buttons joined edge to edge into one control.
#[component]
pub fn ButtonGroup(
    #[props(default)] orientation: Orientation,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            role: "group",
            "data-slot": "button-group",
            "data-orientation": orientation.as_str(),
            class: merge(&join(&[BASE, orientation_class(orientation)]), &class),
            ..attributes,
            {children}
        }
    }
}

/// A text or icon cell inside a button group.
#[component]
pub fn ButtonGroupText(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: merge(
                "sh:flex sh:items-center sh:gap-2 sh:rounded-md sh:border sh:bg-muted sh:px-4 sh:text-sm sh:font-medium sh:shadow-xs sh:[&_svg]:pointer-events-none sh:[&_svg:not([class*='size-'])]:size-4",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// A divider between two buttons of a group.
#[component]
pub fn ButtonGroupSeparator(
    #[props(default = Orientation::Vertical)] orientation: Orientation,
    #[props(default)] class: Option<String>,
) -> Element {
    rsx! {
        Separator {
            orientation,
            class: merge("sh:relative sh:m-0! sh:self-stretch sh:bg-input sh:data-[orientation=vertical]:h-auto", &class),
        }
    }
}
