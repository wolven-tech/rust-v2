//! The left sidebar of shadcn's `sidebar-15` block: sidebar-10's notes sidebar.

use dioxus::prelude::*;

use super::super::sidebar_10::AppSidebar;

/// The notes navigation, as in sidebar-10.
#[component]
pub fn SidebarLeft() -> Element {
    rsx! { AppSidebar {} }
}
