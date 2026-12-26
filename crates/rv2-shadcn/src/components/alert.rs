//! shadcn's `alert`.

use dioxus::prelude::*;

use crate::class::{join, merge};

/// `variant` of [`Alert`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
}

impl AlertVariant {
    pub fn class(self) -> &'static str {
        match self {
            Self::Default => "sh:bg-card sh:text-card-foreground",
            Self::Destructive => {
                "sh:bg-card sh:text-destructive sh:*:data-[slot=alert-description]:text-destructive/90 sh:[&>svg]:text-current"
            }
        }
    }
}

const BASE: &str = "sh:relative sh:grid sh:w-full sh:grid-cols-[0_1fr] sh:items-start sh:gap-y-0.5 sh:rounded-lg sh:border sh:px-4 sh:py-3 sh:text-sm sh:has-[>svg]:grid-cols-[calc(var(--sh-spacing)*4)_1fr] sh:has-[>svg]:gap-x-3 sh:[&>svg]:size-4 sh:[&>svg]:translate-y-0.5 sh:[&>svg]:text-current";

/// A callout that draws attention to a message, with an optional icon.
#[component]
pub fn Alert(
    #[props(default)] variant: AlertVariant,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "alert",
            role: "alert",
            class: merge(&join(&[BASE, variant.class()]), &class),
            ..attributes,
            {children}
        }
    }
}

/// The alert's one-line heading.
#[component]
pub fn AlertTitle(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "alert-title",
            class: merge("sh:col-start-2 sh:line-clamp-1 sh:min-h-4 sh:font-medium sh:tracking-tight", &class),
            ..attributes,
            {children}
        }
    }
}

/// The alert's body text.
#[component]
pub fn AlertDescription(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "alert-description",
            class: merge(
                "sh:col-start-2 sh:grid sh:justify-items-start sh:gap-1 sh:text-sm sh:text-muted-foreground sh:[&_p]:leading-relaxed",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}
