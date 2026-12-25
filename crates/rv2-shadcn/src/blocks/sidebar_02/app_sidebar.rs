//! The sidebar of shadcn's `sidebar-02` block.

use dioxus::prelude::*;

use super::super::docs::docs_with_community;
use super::super::sidebar_01::{DocsGroup, SearchForm, VersionSwitcher};
use crate::components::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarGroupContent, SidebarGroupLabel, SidebarHeader,
    SidebarMenu, SidebarMenuButton, SidebarMenuItem, SidebarRail,
};
use crate::icons::ChevronRightIcon;

/// A docs sidebar whose groups collapse under their labels.
#[component]
pub fn AppSidebar(#[props(default = docs_with_community())] groups: Vec<DocsGroup>) -> Element {
    let versions = vec![
        "1.0.1".to_string(),
        "1.1.0-alpha".to_string(),
        "2.0.0-beta1".to_string(),
    ];
    rsx! {
        Sidebar {
            SidebarHeader {
                VersionSwitcher { versions, default_version: "1.0.1" }
                SearchForm {}
            }
            SidebarContent { class: "sh:gap-0",
                for section in groups {
                    Collapsible { key: "{section.title}", default_open: true, class: "sh:group/collapsible",
                        SidebarGroup {
                            SidebarGroupLabel { class: "sh:group/label sh:text-sm sh:text-sidebar-foreground sh:hover:bg-sidebar-accent sh:hover:text-sidebar-accent-foreground",
                                CollapsibleTrigger { class: "sh:flex sh:w-full sh:items-center",
                                    "{section.title} "
                                    ChevronRightIcon { class: "sh:ml-auto sh:transition-transform sh:group-data-[state=open]/collapsible:rotate-90" }
                                }
                            }
                            CollapsibleContent {
                                SidebarGroupContent {
                                    SidebarMenu {
                                        for link in section.items {
                                            SidebarMenuItem { key: "{link.title}",
                                                SidebarMenuButton { href: link.url, is_active: link.is_active, "{link.title}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            SidebarRail {}
        }
    }
}
