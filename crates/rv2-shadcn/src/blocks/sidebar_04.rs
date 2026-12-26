//! shadcn's `sidebar-04` block.

use dioxus::prelude::*;

pub mod app_sidebar;

pub use app_sidebar::AppSidebar;

use super::docs::DocsHeader;
use super::sidebar_01::PlaceholderGrid;
use crate::components::sidebar::{SidebarInset, SidebarProvider};

/// A docs layout with a floating sidebar and sub-menus.
#[component]
pub fn Sidebar04() -> Element {
    rsx! {
        SidebarProvider { style: "--sh-sidebar-width: 19rem;",
            AppSidebar {}
            SidebarInset {
                DocsHeader { class: "sh:border-b-0" }
                PlaceholderGrid {}
            }
        }
    }
}
