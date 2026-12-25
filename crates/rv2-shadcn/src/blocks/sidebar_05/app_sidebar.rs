//! The sidebar of shadcn's `sidebar-05` block.

use dioxus::prelude::*;

use super::super::docs::{DocsBrand, docs_with_community};
use super::super::sidebar_01::{DocsGroup, SearchForm};
use crate::components::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarHeader, SidebarMenu, SidebarMenuButton,
    SidebarMenuItem, SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem, SidebarRail,
};
use crate::icons::{MinusIcon, PlusIcon};

/// A docs sidebar with collapsible sub-menus, the second open.
#[component]
pub fn AppSidebar(#[props(default = docs_with_community())] groups: Vec<DocsGroup>) -> Element {
    rsx! {
        Sidebar {
            SidebarHeader {
                DocsBrand {}
                SearchForm {}
            }
            SidebarContent {
                SidebarGroup {
                    SidebarMenu {
                        for (index , section) in groups.into_iter().enumerate() {
                            Collapsible { key: "{section.title}", default_open: index == 1, class: "sh:group/collapsible",
                                SidebarMenuItem {
                                    CollapsibleTrigger { as_child: true,
                                        SidebarMenuButton {
                                            "{section.title} "
                                            PlusIcon { class: "sh:ml-auto sh:group-data-[state=open]/collapsible:hidden" }
                                            MinusIcon { class: "sh:ml-auto sh:group-data-[state=closed]/collapsible:hidden" }
                                        }
                                    }
                                    if !section.items.is_empty() {
                                        CollapsibleContent {
                                            SidebarMenuSub {
                                                for link in section.items {
                                                    SidebarMenuSubItem { key: "{link.title}",
                                                        SidebarMenuSubButton { href: link.url, is_active: link.is_active, "{link.title}" }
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
            SidebarRail {}
        }
    }
}
