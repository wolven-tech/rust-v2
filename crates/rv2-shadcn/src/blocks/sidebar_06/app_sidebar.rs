//! The sidebar of shadcn's `sidebar-06` block.

use dioxus::prelude::*;

use super::super::docs::{DocsBrand, docs_with_community};
use super::super::sidebar_01::DocsGroup;
use super::{NavMain, SidebarOptInForm};
use crate::components::sidebar::{
    Sidebar, SidebarContent, SidebarFooter, SidebarHeader, SidebarRail,
};

/// The docs sidebar with dropdown sections and a newsletter footer.
#[component]
pub fn AppSidebar(#[props(default = docs_with_community())] groups: Vec<DocsGroup>) -> Element {
    rsx! {
        Sidebar {
            SidebarHeader { DocsBrand {} }
            SidebarContent { NavMain { items: groups } }
            SidebarFooter {
                div { class: "sh:p-1", SidebarOptInForm {} }
            }
            SidebarRail {}
        }
    }
}
