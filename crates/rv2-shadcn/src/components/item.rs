//! shadcn's `item`: a row of media, title, description and actions.
//!
//! Port losses: `asChild` renders an `<a href>` (see [`Item`]'s `href`).

use dioxus::prelude::*;

use super::separator::Separator;
use crate::class::{join, merge};

/// `variant` of [`Item`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemVariant {
    #[default]
    Default,
    Outline,
    Muted,
}

/// `size` of [`Item`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemSize {
    #[default]
    Default,
    Sm,
}

/// `variant` of [`ItemMedia`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemMediaVariant {
    #[default]
    Default,
    Icon,
    Image,
}

/// A list of items.
#[component]
pub fn ItemGroup(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            role: "list",
            "data-slot": "item-group",
            class: merge("sh:group/item-group sh:flex sh:flex-col", &class),
            ..attributes,
            {children}
        }
    }
}

/// A rule between two items of a group.
#[component]
pub fn ItemSeparator(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        Separator { class: merge("sh:my-0", &class) }
    }
}

/// One row: media, a title and description, and actions.
#[component]
pub fn Item(
    #[props(default)] variant: ItemVariant,
    #[props(default)] size: ItemSize,
    /// Renders an `<a href>` with the item's classes.
    #[props(default)]
    href: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (variant_name, variant_class) = match variant {
        ItemVariant::Default => ("default", "sh:bg-transparent"),
        ItemVariant::Outline => ("outline", "sh:border-border"),
        ItemVariant::Muted => ("muted", "sh:bg-muted/50"),
    };
    let (size_name, size_class) = match size {
        ItemSize::Default => ("default", "sh:gap-4 sh:p-4"),
        ItemSize::Sm => ("sm", "sh:gap-2.5 sh:px-4 sh:py-3"),
    };
    let class = merge(
        &join(&[
            "sh:group/item sh:flex sh:flex-wrap sh:items-center sh:rounded-md sh:border sh:border-transparent sh:text-sm sh:transition-colors sh:duration-100 sh:outline-none sh:focus-visible:border-ring sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:[a]:transition-colors sh:[a]:hover:bg-accent/50",
            variant_class,
            size_class,
        ]),
        &class,
    );
    if let Some(href) = href {
        return rsx! {
            a { "data-slot": "item", "data-variant": variant_name, "data-size": size_name, href, class, ..attributes, {children} }
        };
    }
    rsx! {
        div { "data-slot": "item", "data-variant": variant_name, "data-size": size_name, class, ..attributes, {children} }
    }
}

/// The item's icon or image.
#[component]
pub fn ItemMedia(
    #[props(default)] variant: ItemMediaVariant,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (name, extra) = match variant {
        ItemMediaVariant::Default => ("default", "sh:bg-transparent"),
        ItemMediaVariant::Icon => (
            "icon",
            "sh:size-8 sh:rounded-sm sh:border sh:bg-muted sh:[&_svg:not([class*='size-'])]:size-4",
        ),
        ItemMediaVariant::Image => (
            "image",
            "sh:size-10 sh:overflow-hidden sh:rounded-sm sh:[&_img]:size-full sh:[&_img]:object-cover",
        ),
    };
    rsx! {
        div {
            "data-slot": "item-media",
            "data-variant": name,
            class: merge(
                &join(&[
                    "sh:flex sh:shrink-0 sh:items-center sh:justify-center sh:gap-2 sh:group-has-[[data-slot=item-description]]/item:translate-y-0.5 sh:group-has-[[data-slot=item-description]]/item:self-start sh:[&_svg]:pointer-events-none",
                    extra,
                ]),
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// The item's title and description column.
#[component]
pub fn ItemContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "item-content",
            class: merge("sh:flex sh:flex-1 sh:flex-col sh:gap-1 sh:[&+[data-slot=item-content]]:flex-none", &class),
            ..attributes,
            {children}
        }
    }
}

/// The item's title.
#[component]
pub fn ItemTitle(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "item-title",
            class: merge("sh:flex sh:w-fit sh:items-center sh:gap-2 sh:text-sm sh:leading-snug sh:font-medium", &class),
            ..attributes,
            {children}
        }
    }
}

/// The item's secondary text, clamped to two lines.
#[component]
pub fn ItemDescription(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        p {
            "data-slot": "item-description",
            class: merge("sh:line-clamp-2 sh:text-sm sh:leading-normal sh:font-normal sh:text-balance sh:text-muted-foreground sh:[&>a]:underline sh:[&>a]:underline-offset-4 sh:[&>a:hover]:text-primary", &class),
            ..attributes,
            {children}
        }
    }
}

/// The item's buttons.
#[component]
pub fn ItemActions(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "item-actions",
            class: merge("sh:flex sh:items-center sh:gap-2", &class),
            ..attributes,
            {children}
        }
    }
}

/// A full-width row above the item's content.
#[component]
pub fn ItemHeader(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "item-header",
            class: merge("sh:flex sh:basis-full sh:items-center sh:justify-between sh:gap-2", &class),
            ..attributes,
            {children}
        }
    }
}

/// A full-width row below the item's content.
#[component]
pub fn ItemFooter(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "item-footer",
            class: merge("sh:flex sh:basis-full sh:items-center sh:justify-between sh:gap-2", &class),
            ..attributes,
            {children}
        }
    }
}
