//! The workspaces group of shadcn's `sidebar-10` block.

use dioxus::prelude::*;

use super::notes_data::Workspace;
use crate::components::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::sidebar::{
    SidebarGroup, SidebarGroupContent, SidebarGroupLabel, SidebarMenu, SidebarMenuAction,
    SidebarMenuButton, SidebarMenuItem, SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem,
};
use crate::icons::{ChevronRightIcon, MoreHorizontalIcon, PlusIcon};

/// Workspaces whose pages open under a chevron action.
#[component]
pub fn NavWorkspaces(workspaces: Vec<Workspace>) -> Element {
    rsx! {
        SidebarGroup {
            SidebarGroupLabel { "Workspaces" }
            SidebarGroupContent {
                SidebarMenu {
                    for workspace in workspaces {
                        Collapsible { key: "{workspace.name}",
                            SidebarMenuItem {
                                SidebarMenuButton { href: "#",
                                    span { "{workspace.emoji}" }
                                    span { "{workspace.name}" }
                                }
                                CollapsibleTrigger { as_child: true,
                                    SidebarMenuAction { show_on_hover: true, class: "sh:left-2 sh:bg-sidebar-accent sh:text-sidebar-accent-foreground sh:data-[state=open]:rotate-90",
                                        ChevronRightIcon {}
                                    }
                                }
                                SidebarMenuAction { show_on_hover: true, PlusIcon {} }
                                CollapsibleContent {
                                    SidebarMenuSub {
                                        for page in workspace.pages {
                                            SidebarMenuSubItem { key: "{page.name}",
                                                SidebarMenuSubButton { href: page.url,
                                                    span { "{page.emoji}" }
                                                    span { "{page.name}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton { class: "sh:text-sidebar-foreground/70", MoreHorizontalIcon {} span { "More" } }
                    }
                }
            }
        }
    }
}
