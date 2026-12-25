//! The page actions of shadcn's `sidebar-10` block.

use dioxus::prelude::*;

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::popover::{Align, Popover, PopoverContent, PopoverTrigger};
use crate::components::sidebar::{
    Sidebar, SidebarCollapsible, SidebarContent, SidebarGroup, SidebarGroupContent, SidebarMenu,
    SidebarMenuButton, SidebarMenuItem,
};
use crate::icons::{
    ArrowDownIcon, ArrowUpIcon, BellIcon, CopyIcon, CornerUpLeftIcon, CornerUpRightIcon,
    FileTextIcon, LineChartIcon, LinkIcon, MoreHorizontalIcon, Settings2Icon, StarIcon, Trash2Icon,
    TrashIcon,
};

#[component]
fn Action(label: &'static str, index: usize) -> Element {
    let icon = match index {
        0 => rsx! { Settings2Icon {} },
        1 => rsx! { FileTextIcon {} },
        2 => rsx! { LinkIcon {} },
        3 => rsx! { CopyIcon {} },
        4 => rsx! { CornerUpRightIcon {} },
        5 => rsx! { Trash2Icon {} },
        6 => rsx! { CornerUpLeftIcon {} },
        7 => rsx! { LineChartIcon {} },
        8 => rsx! { BellIcon {} },
        9 => rsx! { TrashIcon {} },
        10 => rsx! { ArrowUpIcon {} },
        _ => rsx! { ArrowDownIcon {} },
    };
    rsx! {
        SidebarMenuItem {
            SidebarMenuButton { {icon} " " span { "{label}" } }
        }
    }
}

const GROUPS: [&[&str]; 4] = [
    &["Customize Page", "Turn into wiki"],
    &["Copy Link", "Duplicate", "Move to", "Move to Trash"],
    &[
        "Undo",
        "View analytics",
        "Version History",
        "Show delete pages",
        "Notifications",
    ],
    &["Import", "Export"],
];

/// The page header's edit date, star and actions popover (open on load, as
/// the original).
#[component]
pub fn NavActions() -> Element {
    let mut index = 0usize;
    let groups: Vec<Vec<(&'static str, usize)>> = GROUPS
        .iter()
        .map(|group| {
            group
                .iter()
                .map(|label| {
                    index += 1;
                    (*label, index - 1)
                })
                .collect()
        })
        .collect();
    rsx! {
        div { class: "sh:flex sh:items-center sh:gap-2 sh:text-sm",
            div { class: "sh:hidden sh:font-medium sh:text-muted-foreground sh:md:inline-block", "Edit Oct 08" }
            Button { variant: ButtonVariant::Ghost, size: ButtonSize::Icon, class: "sh:h-7 sh:w-7", aria_label: "Star", StarIcon {} }
            Popover { default_open: true,
                PopoverTrigger { as_child: true,
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Icon, class: "sh:h-7 sh:w-7 sh:data-[state=open]:bg-accent", aria_label: "More", MoreHorizontalIcon {} }
                }
                PopoverContent { class: "sh:w-56 sh:overflow-hidden sh:rounded-lg sh:p-0", align: Align::End,
                    Sidebar { collapsible: SidebarCollapsible::None, class: "sh:bg-transparent",
                        SidebarContent {
                            for (at , group) in groups.into_iter().enumerate() {
                                SidebarGroup { key: "{at}", class: "sh:border-b sh:last:border-none",
                                    SidebarGroupContent { class: "sh:gap-0",
                                        SidebarMenu {
                                            for (label , icon) in group {
                                                Action { key: "{label}", label, index: icon % 12 }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
