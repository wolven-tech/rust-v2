//! The sidebar of shadcn's `sidebar-12` block.

use dioxus::prelude::*;

use super::super::sidebar_07::NavUser;
use super::super::sidebar_07::nav_data::{User, demo_user};
use super::{CalendarList, Calendars, DatePicker, demo_calendars};
use crate::components::sidebar::{
    Sidebar, SidebarContent, SidebarFooter, SidebarHeader, SidebarMenu, SidebarMenuButton,
    SidebarMenuItem, SidebarRail, SidebarSeparator,
};
use crate::icons::PlusIcon;

/// The calendar sidebar: the user, the month picker and the calendar lists.
#[component]
pub fn AppSidebar(
    #[props(default = demo_user())] user: User,
    #[props(default = demo_calendars())] calendars: Vec<CalendarList>,
) -> Element {
    rsx! {
        Sidebar {
            SidebarHeader { class: "sh:h-16 sh:border-b sh:border-sidebar-border", NavUser { user } }
            SidebarContent {
                DatePicker {}
                SidebarSeparator { class: "sh:mx-0" }
                Calendars { calendars }
            }
            SidebarFooter {
                SidebarMenu {
                    SidebarMenuItem {
                        SidebarMenuButton { PlusIcon {} span { "New Calendar" } }
                    }
                }
            }
            SidebarRail {}
        }
    }
}
