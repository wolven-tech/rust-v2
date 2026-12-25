//! shadcn's `badge`.
//!
//! Port losses: `asChild` renders an `<a href>` (see [`Badge`]'s `href`).

use dioxus::prelude::*;

use crate::class::{join, merge};

/// `variant` of [`Badge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

impl BadgeVariant {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Secondary => "secondary",
            Self::Destructive => "destructive",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Link => "link",
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::Default => "sh:bg-primary sh:text-primary-foreground sh:[a&]:hover:bg-primary/90",
            Self::Secondary => {
                "sh:bg-secondary sh:text-secondary-foreground sh:[a&]:hover:bg-secondary/90"
            }
            Self::Destructive => {
                "sh:bg-destructive sh:text-primary-foreground sh:focus-visible:ring-destructive/20 sh:dark:bg-destructive/60 sh:dark:focus-visible:ring-destructive/40 sh:[a&]:hover:bg-destructive/90"
            }
            Self::Outline => {
                "sh:border-border sh:text-foreground sh:[a&]:hover:bg-accent sh:[a&]:hover:text-accent-foreground"
            }
            Self::Ghost => "sh:[a&]:hover:bg-accent sh:[a&]:hover:text-accent-foreground",
            Self::Link => "sh:text-primary sh:underline-offset-4 sh:[a&]:hover:underline",
        }
    }
}

const BASE: &str = "sh:inline-flex sh:w-fit sh:shrink-0 sh:items-center sh:justify-center sh:gap-1 sh:overflow-hidden sh:rounded-full sh:border sh:border-transparent sh:px-2 sh:py-0.5 sh:text-xs sh:font-medium sh:whitespace-nowrap sh:transition-[color,box-shadow] sh:focus-visible:border-ring sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:aria-invalid:border-destructive sh:aria-invalid:ring-destructive/20 sh:dark:aria-invalid:ring-destructive/40 sh:[&>svg]:pointer-events-none sh:[&>svg]:size-3";

/// shadcn's `badgeVariants`: the classes a badge of `variant` carries.
pub fn badge_variants(variant: BadgeVariant) -> String {
    join(&[BASE, variant.class()])
}

/// A small label for a status, count or tag.
#[component]
pub fn Badge(
    #[props(default)] variant: BadgeVariant,
    /// Renders an `<a href>` with the badge's classes.
    #[props(default)]
    href: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let class = merge(&badge_variants(variant), &class);
    if let Some(href) = href {
        return rsx! {
            a { "data-slot": "badge", "data-variant": variant.as_str(), href, class, ..attributes, {children} }
        };
    }
    rsx! {
        span { "data-slot": "badge", "data-variant": variant.as_str(), class, ..attributes, {children} }
    }
}
