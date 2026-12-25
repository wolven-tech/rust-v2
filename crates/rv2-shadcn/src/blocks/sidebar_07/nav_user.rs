//! The user menu of shadcn's `sidebar-07` block.

use dioxus::prelude::*;

use super::nav_data::User;
use crate::components::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::components::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuSeparator, DropdownMenuTrigger, Side,
};
use crate::components::sidebar::{
    SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem, use_sidebar,
};
use crate::icons::{
    BadgeCheckIcon, BellIcon, ChevronsUpDownIcon, CreditCardIcon, LogOutIcon, SparklesIcon,
};

/// The signed-in user's avatar and name, opening an account menu.
#[component]
pub fn NavUser(
    user: User,
    #[props(default)] on_log_out: Option<EventHandler<()>>,
    /// shadcn's Upgrade, Account, Billing and Notifications items, which act on
    /// nothing; leave off in an app.
    #[props(default = true)]
    demo_menu: bool,
) -> Element {
    // Two letters: the first of each of two words, or the first two of one.
    let words: Vec<&str> = user.name.split_whitespace().collect();
    let initials: String = match words.as_slice() {
        [one] => one.chars().take(2).collect(),
        many => many
            .iter()
            .filter_map(|w| w.chars().next())
            .take(2)
            .collect(),
    };
    let initials = initials.to_uppercase();
    let sidebar = use_sidebar();
    let side = if sidebar.is_mobile() {
        Side::Bottom
    } else {
        Side::Right
    };
    let identity = rsx! {
        Avatar { class: "sh:h-8 sh:w-8 sh:rounded-lg",
            if let Some(src) = user.avatar.clone() {
                AvatarImage { src, alt: user.name.clone() }
            }
            AvatarFallback { class: "sh:rounded-lg", "{initials}" }
        }
        div { class: "sh:grid sh:flex-1 sh:text-left sh:text-sm sh:leading-tight",
            span { class: "sh:truncate sh:font-medium", "{user.name}" }
            span { class: "sh:truncate sh:text-xs", "{user.email}" }
        }
    };
    rsx! {
        SidebarMenu {
            SidebarMenuItem {
                DropdownMenu {
                    DropdownMenuTrigger { as_child: true,
                        SidebarMenuButton {
                            size: SidebarMenuButtonSize::Lg,
                            class: "sh:data-[state=open]:bg-sidebar-accent sh:data-[state=open]:text-sidebar-accent-foreground",
                            {identity.clone()}
                            ChevronsUpDownIcon { class: "sh:ml-auto sh:size-4" }
                        }
                    }
                    DropdownMenuContent { class: "sh:min-w-56 sh:rounded-lg", side, align: Align::End, side_offset: 4.0,
                        DropdownMenuLabel { class: "sh:p-0 sh:font-normal",
                            div { class: "sh:flex sh:items-center sh:gap-2 sh:px-1 sh:py-1.5 sh:text-left sh:text-sm", {identity} }
                        }
                        if demo_menu {
                            DropdownMenuSeparator {}
                            DropdownMenuGroup { DropdownMenuItem { SparklesIcon {} "Upgrade to Pro" } }
                            DropdownMenuSeparator {}
                            DropdownMenuGroup {
                                DropdownMenuItem { BadgeCheckIcon {} "Account" }
                                DropdownMenuItem { CreditCardIcon {} "Billing" }
                                DropdownMenuItem { BellIcon {} "Notifications" }
                            }
                        }
                        if demo_menu || on_log_out.is_some() {
                            DropdownMenuSeparator {}
                            DropdownMenuItem { on_select: move |_| if let Some(handler) = on_log_out { handler.call(()) }, LogOutIcon {} "Log out" }
                        }
                    }
                }
            }
        }
    }
}
