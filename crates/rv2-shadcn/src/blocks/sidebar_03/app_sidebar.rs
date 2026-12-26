//! The sidebar of shadcn's `sidebar-03` block.

use dioxus::prelude::*;

use super::super::docs::{DocsBrand, docs_with_community};
use super::super::sidebar_01::DocsGroup;
use crate::components::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarHeader, SidebarMenu, SidebarMenuButton,
    SidebarMenuItem, SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem, SidebarRail,
    SidebarVariant,
};

/// A docs sidebar with each section's pages as a sub-menu.
#[component]
pub fn AppSidebar(#[props(default = docs_with_community())] groups: Vec<DocsGroup>) -> Element {
    rsx! {
        Sidebar { variant: SidebarVariant::Sidebar,
            SidebarHeader { DocsBrand {} }
            SidebarContent {
                SidebarGroup {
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
            SidebarRail {}
        }
    }
}
