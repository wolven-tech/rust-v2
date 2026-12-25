//! shadcn's `sidebar-15` block: the notes sidebar on the left and the
//! calendar sidebar on the right of one page.

use dioxus::prelude::*;

pub mod sidebar_left;
pub mod sidebar_right;

pub use sidebar_left::SidebarLeft;
pub use sidebar_right::SidebarRight;

use crate::components::breadcrumb::{Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage};
use crate::components::separator::{Orientation, Separator};
use crate::components::sidebar::{SidebarInset, SidebarProvider, SidebarTrigger};

/// A page between a navigation sidebar and a calendar sidebar.
#[component]
pub fn Sidebar15() -> Element {
    rsx! {
        SidebarProvider {
            SidebarLeft {}
            SidebarInset {
                header { class: "sh:sticky sh:top-0 sh:flex sh:h-14 sh:shrink-0 sh:items-center sh:gap-2 sh:bg-background",
                    div { class: "sh:flex sh:flex-1 sh:items-center sh:gap-2 sh:px-3",
                        SidebarTrigger {}
                        Separator { orientation: Orientation::Vertical, class: "sh:mr-2 sh:data-[orientation=vertical]:h-4" }
                        Breadcrumb {
                            BreadcrumbList {
                                BreadcrumbItem { BreadcrumbPage { class: "sh:line-clamp-1", "Project Management & Task Tracking" } }
                            }
                        }
                    }
                }
                div { class: "sh:flex sh:flex-1 sh:flex-col sh:gap-4 sh:p-4",
                    div { class: "sh:mx-auto sh:h-24 sh:w-full sh:max-w-3xl sh:rounded-xl sh:bg-muted/50" }
                    div { class: "sh:mx-auto sh:h-[100vh] sh:w-full sh:max-w-3xl sh:rounded-xl sh:bg-muted/50" }
                }
            }
            SidebarRight {}
        }
    }
}
