//! shadcn's `sidebar-03` block.

use dioxus::prelude::*;

pub mod app_sidebar;

pub use app_sidebar::AppSidebar;

use super::docs::DocsHeader;
use super::sidebar_01::PlaceholderGrid;
use crate::components::sidebar::{SidebarInset, SidebarProvider};

/// A docs layout with sub-menus under each section.
#[component]
pub fn Sidebar03() -> Element {
    rsx! {
        SidebarProvider {
            AppSidebar {}
            SidebarInset {
                DocsHeader {  }
                PlaceholderGrid {}
            }
        }
    }
}
