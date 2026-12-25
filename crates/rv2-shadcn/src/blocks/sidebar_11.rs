//! shadcn's `sidebar-11` block: a file explorer with pending changes and a
//! collapsible file tree.

use dioxus::prelude::*;

pub mod app_sidebar;

pub use app_sidebar::{AppSidebar, Change, FileNode, demo_changes, demo_tree};

use super::sidebar_01::PlaceholderGrid;
use crate::components::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::separator::{Orientation, Separator};
use crate::components::sidebar::{SidebarInset, SidebarProvider, SidebarTrigger};

/// A code-browser layout: changes and a file tree beside the open file.
#[component]
pub fn Sidebar11() -> Element {
    rsx! {
        SidebarProvider {
            AppSidebar {}
            SidebarInset {
                header { class: "sh:flex sh:h-16 sh:shrink-0 sh:items-center sh:gap-2 sh:border-b sh:px-4",
                    SidebarTrigger { class: "sh:-ml-1" }
                    Separator { orientation: Orientation::Vertical, class: "sh:mr-2 sh:data-[orientation=vertical]:h-4" }
                    Breadcrumb {
                        BreadcrumbList {
                            BreadcrumbItem { class: "sh:hidden sh:md:block", BreadcrumbLink { href: "#", "components" } }
                            BreadcrumbSeparator { class: "sh:hidden sh:md:block" }
                            BreadcrumbItem { class: "sh:hidden sh:md:block", BreadcrumbLink { href: "#", "ui" } }
                            BreadcrumbSeparator { class: "sh:hidden sh:md:block" }
                            BreadcrumbItem { BreadcrumbPage { "button.tsx" } }
                        }
                    }
                }
                PlaceholderGrid {}
            }
        }
    }
}
