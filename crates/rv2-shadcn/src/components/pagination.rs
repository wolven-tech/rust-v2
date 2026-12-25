//! shadcn's `pagination`.

use dioxus::prelude::*;

use super::button::{ButtonSize, ButtonVariant, button_variants};
use crate::class::merge;
use crate::icons::{ChevronLeftIcon, ChevronRightIcon, MoreHorizontalIcon};

/// Page navigation: previous, numbered pages and next.
#[component]
pub fn Pagination(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        nav {
            role: "navigation",
            "aria-label": "pagination",
            "data-slot": "pagination",
            class: merge("sh:mx-auto sh:flex sh:w-full sh:justify-center", &class),
            ..attributes,
            {children}
        }
    }
}

/// The row of pagination items.
#[component]
pub fn PaginationContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        ul {
            "data-slot": "pagination-content",
            class: merge("sh:flex sh:flex-row sh:items-center sh:gap-1", &class),
            ..attributes,
            {children}
        }
    }
}

/// One slot in the pagination row.
#[component]
pub fn PaginationItem(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        li {
            "data-slot": "pagination-item",
            class: merge("", &class),
            ..attributes,
            {children}
        }
    }
}

/// A link to one page; `is_active` marks the current page.
#[component]
pub fn PaginationLink(
    #[props(default)] href: String,
    #[props(default)] is_active: bool,
    #[props(default = ButtonSize::Icon)] size: ButtonSize,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let variant = if is_active {
        ButtonVariant::Outline
    } else {
        ButtonVariant::Ghost
    };
    rsx! {
        a {
            "aria-current": is_active.then_some("page"),
            "data-slot": "pagination-link",
            "data-active": is_active,
            href,
            class: merge(&button_variants(variant, size), &class),
            ..attributes,
            {children}
        }
    }
}

/// The link to the previous page.
#[component]
pub fn PaginationPrevious(
    #[props(default)] href: String,
    #[props(default)] class: Option<String>,
) -> Element {
    rsx! {
        PaginationLink {
            href,
            size: ButtonSize::Default,
            aria_label: "Go to previous page",
            class: merge("sh:gap-1 sh:px-2.5 sh:sm:pl-2.5", &class),
            ChevronLeftIcon {}
            span { class: "sh:hidden sh:sm:block", "Previous" }
        }
    }
}

/// The link to the next page.
#[component]
pub fn PaginationNext(
    #[props(default)] href: String,
    #[props(default)] class: Option<String>,
) -> Element {
    rsx! {
        PaginationLink {
            href,
            size: ButtonSize::Default,
            aria_label: "Go to next page",
            class: merge("sh:gap-1 sh:px-2.5 sh:sm:pr-2.5", &class),
            span { class: "sh:hidden sh:sm:block", "Next" }
            ChevronRightIcon {}
        }
    }
}

/// A gap mark for pages not shown.
#[component]
pub fn PaginationEllipsis(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        span {
            "aria-hidden": "true",
            "data-slot": "pagination-ellipsis",
            class: merge("sh:flex sh:size-9 sh:items-center sh:justify-center", &class),
            MoreHorizontalIcon { class: "sh:size-4" }
            span { class: "sh:sr-only", "More pages" }
        }
    }
}
