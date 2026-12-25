//! The calendar lists of shadcn's `sidebar-12` block.

use dioxus::prelude::*;

use crate::components::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::sidebar::{
    SidebarGroup, SidebarGroupContent, SidebarGroupLabel, SidebarMenu, SidebarMenuButton,
    SidebarMenuItem, SidebarSeparator,
};
use crate::icons::{CheckIcon, ChevronRightIcon};

/// A named list of calendars.
#[derive(Clone, Debug, PartialEq)]
pub struct CalendarList {
    pub name: String,
    pub items: Vec<String>,
}

pub fn demo_calendars() -> Vec<CalendarList> {
    [
        ("My Calendars", &["Personal", "Work", "Family"][..]),
        ("Favorites", &["Holidays", "Birthdays"][..]),
        ("Other", &["Travel", "Reminders", "Deadlines"][..]),
    ]
    .into_iter()
    .map(|(name, items)| CalendarList {
        name: name.into(),
        items: items.iter().map(|item| item.to_string()).collect(),
    })
    .collect()
}

/// Collapsible calendar lists, the first open, the first two calendars ticked.
#[component]
pub fn Calendars(calendars: Vec<CalendarList>) -> Element {
    rsx! {
        for (index , list) in calendars.into_iter().enumerate() {
            SidebarGroup { key: "{list.name}", class: "sh:py-0",
                Collapsible { default_open: index == 0, class: "sh:group/collapsible",
                    SidebarGroupLabel { class: "sh:group/label sh:w-full sh:text-sm sh:text-sidebar-foreground sh:hover:bg-sidebar-accent sh:hover:text-sidebar-accent-foreground",
                        CollapsibleTrigger { class: "sh:flex sh:w-full sh:items-center",
                            "{list.name} "
                            ChevronRightIcon { class: "sh:ml-auto sh:transition-transform sh:group-data-[state=open]/collapsible:rotate-90" }
                        }
                    }
                    CollapsibleContent {
                        SidebarGroupContent {
                            SidebarMenu {
                                for (at , item) in list.items.into_iter().enumerate() {
                                    SidebarMenuItem { key: "{item}",
                                        SidebarMenuButton {
                                            div {
                                                "data-active": at < 2,
                                                class: "sh:group/calendar-item sh:flex sh:aspect-square sh:size-4 sh:shrink-0 sh:items-center sh:justify-center sh:rounded-sm sh:border sh:border-sidebar-border sh:text-sidebar-primary-foreground sh:data-[active=true]:border-sidebar-primary sh:data-[active=true]:bg-sidebar-primary",
                                                CheckIcon { class: "sh:hidden sh:size-3 sh:group-data-[active=true]/calendar-item:block" }
                                            }
                                            "{item}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            SidebarSeparator { class: "sh:mx-0" }
        }
    }
}
