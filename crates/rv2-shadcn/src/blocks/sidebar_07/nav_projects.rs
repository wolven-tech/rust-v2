//! The projects group of shadcn's `sidebar-07` block.

use dioxus::prelude::*;

use super::nav_data::{NavIconView, Project};
use crate::components::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator,
    DropdownMenuTrigger, Side,
};
use crate::components::sidebar::{
    SidebarGroup, SidebarGroupLabel, SidebarMenu, SidebarMenuAction, SidebarMenuButton,
    SidebarMenuItem, use_sidebar,
};
use crate::icons::{FolderIcon, ForwardIcon, MoreHorizontalIcon, Trash2Icon};

/// Project shortcuts, each with a hover menu of actions.
#[component]
pub fn NavProjects(projects: Vec<Project>) -> Element {
    let sidebar = use_sidebar();
    let (side, align) = if sidebar.is_mobile() {
        (Side::Bottom, Align::End)
    } else {
        (Side::Right, Align::Start)
    };
    rsx! {
        SidebarGroup { class: "sh:group-data-[collapsible=icon]:hidden",
            SidebarGroupLabel { "Projects" }
            SidebarMenu {
                for project in projects {
                    SidebarMenuItem { key: "{project.name}",
                        SidebarMenuButton { href: project.url,
                            NavIconView { icon: project.icon }
                            span { "{project.name}" }
                        }
                        DropdownMenu {
                            DropdownMenuTrigger { as_child: true,
                                SidebarMenuAction { show_on_hover: true,
                                    MoreHorizontalIcon {}
                                    span { class: "sh:sr-only", "More" }
                                }
                            }
                            DropdownMenuContent { class: "sh:w-48 sh:rounded-lg", side, align,
                                DropdownMenuItem { FolderIcon { class: "sh:text-muted-foreground" } span { "View Project" } }
                                DropdownMenuItem { ForwardIcon { class: "sh:text-muted-foreground" } span { "Share Project" } }
                                DropdownMenuSeparator {}
                                DropdownMenuItem { Trash2Icon { class: "sh:text-muted-foreground" } span { "Delete Project" } }
                            }
                        }
                    }
                }
                SidebarMenuItem {
                    SidebarMenuButton { class: "sh:text-sidebar-foreground/70",
                        MoreHorizontalIcon { class: "sh:text-sidebar-foreground/70" }
                        span { "More" }
                    }
                }
            }
        }
    }
}
