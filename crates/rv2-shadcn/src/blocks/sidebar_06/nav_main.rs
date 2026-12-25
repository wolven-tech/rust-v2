//! The section menus of shadcn's `sidebar-06` block.

use dioxus::prelude::*;

use super::super::sidebar_01::DocsGroup;
use crate::components::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger, Side,
};
use crate::components::sidebar::{
    SidebarGroup, SidebarMenu, SidebarMenuButton, SidebarMenuItem, use_sidebar,
};
use crate::icons::MoreHorizontalIcon;

/// One sidebar entry per section, each opening its pages as a dropdown.
#[component]
pub fn NavMain(items: Vec<DocsGroup>) -> Element {
    let sidebar = use_sidebar();
    let (side, align) = if sidebar.is_mobile() {
        (Side::Bottom, Align::End)
    } else {
        (Side::Right, Align::Start)
    };
    rsx! {
        SidebarGroup {
            SidebarMenu {
                for section in items {
                    DropdownMenu { key: "{section.title}",
                        SidebarMenuItem {
                            DropdownMenuTrigger { as_child: true,
                                SidebarMenuButton { class: "sh:data-[state=open]:bg-sidebar-accent sh:data-[state=open]:text-sidebar-accent-foreground",
                                    "{section.title} "
                                    MoreHorizontalIcon { class: "sh:ml-auto" }
                                }
                            }
                            if !section.items.is_empty() {
                                DropdownMenuContent { side, align, class: "sh:min-w-56 sh:rounded-lg",
                                    for link in section.items {
                                        DropdownMenuItem { key: "{link.title}", text_value: link.title.clone(),
                                            a { href: link.url, "{link.title}" }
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
