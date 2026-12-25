//! The sidebar of shadcn's `sidebar-01` block, with its demo data.

use dioxus::prelude::*;

use super::{SearchForm, VersionSwitcher};
use crate::components::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarGroupContent, SidebarGroupLabel, SidebarHeader,
    SidebarMenu, SidebarMenuButton, SidebarMenuItem, SidebarRail,
};

/// One link of a docs group.
#[derive(Clone, Debug, PartialEq)]
pub struct DocsLink {
    pub title: String,
    pub url: String,
    pub is_active: bool,
}

/// A titled group of docs links.
#[derive(Clone, Debug, PartialEq)]
pub struct DocsGroup {
    pub title: String,
    pub url: String,
    pub items: Vec<DocsLink>,
}

fn group(title: &str, items: &[&str], active: Option<&str>) -> DocsGroup {
    DocsGroup {
        title: title.to_string(),
        url: "#".to_string(),
        items: items
            .iter()
            .map(|item| DocsLink {
                title: item.to_string(),
                url: "#".to_string(),
                is_active: Some(*item) == active,
            })
            .collect(),
    }
}

/// The block's sample navigation.
pub fn docs_demo() -> Vec<DocsGroup> {
    vec![
        group(
            "Getting Started",
            &["Installation", "Project Structure"],
            None,
        ),
        group(
            "Build Your Application",
            &[
                "Routing",
                "Data Fetching",
                "Rendering",
                "Caching",
                "Styling",
                "Optimizing",
                "Configuring",
                "Testing",
                "Authentication",
                "Deploying",
                "Upgrading",
                "Examples",
            ],
            Some("Data Fetching"),
        ),
        group(
            "API Reference",
            &[
                "Components",
                "File Conventions",
                "Functions",
                "next.config.js Options",
                "CLI",
                "Edge Runtime",
            ],
            None,
        ),
        group(
            "Architecture",
            &[
                "Accessibility",
                "Fast Refresh",
                "Next.js Compiler",
                "Supported Browsers",
                "Turbopack",
            ],
            None,
        ),
    ]
}

/// The docs sidebar: version switcher, search and one group per section.
#[component]
pub fn AppSidebar(
    #[props(default = docs_demo())] groups: Vec<DocsGroup>,
    #[props(default = vec!["1.0.1".to_string(), "1.1.0-alpha".to_string(), "2.0.0-beta1".to_string()])]
    versions: Vec<String>,
) -> Element {
    let default_version = versions.first().cloned().unwrap_or_default();
    rsx! {
        Sidebar {
            SidebarHeader {
                VersionSwitcher { versions, default_version }
                SearchForm {}
            }
            SidebarContent {
                for section in groups {
                    SidebarGroup { key: "{section.title}",
                        SidebarGroupLabel { "{section.title}" }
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
            SidebarRail {}
        }
    }
}
