//! shadcn's `sidebar-07` block: an app sidebar that collapses to icons, with
//! a team switcher, collapsible sections, projects and a user menu.

use dioxus::prelude::*;

pub mod app_sidebar;
pub mod nav_data;
pub mod nav_main;
pub mod nav_projects;
pub mod nav_user;
pub mod team_switcher;

pub use app_sidebar::AppSidebar;
pub use nav_main::NavMain;
pub use nav_projects::NavProjects;
pub use nav_user::NavUser;
pub use team_switcher::TeamSwitcher;

use super::docs::DocsHeader;
use super::sidebar_01::PlaceholderGrid;
use crate::components::sidebar::{SidebarInset, SidebarProvider};

/// An app shell whose sidebar collapses to an icon rail.
#[component]
pub fn Sidebar07() -> Element {
    rsx! {
        SidebarProvider {
            AppSidebar {}
            SidebarInset {
                DocsHeader { class: "sh:border-b-0 sh:transition-[width,height] sh:ease-linear sh:group-has-data-[collapsible=icon]/sidebar-wrapper:h-12" }
                div { class: "sh:flex sh:flex-1 sh:flex-col sh:gap-4 sh:p-4 sh:pt-0",
                    PlaceholderGrid {}
                }
            }
        }
    }
}
