//! shadcn's `sidebar-14` block: a table of contents in a right-hand sidebar.

use dioxus::prelude::*;

pub mod app_sidebar;

pub use app_sidebar::AppSidebar;

use super::sidebar_01::PlaceholderGrid;
use crate::components::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::sidebar::{SidebarInset, SidebarProvider, SidebarTrigger};

/// A docs page with its table of contents on the right.
#[component]
pub fn Sidebar14() -> Element {
    rsx! {
        SidebarProvider {
            SidebarInset {
                header { class: "sh:flex sh:h-16 sh:shrink-0 sh:items-center sh:gap-2 sh:border-b sh:px-4",
                    Breadcrumb {
                        BreadcrumbList {
                            BreadcrumbItem { class: "sh:hidden sh:md:block", BreadcrumbLink { href: "#", "Build Your Application" } }
                            BreadcrumbSeparator { class: "sh:hidden sh:md:block" }
                            BreadcrumbItem { BreadcrumbPage { "Data Fetching" } }
                        }
                    }
                    SidebarTrigger { class: "sh:-mr-1 sh:ml-auto sh:rotate-180" }
                }
                PlaceholderGrid {}
            }
            AppSidebar {}
        }
    }
}
