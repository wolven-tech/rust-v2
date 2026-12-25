//! shadcn's `breadcrumb`.
//!
//! Port losses: `BreadcrumbLink`'s `asChild` is not ported; it takes `href`.

use dioxus::prelude::*;

use crate::class::merge;
use crate::icons::{ChevronRightIcon, MoreHorizontalIcon};

/// A trail of links from the site root to the current page.
#[component]
pub fn Breadcrumb(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        nav { "aria-label": "breadcrumb", "data-slot": "breadcrumb", ..attributes, {children} }
    }
}

/// The ordered list of breadcrumb items.
#[component]
pub fn BreadcrumbList(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        ol {
            "data-slot": "breadcrumb-list",
            class: merge("sh:flex sh:flex-wrap sh:items-center sh:gap-1.5 sh:text-sm sh:break-words sh:text-muted-foreground sh:sm:gap-2.5", &class),
            ..attributes,
            {children}
        }
    }
}

/// One step in the breadcrumb trail.
#[component]
pub fn BreadcrumbItem(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        li {
            "data-slot": "breadcrumb-item",
            class: merge("sh:inline-flex sh:items-center sh:gap-1.5", &class),
            ..attributes,
            {children}
        }
    }
}

/// A link to an ancestor page in the trail.
#[component]
pub fn BreadcrumbLink(
    #[props(default)] href: String,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        a {
            "data-slot": "breadcrumb-link",
            href,
            class: merge("sh:transition-colors sh:hover:text-foreground", &class),
            ..attributes,
            {children}
        }
    }
}

/// The current page, the trail's last step.
#[component]
pub fn BreadcrumbPage(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        span {
            "data-slot": "breadcrumb-page",
            role: "link",
            "aria-disabled": "true",
            "aria-current": "page",
            class: merge("sh:font-normal sh:text-foreground", &class),
            ..attributes,
            {children}
        }
    }
}

/// The mark between two steps; a chevron unless `children` are given.
#[component]
pub fn BreadcrumbSeparator(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    rsx! {
        li {
            "data-slot": "breadcrumb-separator",
            role: "presentation",
            "aria-hidden": "true",
            class: merge("sh:[&>svg]:size-3.5", &class),
            ..attributes,
            match children {
                Some(children) => children,
                None => rsx! { ChevronRightIcon {} },
            }
        }
    }
}

/// A "more" mark standing in for collapsed steps.
#[component]
pub fn BreadcrumbEllipsis(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        span {
            "data-slot": "breadcrumb-ellipsis",
            role: "presentation",
            "aria-hidden": "true",
            class: merge("sh:flex sh:size-9 sh:items-center sh:justify-center", &class),
            ..attributes,
            MoreHorizontalIcon { class: "sh:size-4" }
            span { class: "sh:sr-only", "More" }
        }
    }
}
