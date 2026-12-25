//! shadcn's `sidebar-08` block: an inset sidebar with sections, projects,
//! secondary links and a user menu.

use dioxus::prelude::*;

pub mod app_sidebar;
pub mod nav_main;
pub mod nav_secondary;

pub use super::sidebar_07::{NavProjects, NavUser};
pub use app_sidebar::AppSidebar;
pub use nav_main::NavMain;
pub use nav_secondary::{NavSecondary, SecondaryIcon, SecondaryLink};

use super::docs::DocsHeader;
use super::sidebar_01::PlaceholderGrid;
use crate::components::sidebar::{SidebarInset, SidebarProvider};

/// An app shell with an inset sidebar.
#[component]
pub fn Sidebar08() -> Element {
    rsx! {
        SidebarProvider {
            AppSidebar {}
            SidebarInset {
                DocsHeader { class: "sh:border-b-0" }
                div { class: "sh:flex sh:flex-1 sh:flex-col sh:gap-4 sh:p-4 sh:pt-0", PlaceholderGrid {} }
            }
        }
    }
}
