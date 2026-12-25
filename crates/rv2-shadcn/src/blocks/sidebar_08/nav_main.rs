//! The sections of shadcn's `sidebar-08` block: links whose sub-menus open
//! from a chevron action.

use dioxus::prelude::*;

use super::super::sidebar_07::nav_data::{NavIconView, NavSection};
use crate::components::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::sidebar::{
    SidebarGroup, SidebarGroupLabel, SidebarMenu, SidebarMenuAction, SidebarMenuButton,
    SidebarMenuItem, SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem,
};
use crate::icons::ChevronRightIcon;

/// The "Platform" group: section links with a chevron that opens their pages.
#[component]
pub fn NavMain(items: Vec<NavSection>) -> Element {
    rsx! {
        SidebarGroup {
            SidebarGroupLabel { "Platform" }
            SidebarMenu {
                for section in items {
                    Collapsible { key: "{section.title}", default_open: section.is_active,
                        SidebarMenuItem {
                            SidebarMenuButton { href: section.url, tooltip: section.title.clone(),
                                NavIconView { icon: section.icon }
                                span { "{section.title}" }
                            }
                            if !section.items.is_empty() {
                                CollapsibleTrigger { as_child: true,
                                    SidebarMenuAction { class: "sh:data-[state=open]:rotate-90",
                                        ChevronRightIcon {}
                                        span { class: "sh:sr-only", "Toggle" }
                                    }
                                }
                                CollapsibleContent {
                                    SidebarMenuSub {
                                        for link in section.items {
                                            SidebarMenuSubItem { key: "{link.title}",
                                                SidebarMenuSubButton { href: link.url, span { "{link.title}" } }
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
