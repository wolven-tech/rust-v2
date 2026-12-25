//! shadcn's `sidebar-05` block.

use dioxus::prelude::*;

pub mod app_sidebar;

pub use app_sidebar::AppSidebar;

use super::docs::DocsHeader;
use super::sidebar_01::PlaceholderGrid;
use crate::components::sidebar::{SidebarInset, SidebarProvider};

/// A docs layout with collapsible sub-menus and search.
#[component]
pub fn Sidebar05() -> Element {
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
