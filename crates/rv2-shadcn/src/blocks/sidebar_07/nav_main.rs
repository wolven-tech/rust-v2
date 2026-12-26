//! The collapsible sections of shadcn's `sidebar-07` block.

use dioxus::prelude::*;

use super::nav_data::{NavIconView, NavSection};
use crate::components::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::sidebar::{
    SidebarGroup, SidebarGroupLabel, SidebarMenu, SidebarMenuButton, SidebarMenuItem,
    SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem,
};
use crate::icons::ChevronRightIcon;

/// The "Platform" group: one collapsible entry per section.
#[component]
pub fn NavMain(items: Vec<NavSection>) -> Element {
    rsx! {
        SidebarGroup {
            SidebarGroupLabel { "Platform" }
            SidebarMenu {
                for section in items {
                    Collapsible { key: "{section.title}", default_open: section.is_active, class: "sh:group/collapsible",
                        SidebarMenuItem {
                            CollapsibleTrigger { as_child: true,
                                SidebarMenuButton { tooltip: section.title.clone(),
                                    NavIconView { icon: section.icon }
                                    span { "{section.title}" }
                                    ChevronRightIcon { class: "sh:ml-auto sh:transition-transform sh:duration-200 sh:group-data-[state=open]/collapsible:rotate-90" }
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
