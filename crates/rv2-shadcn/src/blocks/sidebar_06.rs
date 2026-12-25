//! shadcn's `sidebar-06` block: section menus open as dropdowns beside the
//! sidebar, with a newsletter card in the footer.

use dioxus::prelude::*;

pub mod app_sidebar;
pub mod nav_main;
pub mod sidebar_opt_in_form;

pub use app_sidebar::AppSidebar;
pub use nav_main::NavMain;
pub use sidebar_opt_in_form::SidebarOptInForm;

use super::docs::DocsHeader;
use super::sidebar_01::PlaceholderGrid;
use crate::components::sidebar::{SidebarInset, SidebarProvider};

/// A docs layout whose sections open as dropdown menus.
#[component]
pub fn Sidebar06() -> Element {
    rsx! {
        SidebarProvider {
            AppSidebar {}
            SidebarInset {
                DocsHeader {}
                PlaceholderGrid {}
            }
        }
    }
}
