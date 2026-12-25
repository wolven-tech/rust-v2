//! The sidebar of shadcn's `sidebar-07` block.

use dioxus::prelude::*;

use super::nav_data::{
    NavSection, Project, Team, User, demo_projects, demo_sections, demo_teams, demo_user,
};
use super::{NavMain, NavProjects, NavUser, TeamSwitcher};
use crate::components::sidebar::{
    Sidebar, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarHeader, SidebarRail,
};

/// The app sidebar: team switcher, sections, projects and the user menu;
/// collapses to icons.
#[component]
pub fn AppSidebar(
    #[props(default = demo_teams())] teams: Vec<Team>,
    #[props(default = demo_sections())] sections: Vec<NavSection>,
    #[props(default = demo_projects())] projects: Vec<Project>,
    #[props(default = demo_user())] user: User,
) -> Element {
    rsx! {
        Sidebar { collapsible: SidebarCollapsible::Icon,
            SidebarHeader { TeamSwitcher { teams } }
            SidebarContent {
                NavMain { items: sections }
                NavProjects { projects }
            }
            SidebarFooter { NavUser { user } }
            SidebarRail {}
        }
    }
}
