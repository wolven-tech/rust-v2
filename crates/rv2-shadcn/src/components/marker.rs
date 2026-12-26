//! shadcn's `marker`: a small inline label, such as a date divider in a thread.
//!
//! Port losses: `asChild` is not ported.

use dioxus::prelude::*;

use crate::class::{join, merge};

/// `variant` of [`Marker`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkerVariant {
    #[default]
    Default,
    Separator,
    Border,
}

/// A muted inline label, optionally flanked by rules or underlined.
#[component]
pub fn Marker(
    #[props(default)] variant: MarkerVariant,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (name, extra) = match variant {
        MarkerVariant::Default => ("default", ""),
        MarkerVariant::Separator => (
            "separator",
            "sh:before:mr-1 sh:before:h-px sh:before:min-w-0 sh:before:flex-1 sh:before:bg-border sh:after:ml-1 sh:after:h-px sh:after:min-w-0 sh:after:flex-1 sh:after:bg-border",
        ),
        MarkerVariant::Border => ("border", "sh:border-b sh:border-border sh:pb-2"),
    };
    rsx! {
        div {
            "data-slot": "marker",
            "data-variant": name,
            class: merge(
                &join(&[
                    "sh:group/marker sh:relative sh:flex sh:min-h-4 sh:w-full sh:items-center sh:gap-2 sh:text-left sh:text-sm sh:text-muted-foreground sh:[&_svg:not([class*='size-'])]:size-4 sh:[a]:underline sh:[a]:underline-offset-3 sh:[a]:hover:text-foreground",
                    extra,
                ]),
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// The marker's leading icon.
#[component]
pub fn MarkerIcon(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        span {
            "data-slot": "marker-icon",
            "aria-hidden": "true",
            class: merge("sh:size-4 sh:shrink-0 sh:[&_svg:not([class*='size-'])]:size-4", &class),
            ..attributes,
            {children}
        }
    }
}

/// The marker's text.
#[component]
pub fn MarkerContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        span {
            "data-slot": "marker-content",
            class: merge("sh:min-w-0 sh:wrap-break-word sh:group-data-[variant=separator]/marker:flex-none sh:group-data-[variant=separator]/marker:text-center sh:*:[a]:underline sh:*:[a]:underline-offset-3 sh:*:[a]:hover:text-foreground", &class),
            ..attributes,
            {children}
        }
    }
}
