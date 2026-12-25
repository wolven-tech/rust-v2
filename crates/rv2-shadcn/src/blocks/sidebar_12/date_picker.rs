//! The month picker of shadcn's `sidebar-12` block.

use dioxus::prelude::*;

use crate::components::calendar::{Calendar, Date};
use crate::components::sidebar::{SidebarGroup, SidebarGroupContent};

/// A compact month calendar for the sidebar.
#[component]
pub fn DatePicker(#[props(default)] today: Option<Date>) -> Element {
    let mut selected = use_signal(|| today);
    rsx! {
        SidebarGroup { class: "sh:px-0",
            SidebarGroupContent {
                Calendar {
                    selected: selected(),
                    today,
                    default_month: today.or(Date::new(2024, 10, 1)),
                    on_select: move |day| selected.set(Some(day)),
                    class: "sh:[&_[role=gridcell]]:w-[33px] sh:[&_[data-selected-single=true]]:bg-sidebar-primary sh:[&_[data-selected-single=true]]:text-sidebar-primary-foreground",
                }
            }
        }
    }
}
