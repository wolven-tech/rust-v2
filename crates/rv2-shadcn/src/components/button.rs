//! shadcn's `button`.
//!
//! Port losses: `asChild` cannot merge props onto an arbitrary child in
//! Dioxus; `as_child` renders the button's classes on an `<a>` instead, which
//! covers the original's main use (a link styled as a button).

use dioxus::prelude::*;

use crate::class::{join, merge};

/// `variant` of [`Button`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Default,
    Destructive,
    Outline,
    Secondary,
    Ghost,
    Link,
}

impl ButtonVariant {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
            Self::Outline => "outline",
            Self::Secondary => "secondary",
            Self::Ghost => "ghost",
            Self::Link => "link",
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::Default => "sh:bg-primary sh:text-primary-foreground sh:hover:bg-primary/90",
            Self::Destructive => {
                "sh:bg-destructive sh:text-primary-foreground sh:hover:bg-destructive/90 sh:focus-visible:ring-destructive/20 sh:dark:bg-destructive/60 sh:dark:focus-visible:ring-destructive/40"
            }
            Self::Outline => {
                "sh:border sh:bg-background sh:shadow-xs sh:hover:bg-accent sh:hover:text-accent-foreground sh:dark:border-input sh:dark:bg-input/30 sh:dark:hover:bg-input/50"
            }
            Self::Secondary => {
                "sh:bg-secondary sh:text-secondary-foreground sh:hover:bg-secondary/80"
            }
            Self::Ghost => {
                "sh:hover:bg-accent sh:hover:text-accent-foreground sh:dark:hover:bg-accent/50"
            }
            Self::Link => "sh:text-primary sh:underline-offset-4 sh:hover:underline",
        }
    }
}

/// `size` of [`Button`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    #[default]
    Default,
    Xs,
    Sm,
    Lg,
    Icon,
    IconXs,
    IconSm,
    IconLg,
}

impl ButtonSize {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Lg => "lg",
            Self::Icon => "icon",
            Self::IconXs => "icon-xs",
            Self::IconSm => "icon-sm",
            Self::IconLg => "icon-lg",
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::Default => "sh:h-9 sh:px-4 sh:py-2 sh:has-[>svg]:px-3",
            Self::Xs => {
                "sh:h-6 sh:gap-1 sh:rounded-md sh:px-2 sh:text-xs sh:has-[>svg]:px-1.5 sh:[&_svg:not([class*='size-'])]:size-3"
            }
            Self::Sm => "sh:h-8 sh:gap-1.5 sh:rounded-md sh:px-3 sh:has-[>svg]:px-2.5",
            Self::Lg => "sh:h-10 sh:rounded-md sh:px-6 sh:has-[>svg]:px-4",
            Self::Icon => "sh:size-9",
            Self::IconXs => "sh:size-6 sh:rounded-md sh:[&_svg:not([class*='size-'])]:size-3",
            Self::IconSm => "sh:size-8",
            Self::IconLg => "sh:size-10",
        }
    }
}

const BASE: &str = "sh:inline-flex sh:shrink-0 sh:items-center sh:justify-center sh:gap-2 sh:rounded-md sh:text-sm sh:font-medium sh:whitespace-nowrap sh:transition-all sh:outline-none sh:focus-visible:border-ring sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:disabled:pointer-events-none sh:disabled:opacity-50 sh:aria-invalid:border-destructive sh:aria-invalid:ring-destructive/20 sh:dark:aria-invalid:ring-destructive/40 sh:[&_svg]:pointer-events-none sh:[&_svg]:shrink-0 sh:[&_svg:not([class*='size-'])]:size-4";

/// The class string a [`Button`] of this variant and size carries, for parts
/// that style another element as a button (shadcn's `buttonVariants`).
pub fn button_variants(variant: ButtonVariant, size: ButtonSize) -> String {
    join(&[BASE, variant.class(), size.class()])
}

/// A clickable action, in six variants and eight sizes.
#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    /// Renders an `<a href>` with the button's classes.
    #[props(default)]
    as_child: bool,
    #[props(default)] href: Option<String>,
    #[props(default = "button".to_string())] r#type: String,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let class = merge(&button_variants(variant, size), &class);
    if as_child || href.is_some() {
        return rsx! {
            a {
                "data-slot": "button",
                "data-variant": variant.as_str(),
                "data-size": size.as_str(),
                href: href.unwrap_or_default(),
                class,
                onclick: move |event| {
                    if let Some(handler) = onclick {
                        handler.call(event);
                    }
                },
                ..attributes,
                {children}
            }
        };
    }
    rsx! {
        button {
            "data-slot": "button",
            "data-variant": variant.as_str(),
            "data-size": size.as_str(),
            r#type,
            disabled,
            class,
            onclick: move |event| {
                if let Some(handler) = onclick {
                    handler.call(event);
                }
            },
            ..attributes,
            {children}
        }
    }
}
