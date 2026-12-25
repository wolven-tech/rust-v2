//! The sidebar of shadcn's `dashboard-01` block.

use dioxus::prelude::*;

use super::super::sidebar_07::NavUser;
use super::nav::{DashboardNav, NavIcon};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator,
    DropdownMenuTrigger, MenuItemVariant, Side,
};
use crate::components::sidebar::{
    Sidebar, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupContent,
    SidebarGroupLabel, SidebarHeader, SidebarMenu, SidebarMenuAction, SidebarMenuButton,
    SidebarMenuItem, SidebarVariant, use_sidebar,
};
use crate::icons::{
    IconChartBar, IconCirclePlusFilled, IconDashboard, IconDatabase, IconDots, IconFileWord,
    IconFolder, IconHelp, IconInnerShadowTop, IconListDetails, IconMail, IconReport, IconSearch,
    IconSettings, IconShare3, IconTrash, IconUsers,
};

#[component]
fn Icon(icon: NavIcon) -> Element {
    match icon {
        NavIcon::Dashboard => rsx! { IconDashboard {} },
        NavIcon::List => rsx! { IconListDetails {} },
        NavIcon::Chart => rsx! { IconChartBar {} },
        NavIcon::Folder => rsx! { IconFolder {} },
        NavIcon::Users => rsx! { IconUsers {} },
        NavIcon::Database => rsx! { IconDatabase {} },
        NavIcon::Report => rsx! { IconReport {} },
        NavIcon::Document => rsx! { IconFileWord {} },
        NavIcon::Settings => rsx! { IconSettings {} },
        NavIcon::Help => rsx! { IconHelp {} },
        NavIcon::Search => rsx! { IconSearch {} },
    }
}

/// The dashboard sidebar: the product, the main links, documents, secondary
/// links and the user menu, all from `nav`.
#[component]
pub fn AppSidebar(
    #[props(default)] variant: SidebarVariant,
    #[props(default = DashboardNav::demo())] nav: DashboardNav,
    /// The account menu's Log out; without it the item is not drawn.
    #[props(default)]
    on_log_out: Option<EventHandler<()>>,
) -> Element {
    let sidebar = use_sidebar();
    let (side, align) = if sidebar.is_mobile() {
        (Side::Bottom, Align::End)
    } else {
        (Side::Right, Align::Start)
    };
    let demo = nav.demo_controls;
    rsx! {
        Sidebar { collapsible: SidebarCollapsible::Offcanvas, variant,
            SidebarHeader {
                SidebarMenu {
                    SidebarMenuItem {
                        SidebarMenuButton { href: nav.product_href.clone(), class: "sh:data-[slot=sidebar-menu-button]:!p-1.5",
                            IconInnerShadowTop { class: "sh:!size-5" }
                            span { class: "sh:text-base sh:font-semibold", "{nav.product}" }
                        }
                    }
                }
            }
            SidebarContent {
                SidebarGroup {
                    SidebarGroupContent { class: "sh:flex sh:flex-col sh:gap-2",
                        if demo {
                            SidebarMenu {
                                SidebarMenuItem { class: "sh:flex sh:items-center sh:gap-2",
                                    SidebarMenuButton {
                                        tooltip: "Quick Create",
                                        class: "sh:min-w-8 sh:bg-primary sh:text-primary-foreground sh:duration-200 sh:ease-linear sh:hover:bg-primary/90 sh:hover:text-primary-foreground sh:active:bg-primary/90 sh:active:text-primary-foreground",
                                        IconCirclePlusFilled {}
                                        span { "Quick Create" }
                                    }
                                    Button { size: ButtonSize::Icon, variant: ButtonVariant::Outline, class: "sh:size-8 sh:group-data-[collapsible=icon]:opacity-0",
                                        IconMail {}
                                        span { class: "sh:sr-only", "Inbox" }
                                    }
                                }
                            }
                        }
                        SidebarMenu {
                            for item in nav.main.iter().cloned() {
                                SidebarMenuItem { key: "{item.label}",
                                    SidebarMenuButton { tooltip: item.label.clone(), href: item.href.clone(), is_active: item.active,
                                        Icon { icon: item.icon }
                                        span { "{item.label}" }
                                    }
                                }
                            }
                        }
                    }
                }
                if !nav.documents.is_empty() {
                    SidebarGroup { class: "sh:group-data-[collapsible=icon]:hidden",
                        SidebarGroupLabel { "Documents" }
                        SidebarMenu {
                            for item in nav.documents.iter().cloned() {
                                SidebarMenuItem { key: "{item.label}",
                                    SidebarMenuButton { href: item.href.clone(), is_active: item.active, Icon { icon: item.icon } span { "{item.label}" } }
                                    if demo {
                                        DropdownMenu {
                                            DropdownMenuTrigger { as_child: true,
                                                SidebarMenuAction { show_on_hover: true, class: "sh:rounded-sm sh:data-[state=open]:bg-accent",
                                                    IconDots {}
                                                    span { class: "sh:sr-only", "More" }
                                                }
                                            }
                                            DropdownMenuContent { class: "sh:w-24 sh:rounded-lg", side, align,
                                                DropdownMenuItem { IconFolder {} span { "Open" } }
                                                DropdownMenuItem { IconShare3 {} span { "Share" } }
                                                DropdownMenuSeparator {}
                                                DropdownMenuItem { variant: MenuItemVariant::Destructive, IconTrash {} span { "Delete" } }
                                            }
                                        }
                                    }
                                }
                            }
                            if demo {
                                SidebarMenuItem {
                                    SidebarMenuButton { class: "sh:text-sidebar-foreground/70", IconDots { class: "sh:text-sidebar-foreground/70" } span { "More" } }
                                }
                            }
                        }
                    }
                }
                if !nav.secondary.is_empty() {
                    SidebarGroup { class: "sh:mt-auto",
                        SidebarGroupContent {
                            SidebarMenu {
                                for item in nav.secondary.iter().cloned() {
                                    SidebarMenuItem { key: "{item.label}",
                                        SidebarMenuButton { href: item.href.clone(), is_active: item.active, Icon { icon: item.icon } span { "{item.label}" } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            SidebarFooter { NavUser { user: nav.user.clone(), on_log_out, demo_menu: demo } }
        }
    }
}
