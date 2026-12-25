//! The file explorer of shadcn's `sidebar-11` block.

use dioxus::prelude::*;

use crate::components::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarGroupContent, SidebarGroupLabel, SidebarMenu,
    SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarMenuSub, SidebarRail,
};
use crate::icons::{ChevronRightIcon, FileIcon, FolderIcon};

/// A changed file and its git state letter.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub file: String,
    pub state: String,
}

/// A file, or a folder of nodes.
#[derive(Clone, Debug, PartialEq)]
pub enum FileNode {
    File(String),
    Folder(String, Vec<FileNode>),
}

fn file(name: &str) -> FileNode {
    FileNode::File(name.to_string())
}

fn folder(name: &str, items: Vec<FileNode>) -> FileNode {
    FileNode::Folder(name.to_string(), items)
}

pub fn demo_changes() -> Vec<Change> {
    [
        ("README.md", "M"),
        ("api/hello/route.ts", "U"),
        ("app/layout.tsx", "M"),
    ]
    .into_iter()
    .map(|(file, state)| Change {
        file: file.into(),
        state: state.into(),
    })
    .collect()
}

pub fn demo_tree() -> Vec<FileNode> {
    vec![
        folder(
            "app",
            vec![
                folder("api", vec![folder("hello", vec![file("route.ts")])]),
                file("page.tsx"),
                file("layout.tsx"),
                folder("blog", vec![file("page.tsx")]),
            ],
        ),
        folder(
            "components",
            vec![
                folder("ui", vec![file("button.tsx"), file("card.tsx")]),
                file("header.tsx"),
                file("footer.tsx"),
            ],
        ),
        folder("lib", vec![file("util.ts")]),
        folder("public", vec![file("favicon.ico"), file("vercel.svg")]),
        file(".eslintrc.json"),
        file(".gitignore"),
        file("next.config.js"),
        file("tailwind.config.js"),
        file("package.json"),
        file("README.md"),
    ]
}

/// One node of the file tree; folders open and close.
#[component]
pub fn Tree(
    node: FileNode,
    #[props(default = "button.tsx".to_string())] active: String,
) -> Element {
    match node {
        FileNode::File(name) => rsx! {
            SidebarMenuButton { is_active: name == active, class: "sh:data-[active=true]:bg-transparent",
                FileIcon {}
                "{name}"
            }
        },
        FileNode::Folder(name, items) => rsx! {
            SidebarMenuItem {
                Collapsible {
                    default_open: name == "components" || name == "ui",
                    class: "sh:group/collapsible sh:[&[data-state=open]_[data-slot=collapsible-trigger]>button>svg:first-child]:rotate-90",
                    CollapsibleTrigger { as_child: true,
                        SidebarMenuButton {
                            ChevronRightIcon { class: "sh:transition-transform" }
                            FolderIcon {}
                            "{name}"
                        }
                    }
                    CollapsibleContent {
                        SidebarMenuSub {
                            for (index , item) in items.into_iter().enumerate() {
                                Tree { key: "{index}", node: item, active: active.clone() }
                            }
                        }
                    }
                }
            }
        },
    }
}

/// The explorer: pending changes above the project's file tree.
#[component]
pub fn AppSidebar(
    #[props(default = demo_changes())] changes: Vec<Change>,
    #[props(default = demo_tree())] tree: Vec<FileNode>,
) -> Element {
    rsx! {
        Sidebar {
            SidebarContent {
                SidebarGroup {
                    SidebarGroupLabel { "Changes" }
                    SidebarGroupContent {
                        SidebarMenu {
                            for (index , change) in changes.into_iter().enumerate() {
                                SidebarMenuItem { key: "{index}",
                                    SidebarMenuButton { FileIcon {} "{change.file}" }
                                    SidebarMenuBadge { "{change.state}" }
                                }
                            }
                        }
                    }
                }
                SidebarGroup {
                    SidebarGroupLabel { "Files" }
                    SidebarGroupContent {
                        SidebarMenu {
                            for (index , node) in tree.into_iter().enumerate() {
                                Tree { key: "{index}", node }
                            }
                        }
                    }
                }
            }
            SidebarRail {}
        }
    }
}
