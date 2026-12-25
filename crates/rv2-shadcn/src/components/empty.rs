//! shadcn's `empty`.

use dioxus::prelude::*;

use crate::class::{join, merge};

/// What a list, table or page shows while it holds nothing.
#[component]
pub fn Empty(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "empty",
            class: merge("sh:flex sh:min-w-0 sh:flex-1 sh:flex-col sh:items-center sh:justify-center sh:gap-6 sh:rounded-lg sh:border-dashed sh:p-6 sh:text-center sh:text-balance sh:md:p-12", &class),
            ..attributes,
            {children}
        }
    }
}

/// The empty state's media, title and description.
#[component]
pub fn EmptyHeader(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "empty-header",
            class: merge("sh:flex sh:max-w-sm sh:flex-col sh:items-center sh:gap-2 sh:text-center", &class),
            ..attributes,
            {children}
        }
    }
}

/// `variant` of [`EmptyMedia`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmptyMediaVariant {
    #[default]
    Default,
    Icon,
}

impl EmptyMediaVariant {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Icon => "icon",
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::Default => "sh:bg-transparent",
            Self::Icon => {
                "sh:flex sh:size-10 sh:shrink-0 sh:items-center sh:justify-center sh:rounded-lg sh:bg-muted sh:text-foreground sh:[&_svg:not([class*='size-'])]:size-6"
            }
        }
    }
}

/// The empty state's picture or icon.
#[component]
pub fn EmptyMedia(
    #[props(default)] variant: EmptyMediaVariant,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "empty-icon",
            "data-variant": variant.as_str(),
            class: merge(
                &join(&["sh:mb-2 sh:flex sh:shrink-0 sh:items-center sh:justify-center sh:[&_svg]:pointer-events-none sh:[&_svg]:shrink-0", variant.class()]),
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// The empty state's heading.
#[component]
pub fn EmptyTitle(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "empty-title",
            class: merge("sh:text-lg sh:font-medium sh:tracking-tight", &class),
            ..attributes,
            {children}
        }
    }
}

/// Why it is empty and what to do next.
#[component]
pub fn EmptyDescription(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "empty-description",
            class: merge("sh:text-sm/relaxed sh:text-muted-foreground sh:[&>a]:underline sh:[&>a]:underline-offset-4 sh:[&>a:hover]:text-primary", &class),
            ..attributes,
            {children}
        }
    }
}

/// The empty state's actions.
#[component]
pub fn EmptyContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "empty-content",
            class: merge("sh:flex sh:w-full sh:max-w-sm sh:min-w-0 sh:flex-col sh:items-center sh:gap-4 sh:text-sm sh:text-balance", &class),
            ..attributes,
            {children}
        }
    }
}
