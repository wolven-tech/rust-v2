//! The sidebar of shadcn's `sidebar-16` block: sidebar-08's, under the header.

use dioxus::prelude::*;

use super::super::sidebar_07::nav_data::{
    NavSection, Project, User, demo_projects, demo_sections, demo_user,
};
use super::super::sidebar_08::nav_secondary::demo_secondary;
use super::super::sidebar_08::{NavMain, NavProjects, NavSecondary, NavUser, SecondaryLink};
use crate::components::sidebar::{
    Sidebar, SidebarContent, SidebarFooter, SidebarHeader, SidebarMenu, SidebarMenuButton,
    SidebarMenuButtonSize, SidebarMenuItem,
};
use crate::icons::CommandIcon;

/// The app sidebar placed below the site header.
#[component]
pub fn AppSidebar(
    #[props(default = demo_sections())] sections: Vec<NavSection>,
    #[props(default = demo_projects())] projects: Vec<Project>,
    #[props(default = demo_secondary())] secondary: Vec<SecondaryLink>,
    #[props(default = demo_user())] user: User,
) -> Element {
    rsx! {
        Sidebar { class: "sh:top-(--sh-header-height) sh:h-[calc(100svh-var(--sh-header-height))]!",
            SidebarHeader {
                SidebarMenu {
                    SidebarMenuItem {
                        SidebarMenuButton { size: SidebarMenuButtonSize::Lg, href: "#",
                            div { class: "sh:flex sh:aspect-square sh:size-8 sh:items-center sh:justify-center sh:rounded-lg sh:bg-sidebar-primary sh:text-sidebar-primary-foreground",
                                CommandIcon { class: "sh:size-4" }
                            }
                            div { class: "sh:grid sh:flex-1 sh:text-left sh:text-sm sh:leading-tight",
                                span { class: "sh:truncate sh:font-medium", "Acme Inc" }
                                span { class: "sh:truncate sh:text-xs", "Enterprise" }
                            }
                        }
                    }
                }
            }
            SidebarContent {
                NavMain { items: sections }
                NavProjects { projects }
                NavSecondary { items: secondary, class: "sh:mt-auto" }
            }
            SidebarFooter { NavUser { user } }
        }
    }
}
