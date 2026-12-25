//! shadcn's `sidebar-10` block: a notes app sidebar with search, favourites,
//! workspaces and a page-actions popover in the header.

use dioxus::prelude::*;

pub mod app_sidebar;
pub mod nav_actions;
pub mod nav_favorites;
pub mod nav_workspaces;
pub mod notes_data;

pub use app_sidebar::AppSidebar;
pub use nav_actions::NavActions;
pub use nav_favorites::NavFavorites;
pub use nav_workspaces::NavWorkspaces;

use crate::components::breadcrumb::{Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage};
use crate::components::separator::{Orientation, Separator};
use crate::components::sidebar::{SidebarInset, SidebarProvider, SidebarTrigger};

/// A notes layout: the workspace sidebar beside a page and its actions.
#[component]
pub fn Sidebar10() -> Element {
    rsx! {
        SidebarProvider {
            AppSidebar {}
            SidebarInset {
                header { class: "sh:flex sh:h-14 sh:shrink-0 sh:items-center sh:gap-2",
                    div { class: "sh:flex sh:flex-1 sh:items-center sh:gap-2 sh:px-3",
                        SidebarTrigger {}
                        Separator { orientation: Orientation::Vertical, class: "sh:mr-2 sh:data-[orientation=vertical]:h-4" }
                        Breadcrumb {
                            BreadcrumbList {
                                BreadcrumbItem { BreadcrumbPage { class: "sh:line-clamp-1", "Project Management & Task Tracking" } }
                            }
                        }
                    }
                    div { class: "sh:ml-auto sh:px-3", NavActions {} }
                }
                div { class: "sh:flex sh:flex-1 sh:flex-col sh:gap-4 sh:px-4 sh:py-10",
                    div { class: "sh:mx-auto sh:h-24 sh:w-full sh:max-w-3xl sh:rounded-xl sh:bg-muted/50" }
                    div { class: "sh:mx-auto sh:h-full sh:w-full sh:max-w-3xl sh:rounded-xl sh:bg-muted/50" }
                }
            }
        }
    }
}
