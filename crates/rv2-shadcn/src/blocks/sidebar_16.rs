//! shadcn's `sidebar-16` block: a sticky site header above an inset
//! sidebar.

use dioxus::prelude::*;

pub mod app_sidebar;
pub mod site_header;

pub use app_sidebar::AppSidebar;
pub use site_header::SiteHeader;

use super::sidebar_01::PlaceholderGrid;
use crate::components::sidebar::{SidebarInset, SidebarProvider};

/// An app shell whose header spans the page above the sidebar.
#[component]
pub fn Sidebar16() -> Element {
    rsx! {
        div { class: "sh:[--sh-header-height:calc(var(--sh-spacing)*14)]",
            SidebarProvider { class: "sh:flex sh:flex-col",
                SiteHeader {}
                div { class: "sh:flex sh:flex-1",
                    AppSidebar {}
                    SidebarInset { PlaceholderGrid {} }
                }
            }
        }
    }
}
