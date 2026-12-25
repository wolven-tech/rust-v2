//! shadcn's `sidebar-12` block: a calendar app sidebar with a month picker
//! and collapsible calendar lists.

use dioxus::prelude::*;

pub mod app_sidebar;
pub mod calendars;
pub mod date_picker;

pub use app_sidebar::AppSidebar;
pub use calendars::{CalendarList, Calendars, demo_calendars};
pub use date_picker::DatePicker;

use crate::components::breadcrumb::{Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage};
use crate::components::separator::{Orientation, Separator};
use crate::components::sidebar::{SidebarInset, SidebarProvider, SidebarTrigger};

/// A calendar layout: picker and calendars beside a month of days.
#[component]
pub fn Sidebar12() -> Element {
    rsx! {
        SidebarProvider {
            AppSidebar {}
            SidebarInset {
                header { class: "sh:sticky sh:top-0 sh:flex sh:h-16 sh:shrink-0 sh:items-center sh:gap-2 sh:border-b sh:bg-background sh:px-4",
                    SidebarTrigger { class: "sh:-ml-1" }
                    Separator { orientation: Orientation::Vertical, class: "sh:mr-2 sh:data-[orientation=vertical]:h-4" }
                    Breadcrumb { BreadcrumbList { BreadcrumbItem { BreadcrumbPage { "October 2024" } } } }
                }
                div { class: "sh:flex sh:flex-1 sh:flex-col sh:gap-4 sh:p-4",
                    div { class: "sh:grid sh:auto-rows-min sh:gap-4 sh:md:grid-cols-5",
                        for index in 0..20 {
                            div { key: "{index}", class: "sh:aspect-square sh:rounded-xl sh:bg-muted/50" }
                        }
                    }
                }
            }
        }
    }
}
