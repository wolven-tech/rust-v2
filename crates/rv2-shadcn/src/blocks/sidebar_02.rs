//! shadcn's `sidebar-02` block.

use dioxus::prelude::*;

pub mod app_sidebar;

pub use app_sidebar::AppSidebar;

use super::docs::DocsHeader;
use crate::components::sidebar::{SidebarInset, SidebarProvider};

/// A docs layout whose sidebar groups collapse under their labels.
#[component]
pub fn Sidebar02() -> Element {
    rsx! {
        SidebarProvider {
            AppSidebar {}
            SidebarInset {
                DocsHeader { class: "sh:sticky sh:top-0 sh:bg-background" }
                div { class: "sh:flex sh:flex-1 sh:flex-col sh:gap-4 sh:p-4",
                    for index in 0..24 {
                        div { key: "{index}", class: "sh:aspect-video sh:h-12 sh:w-full sh:rounded-lg sh:bg-muted/50" }
                    }
                }
            }
        }
    }
}
