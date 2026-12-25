//! The table-of-contents sidebar of shadcn's `sidebar-14` block.

use dioxus::prelude::*;

use super::super::docs::docs_with_community;
use super::super::sidebar_01::DocsGroup;
use crate::components::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarMenu, SidebarMenuButton,
    SidebarMenuItem, SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem, SidebarSide,
};

/// A right-hand sidebar listing the page's sections and their pages.
#[component]
pub fn AppSidebar(#[props(default = docs_with_community())] groups: Vec<DocsGroup>) -> Element {
    rsx! {
        Sidebar { side: SidebarSide::Right,
            SidebarContent {
                SidebarGroup {
                    SidebarGroupLabel { "Table of Contents" }
                    SidebarMenu {
                        for section in groups {
                            SidebarMenuItem { key: "{section.title}",
                                SidebarMenuButton { href: section.url, class: "sh:font-medium", "{section.title}" }
                                if !section.items.is_empty() {
                                    SidebarMenuSub {
                                        for link in section.items {
                                            SidebarMenuSubItem { key: "{link.title}",
                                                SidebarMenuSubButton { href: link.url, is_active: link.is_active, "{link.title}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
