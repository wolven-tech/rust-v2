//! The favourites group of shadcn's `sidebar-10` block.

use dioxus::prelude::*;

use super::notes_data::Page;
use crate::components::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator,
    DropdownMenuTrigger, Side,
};
use crate::components::sidebar::{
    SidebarGroup, SidebarGroupLabel, SidebarMenu, SidebarMenuAction, SidebarMenuButton,
    SidebarMenuItem, use_sidebar,
};
use crate::icons::{ArrowUpRightIcon, LinkIcon, MoreHorizontalIcon, StarOffIcon, Trash2Icon};

/// Favourite pages, each with a hover menu.
#[component]
pub fn NavFavorites(favorites: Vec<Page>) -> Element {
    let sidebar = use_sidebar();
    let (side, align) = if sidebar.is_mobile() {
        (Side::Bottom, Align::End)
    } else {
        (Side::Right, Align::Start)
    };
    rsx! {
        SidebarGroup { class: "sh:group-data-[collapsible=icon]:hidden",
            SidebarGroupLabel { "Favorites" }
            SidebarMenu {
                for page in favorites {
                    SidebarMenuItem { key: "{page.name}",
                        SidebarMenuButton { href: page.url, title: page.name.clone(),
                            span { "{page.emoji}" }
                            span { "{page.name}" }
                        }
                        DropdownMenu {
                            DropdownMenuTrigger { as_child: true,
                                SidebarMenuAction { show_on_hover: true, MoreHorizontalIcon {} span { class: "sh:sr-only", "More" } }
                            }
                            DropdownMenuContent { class: "sh:w-56 sh:rounded-lg", side, align,
                                DropdownMenuItem { StarOffIcon { class: "sh:text-muted-foreground" } span { "Remove from Favorites" } }
                                DropdownMenuSeparator {}
                                DropdownMenuItem { LinkIcon { class: "sh:text-muted-foreground" } span { "Copy Link" } }
                                DropdownMenuItem { ArrowUpRightIcon { class: "sh:text-muted-foreground" } span { "Open in New Tab" } }
                                DropdownMenuSeparator {}
                                DropdownMenuItem { Trash2Icon { class: "sh:text-muted-foreground" } span { "Delete" } }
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
