//! The right sidebar of shadcn's `sidebar-15` block.

use dioxus::prelude::*;

use super::super::sidebar_07::NavUser;
use super::super::sidebar_07::nav_data::{User, demo_user};
use super::super::sidebar_12::{CalendarList, Calendars, DatePicker, demo_calendars};
use crate::components::sidebar::{
    Sidebar, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarHeader, SidebarMenu,
    SidebarMenuButton, SidebarMenuItem, SidebarSeparator,
};
use crate::icons::PlusIcon;

/// A fixed calendar sidebar on wide screens: the user, a month picker and
/// the calendar lists.
#[component]
pub fn SidebarRight(
    #[props(default = demo_user())] user: User,
    #[props(default = demo_calendars())] calendars: Vec<CalendarList>,
) -> Element {
    rsx! {
        Sidebar { collapsible: SidebarCollapsible::None, class: "sh:sticky sh:top-0 sh:hidden sh:h-svh sh:border-l sh:lg:flex",
            SidebarHeader { class: "sh:h-16 sh:border-b sh:border-sidebar-border", NavUser { user } }
            SidebarContent {
                DatePicker {}
                SidebarSeparator { class: "sh:mx-0" }
                Calendars { calendars }
            }
            SidebarFooter {
                SidebarMenu {
                    SidebarMenuItem { SidebarMenuButton { PlusIcon {} span { "New Calendar" } } }
                }
            }
        }
    }
}
