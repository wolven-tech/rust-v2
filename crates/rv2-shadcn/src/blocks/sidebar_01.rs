//! shadcn's `sidebar-01` block: a documentation sidebar with a version
//! switcher, a search form and grouped links.

use dioxus::prelude::*;

pub mod app_sidebar;
pub mod search_form;
pub mod version_switcher;

pub use app_sidebar::{AppSidebar, DocsGroup, DocsLink, docs_demo};
pub use search_form::SearchForm;
pub use version_switcher::VersionSwitcher;

use crate::components::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::separator::{Orientation, Separator};
use crate::components::sidebar::{SidebarInset, SidebarProvider, SidebarTrigger};

/// A docs layout: the grouped sidebar beside a page with a breadcrumb header.
#[component]
pub fn Sidebar01(#[props(default = docs_demo())] groups: Vec<DocsGroup>) -> Element {
    rsx! {
        SidebarProvider {
            AppSidebar { groups }
            SidebarInset {
                header { class: "sh:flex sh:h-16 sh:shrink-0 sh:items-center sh:gap-2 sh:border-b sh:px-4",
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
                PlaceholderGrid {}
            }
        }
    }
}

/// The three tiles and the tall panel the sidebar blocks show as page content.
#[component]
pub fn PlaceholderGrid() -> Element {
    rsx! {
        div { class: "sh:flex sh:flex-1 sh:flex-col sh:gap-4 sh:p-4",
            div { class: "sh:grid sh:auto-rows-min sh:gap-4 sh:md:grid-cols-3",
                div { class: "sh:aspect-video sh:rounded-xl sh:bg-muted/50" }
                div { class: "sh:aspect-video sh:rounded-xl sh:bg-muted/50" }
                div { class: "sh:aspect-video sh:rounded-xl sh:bg-muted/50" }
            }
            div { class: "sh:min-h-[100vh] sh:flex-1 sh:rounded-xl sh:bg-muted/50 sh:md:min-h-min" }
        }
    }
}
