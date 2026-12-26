//! shadcn's `sidebar-09` block: a mail client with an icon rail of folders
//! beside a list of messages, both inside one collapsible sidebar.
//!
//! Port losses: the original shuffles the messages at random on each folder
//! change; here each folder shows a fixed rotation of the list.

use dioxus::prelude::*;

pub mod app_sidebar;

pub use app_sidebar::{AppSidebar, Mail, demo_mails};

use crate::components::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::separator::{Orientation, Separator};
use crate::components::sidebar::{SidebarInset, SidebarProvider, SidebarTrigger};

/// A mail layout: folders, the message list and the reading pane.
#[component]
pub fn Sidebar09() -> Element {
    rsx! {
        SidebarProvider { style: "--sh-sidebar-width: 350px;",
            AppSidebar {}
            SidebarInset {
                header { class: "sh:sticky sh:top-0 sh:flex sh:shrink-0 sh:items-center sh:gap-2 sh:border-b sh:bg-background sh:p-4",
                    SidebarTrigger { class: "sh:-ml-1" }
                    Separator { orientation: Orientation::Vertical, class: "sh:mr-2 sh:data-[orientation=vertical]:h-4" }
                    Breadcrumb {
                        BreadcrumbList {
                            BreadcrumbItem { class: "sh:hidden sh:md:block", BreadcrumbLink { href: "#", "All Inboxes" } }
                            BreadcrumbSeparator { class: "sh:hidden sh:md:block" }
                            BreadcrumbItem { BreadcrumbPage { "Inbox" } }
                        }
                    }
                }
                div { class: "sh:flex sh:flex-1 sh:flex-col sh:gap-4 sh:p-4",
                    for index in 0..24 {
                        div { key: "{index}", class: "sh:aspect-video sh:h-12 sh:w-full sh:rounded-lg sh:bg-muted/50" }
                    }
                }
            }
        }
    }
}
