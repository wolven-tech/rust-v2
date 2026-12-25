//! The settings dialog of shadcn's `sidebar-13` block.

use dioxus::prelude::*;

use crate::components::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::button::{Button, ButtonSize};
use crate::components::dialog::{
    Dialog, DialogContent, DialogDescription, DialogTitle, DialogTrigger,
};
use crate::components::sidebar::{
    Sidebar, SidebarCollapsible, SidebarContent, SidebarGroup, SidebarGroupContent, SidebarMenu,
    SidebarMenuButton, SidebarMenuItem, SidebarProvider,
};
use crate::icons::{
    BellIcon, CheckIcon, GlobeIcon, HomeIcon, KeyboardIcon, LinkIcon, LockIcon, MenuIcon,
    MessageCircleIcon, PaintbrushIcon, SettingsIcon, VideoIcon,
};

/// One section of the settings sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsSection {
    Notifications,
    Navigation,
    Home,
    Appearance,
    Messages,
    Language,
    Accessibility,
    MarkAsRead,
    Audio,
    Accounts,
    Privacy,
    Advanced,
}

impl SettingsSection {
    pub const ALL: [SettingsSection; 12] = [
        Self::Notifications,
        Self::Navigation,
        Self::Home,
        Self::Appearance,
        Self::Messages,
        Self::Language,
        Self::Accessibility,
        Self::MarkAsRead,
        Self::Audio,
        Self::Accounts,
        Self::Privacy,
        Self::Advanced,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Notifications => "Notifications",
            Self::Navigation => "Navigation",
            Self::Home => "Home",
            Self::Appearance => "Appearance",
            Self::Messages => "Messages & media",
            Self::Language => "Language & region",
            Self::Accessibility => "Accessibility",
            Self::MarkAsRead => "Mark as read",
            Self::Audio => "Audio & video",
            Self::Accounts => "Connected accounts",
            Self::Privacy => "Privacy & visibility",
            Self::Advanced => "Advanced",
        }
    }
}

#[component]
fn SectionIcon(section: SettingsSection) -> Element {
    match section {
        SettingsSection::Notifications => rsx! { BellIcon {} },
        SettingsSection::Navigation => rsx! { MenuIcon {} },
        SettingsSection::Home => rsx! { HomeIcon {} },
        SettingsSection::Appearance => rsx! { PaintbrushIcon {} },
        SettingsSection::Messages => rsx! { MessageCircleIcon {} },
        SettingsSection::Language => rsx! { GlobeIcon {} },
        SettingsSection::Accessibility => rsx! { KeyboardIcon {} },
        SettingsSection::MarkAsRead => rsx! { CheckIcon {} },
        SettingsSection::Audio => rsx! { VideoIcon {} },
        SettingsSection::Accounts => rsx! { LinkIcon {} },
        SettingsSection::Privacy => rsx! { LockIcon {} },
        SettingsSection::Advanced => rsx! { SettingsIcon {} },
    }
}

/// A settings dialog: a sidebar of sections beside the chosen section's page.
#[component]
pub fn SettingsDialog(#[props(default = true)] default_open: bool) -> Element {
    let mut current = use_signal(|| SettingsSection::Messages);
    rsx! {
        Dialog { default_open,
            DialogTrigger { as_child: true, Button { size: ButtonSize::Sm, "Open Dialog" } }
            DialogContent { class: "sh:overflow-hidden sh:p-0 sh:md:max-h-[500px] sh:md:max-w-[700px] sh:lg:max-w-[800px]",
                DialogTitle { class: "sh:sr-only", "Settings" }
                DialogDescription { class: "sh:sr-only", "Customize your settings here." }
                SidebarProvider { class: "sh:items-start",
                    Sidebar { collapsible: SidebarCollapsible::None, class: "sh:hidden sh:md:flex",
                        SidebarContent {
                            SidebarGroup {
                                SidebarGroupContent {
                                    SidebarMenu {
                                        for section in SettingsSection::ALL {
                                            SidebarMenuItem { key: "{section.label()}",
                                                SidebarMenuButton {
                                                    is_active: section == current(),
                                                    onclick: move |_| current.set(section),
                                                    SectionIcon { section }
                                                    span { "{section.label()}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    main { class: "sh:flex sh:h-[480px] sh:flex-1 sh:flex-col sh:overflow-hidden",
                        header { class: "sh:flex sh:h-16 sh:shrink-0 sh:items-center sh:gap-2 sh:transition-[width,height] sh:ease-linear sh:group-has-data-[collapsible=icon]/sidebar-wrapper:h-12",
                            div { class: "sh:flex sh:items-center sh:gap-2 sh:px-4",
                                Breadcrumb {
                                    BreadcrumbList {
                                        BreadcrumbItem { class: "sh:hidden sh:md:block", BreadcrumbLink { href: "#", "Settings" } }
                                        BreadcrumbSeparator { class: "sh:hidden sh:md:block" }
                                        BreadcrumbItem { BreadcrumbPage { "{current().label()}" } }
                                    }
                                }
                            }
                        }
                        div { class: "sh:flex sh:flex-1 sh:flex-col sh:gap-4 sh:overflow-y-auto sh:p-4 sh:pt-0",
                            for index in 0..10 {
                                div { key: "{index}", class: "sh:aspect-video sh:max-w-3xl sh:rounded-xl sh:bg-muted/50" }
                            }
                        }
                    }
                }
            }
        }
    }
}
