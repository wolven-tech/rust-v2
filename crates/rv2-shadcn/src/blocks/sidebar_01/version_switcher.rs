//! The version switcher of shadcn's `sidebar-01` block.

use dioxus::prelude::*;

use crate::components::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::sidebar::{
    SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem,
};
use crate::icons::{CheckIcon, ChevronsUpDownIcon, GalleryVerticalEndIcon};

/// A sidebar header menu choosing which docs version is shown.
#[component]
pub fn VersionSwitcher(versions: Vec<String>, default_version: String) -> Element {
    let mut selected = use_signal(|| default_version);
    rsx! {
        SidebarMenu {
            SidebarMenuItem {
                DropdownMenu {
                    DropdownMenuTrigger { as_child: true,
                        SidebarMenuButton {
                            size: SidebarMenuButtonSize::Lg,
                            class: "sh:data-[state=open]:bg-sidebar-accent sh:data-[state=open]:text-sidebar-accent-foreground",
                            div { class: "sh:flex sh:aspect-square sh:size-8 sh:items-center sh:justify-center sh:rounded-lg sh:bg-sidebar-primary sh:text-sidebar-primary-foreground",
                                GalleryVerticalEndIcon { class: "sh:size-4" }
                            }
                            div { class: "sh:flex sh:flex-col sh:gap-0.5 sh:leading-none",
                                span { class: "sh:font-medium", "Documentation" }
                                span { "v{selected}" }
                            }
                            ChevronsUpDownIcon { class: "sh:ml-auto" }
                        }
                    }
                    DropdownMenuContent { align: Align::Start, class: "sh:w-56",
                        for version in versions {
                            DropdownMenuItem {
                                key: "{version}",
                                text_value: version.clone(),
                                on_select: {
                                    let version = version.clone();
                                    move |_| selected.set(version.clone())
                                },
                                "v{version} "
                                if version == selected() {
                                    CheckIcon { class: "sh:ml-auto" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
