//! The team switcher of shadcn's `sidebar-07` block.

use dioxus::prelude::*;

use super::nav_data::{NavIconView, Team};
use crate::components::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuTrigger, Side,
};
use crate::components::sidebar::{
    SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem, use_sidebar,
};
use crate::icons::{ChevronsUpDownIcon, PlusIcon};

/// A sidebar header menu switching between teams.
#[component]
pub fn TeamSwitcher(teams: Vec<Team>) -> Element {
    let sidebar = use_sidebar();
    let mut active = use_signal(|| teams.first().cloned());
    let Some(team) = active() else {
        return rsx! {};
    };
    let side = if sidebar.is_mobile() {
        Side::Bottom
    } else {
        Side::Right
    };
    rsx! {
        SidebarMenu {
            SidebarMenuItem {
                DropdownMenu {
                    DropdownMenuTrigger { as_child: true,
                        SidebarMenuButton {
                            size: SidebarMenuButtonSize::Lg,
                            class: "sh:data-[state=open]:bg-sidebar-accent sh:data-[state=open]:text-sidebar-accent-foreground",
                            div { class: "sh:flex sh:aspect-square sh:size-8 sh:items-center sh:justify-center sh:rounded-lg sh:bg-sidebar-primary sh:text-sidebar-primary-foreground",
                                NavIconView { icon: team.logo, class: "sh:size-4" }
                            }
                            div { class: "sh:grid sh:flex-1 sh:text-left sh:text-sm sh:leading-tight",
                                span { class: "sh:truncate sh:font-medium", "{team.name}" }
                                span { class: "sh:truncate sh:text-xs", "{team.plan}" }
                            }
                            ChevronsUpDownIcon { class: "sh:ml-auto" }
                        }
                    }
                    DropdownMenuContent { class: "sh:min-w-56 sh:rounded-lg", align: Align::Start, side, side_offset: 4.0,
                        DropdownMenuLabel { class: "sh:text-xs sh:text-muted-foreground", "Teams" }
                        for (index , choice) in teams.into_iter().enumerate() {
                            DropdownMenuItem {
                                key: "{choice.name}",
                                class: "sh:gap-2 sh:p-2",
                                text_value: choice.name.clone(),
                                on_select: {
                                    let choice = choice.clone();
                                    move |_| active.set(Some(choice.clone()))
                                },
                                div { class: "sh:flex sh:size-6 sh:items-center sh:justify-center sh:rounded-md sh:border",
                                    NavIconView { icon: choice.logo, class: "sh:size-3.5 sh:shrink-0" }
                                }
                                "{choice.name}"
                                DropdownMenuShortcut { "⌘{index + 1}" }
                            }
                        }
                        DropdownMenuSeparator {}
                        DropdownMenuItem { class: "sh:gap-2 sh:p-2",
                            div { class: "sh:flex sh:size-6 sh:items-center sh:justify-center sh:rounded-md sh:border sh:bg-transparent",
                                PlusIcon { class: "sh:size-4" }
                            }
                            div { class: "sh:font-medium sh:text-muted-foreground", "Add team" }
                        }
                    }
                }
            }
        }
    }
}
