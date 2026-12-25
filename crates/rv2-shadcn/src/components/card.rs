//! shadcn's `card`.

use dioxus::prelude::*;

use crate::class::merge;

/// A bordered surface grouping related content and actions.
#[component]
pub fn Card(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "card",
            class: merge("sh:flex sh:flex-col sh:gap-6 sh:rounded-xl sh:border sh:bg-card sh:py-6 sh:text-card-foreground sh:shadow-sm", &class),
            ..attributes,
            {children}
        }
    }
}

/// The card's top area: title, description and an optional action.
#[component]
pub fn CardHeader(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "card-header",
            class: merge("sh:@container/card-header sh:grid sh:auto-rows-min sh:grid-rows-[auto_auto] sh:items-start sh:gap-2 sh:px-6 sh:has-data-[slot=card-action]:grid-cols-[1fr_auto] sh:[.border-b]:pb-6", &class),
            ..attributes,
            {children}
        }
    }
}

/// The card's heading.
#[component]
pub fn CardTitle(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "card-title",
            class: merge("sh:leading-none sh:font-semibold", &class),
            ..attributes,
            {children}
        }
    }
}

/// Supporting text under the card's title.
#[component]
pub fn CardDescription(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "card-description",
            class: merge("sh:text-sm sh:text-muted-foreground", &class),
            ..attributes,
            {children}
        }
    }
}

/// An action pinned to the card header's top-right corner.
#[component]
pub fn CardAction(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "card-action",
            class: merge("sh:col-start-2 sh:row-span-2 sh:row-start-1 sh:self-start sh:justify-self-end", &class),
            ..attributes,
            {children}
        }
    }
}

/// The card's main body.
#[component]
pub fn CardContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "card-content",
            class: merge("sh:px-6", &class),
            ..attributes,
            {children}
        }
    }
}

/// The card's bottom row of actions.
#[component]
pub fn CardFooter(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "card-footer",
            class: merge("sh:flex sh:items-center sh:px-6 sh:[.border-t]:pt-6", &class),
            ..attributes,
            {children}
        }
    }
}
