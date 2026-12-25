//! The sidebar of shadcn's `sidebar-10` block.

use dioxus::prelude::*;

use super::super::sidebar_07::TeamSwitcher;
use super::super::sidebar_07::nav_data::{Team, demo_teams};
use super::notes_data::{Page, Workspace, demo_favorites, demo_workspaces};
use super::{NavFavorites, NavWorkspaces};
use crate::components::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarGroupContent, SidebarHeader, SidebarMenu,
    SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarRail,
};
use crate::icons::{
    BlocksIcon, CalendarIcon, HomeIcon, InboxIcon, MessageCircleQuestionIcon, SearchIcon,
    Settings2Icon, SparklesIcon, Trash2Icon,
};

/// The notes sidebar: team switcher and main links, favourites, workspaces
/// and the secondary links.
#[component]
pub fn AppSidebar(
    #[props(default = demo_teams())] teams: Vec<Team>,
    #[props(default = demo_favorites())] favorites: Vec<Page>,
    #[props(default = demo_workspaces())] workspaces: Vec<Workspace>,
) -> Element {
    rsx! {
        Sidebar { class: "sh:border-r-0",
            SidebarHeader {
                TeamSwitcher { teams }
                SidebarMenu {
                    SidebarMenuItem { SidebarMenuButton { href: "#", SearchIcon {} span { "Search" } } }
                    SidebarMenuItem { SidebarMenuButton { href: "#", SparklesIcon {} span { "Ask AI" } } }
                    SidebarMenuItem { SidebarMenuButton { href: "#", is_active: true, HomeIcon {} span { "Home" } } }
                    SidebarMenuItem {
                        SidebarMenuButton { href: "#", InboxIcon {} span { "Inbox" } }
                        SidebarMenuBadge { "10" }
                    }
                }
            }
            SidebarContent {
                NavFavorites { favorites }
                NavWorkspaces { workspaces }
                SidebarGroup { class: "sh:mt-auto",
                    SidebarGroupContent {
                        SidebarMenu {
                            SidebarMenuItem { SidebarMenuButton { href: "#", CalendarIcon {} span { "Calendar" } } }
                            SidebarMenuItem { SidebarMenuButton { href: "#", Settings2Icon {} span { "Settings" } } }
                            SidebarMenuItem { SidebarMenuButton { href: "#", BlocksIcon {} span { "Templates" } } }
                            SidebarMenuItem { SidebarMenuButton { href: "#", Trash2Icon {} span { "Trash" } } }
                            SidebarMenuItem { SidebarMenuButton { href: "#", MessageCircleQuestionIcon {} span { "Help" } } }
                        }
                    }
                }
            }
            SidebarRail {}
        }
    }
}
