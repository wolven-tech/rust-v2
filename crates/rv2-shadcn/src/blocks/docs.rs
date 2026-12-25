//! Parts several sidebar blocks share: the docs sample data, the brand
//! header button and the breadcrumb page header.

use dioxus::prelude::*;

use super::sidebar_01::{DocsGroup, docs_demo};
use crate::components::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::separator::{Orientation, Separator};
use crate::components::sidebar::{
    SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem, SidebarTrigger,
};
use crate::icons::GalleryVerticalEndIcon;

/// `docs_demo` plus the Community group the later blocks add.
pub fn docs_with_community() -> Vec<DocsGroup> {
    let mut groups = docs_demo();
    groups.push(DocsGroup {
        title: "Community".to_string(),
        url: "#".to_string(),
        items: vec![super::sidebar_01::DocsLink {
            title: "Contribution Guide".to_string(),
            url: "#".to_string(),
            is_active: false,
        }],
    });
    groups
}

/// The "Documentation v1.0.0" brand button at the top of a docs sidebar.
#[component]
pub fn DocsBrand() -> Element {
    rsx! {
        SidebarMenu {
            SidebarMenuItem {
                SidebarMenuButton { size: SidebarMenuButtonSize::Lg, href: "#",
                    div { class: "sh:flex sh:aspect-square sh:size-8 sh:items-center sh:justify-center sh:rounded-lg sh:bg-sidebar-primary sh:text-sidebar-primary-foreground",
                        GalleryVerticalEndIcon { class: "sh:size-4" }
                    }
                    div { class: "sh:flex sh:flex-col sh:gap-0.5 sh:leading-none",
                        span { class: "sh:font-medium", "Documentation" }
                        span { "v1.0.0" }
                    }
                }
            }
        }
    }
}

/// The page header: sidebar trigger, a rule and the breadcrumb.
#[component]
pub fn DocsHeader(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        header { class: crate::class::merge("sh:flex sh:h-16 sh:shrink-0 sh:items-center sh:gap-2 sh:border-b sh:px-4", &class),
            SidebarTrigger { class: "sh:-ml-1" }
            Separator { orientation: Orientation::Vertical, class: "sh:mr-2 sh:data-[orientation=vertical]:h-4" }
            Breadcrumb {
                BreadcrumbList {
                    BreadcrumbItem { class: "sh:hidden sh:md:block",
                        BreadcrumbLink { href: "#", "Build Your Application" }
                    }
                    BreadcrumbSeparator { class: "sh:hidden sh:md:block" }
                    BreadcrumbItem { BreadcrumbPage { "Data Fetching" } }
                }
            }
        }
    }
}
