//! The two-pane mail sidebar of shadcn's `sidebar-09` block.

use dioxus::prelude::*;

use super::super::sidebar_07::NavUser;
use super::super::sidebar_07::nav_data::{User, demo_user};
use crate::components::label::Label;
use crate::components::sidebar::{
    Sidebar, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupContent,
    SidebarHeader, SidebarInput, SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize,
    SidebarMenuItem, use_sidebar,
};
use crate::components::switch::Switch;
use crate::icons::{ArchiveXIcon, CommandIcon, FileIcon, InboxIcon, SendIcon, Trash2Icon};

/// One message in the list.
#[derive(Clone, Debug, PartialEq)]
pub struct Mail {
    pub name: String,
    pub email: String,
    pub subject: String,
    pub date: String,
    pub teaser: String,
}

pub fn demo_mails() -> Vec<Mail> {
    [
        ("William Smith", "williamsmith@example.com", "Meeting Tomorrow", "09:34 AM", "Hi team, just a reminder about our meeting tomorrow at 10 AM. Please come prepared with your project updates."),
        ("Alice Smith", "alicesmith@example.com", "Re: Project Update", "Yesterday", "Thanks for the update. The progress looks great so far. Let's schedule a call to discuss the next steps."),
        ("Bob Johnson", "bobjohnson@example.com", "Weekend Plans", "2 days ago", "Hey everyone! I'm thinking of organizing a team outing this weekend. Would you be interested in a hiking trip?"),
        ("Emily Davis", "emilydavis@example.com", "Re: Question about Budget", "2 days ago", "I've reviewed the budget numbers you sent over. Can we set up a quick call to discuss some potential adjustments?"),
        ("Michael Wilson", "michaelwilson@example.com", "Important Announcement", "1 week ago", "Please join us for an all-hands meeting this Friday at 3 PM. We have some exciting news to share."),
        ("Sarah Brown", "sarahbrown@example.com", "Re: Feedback on Proposal", "1 week ago", "Thank you for sending over the proposal. I've reviewed it and have some thoughts. Could we schedule a meeting?"),
        ("David Lee", "davidlee@example.com", "New Project Idea", "1 week ago", "I've been brainstorming and came up with an interesting project concept. Do you have time this week to discuss?"),
        ("Olivia Wilson", "oliviawilson@example.com", "Vacation Plans", "1 week ago", "Just a heads up that I'll be taking a two-week vacation next month. I'll make sure all my projects are up to date."),
    ]
    .into_iter()
    .map(|(name, email, subject, date, teaser)| Mail {
        name: name.into(),
        email: email.into(),
        subject: subject.into(),
        date: date.into(),
        teaser: teaser.into(),
    })
    .collect()
}

const FOLDERS: [&str; 5] = ["Inbox", "Drafts", "Sent", "Junk", "Trash"];

#[component]
fn FolderIcon(index: usize) -> Element {
    match index {
        0 => rsx! { InboxIcon {} },
        1 => rsx! { FileIcon {} },
        2 => rsx! { SendIcon {} },
        3 => rsx! { ArchiveXIcon {} },
        _ => rsx! { Trash2Icon {} },
    }
}

/// The mail sidebar: an icon rail of folders and the active folder's messages.
#[component]
pub fn AppSidebar(
    #[props(default = demo_mails())] mails: Vec<Mail>,
    #[props(default = demo_user())] user: User,
) -> Element {
    let sidebar = use_sidebar();
    let mut active = use_signal(|| 0usize);
    let mut shown = mails.clone();
    if !shown.is_empty() {
        let len = shown.len();
        shown.rotate_left(active() * 3 % len);
        shown.truncate(5 + active() % 3);
    }
    rsx! {
        Sidebar { collapsible: SidebarCollapsible::Icon, class: "sh:overflow-hidden sh:*:data-[sidebar=sidebar]:flex-row",
            Sidebar { collapsible: SidebarCollapsible::None, class: "sh:w-[calc(var(--sh-sidebar-width-icon)+1px)]! sh:border-r",
                SidebarHeader {
                    SidebarMenu {
                        SidebarMenuItem {
                            SidebarMenuButton { size: SidebarMenuButtonSize::Lg, href: "#", class: "sh:md:h-8 sh:md:p-0",
                                div { class: "sh:flex sh:aspect-square sh:size-8 sh:items-center sh:justify-center sh:rounded-lg sh:bg-sidebar-primary sh:text-sidebar-primary-foreground",
                                    CommandIcon { class: "sh:size-4" }
                                }
                                div { class: "sh:grid sh:flex-1 sh:text-left sh:text-sm sh:leading-tight",
                                    span { class: "sh:truncate sh:font-medium", "Acme Inc" }
                                    span { class: "sh:truncate sh:text-xs", "Enterprise" }
                                }
                            }
                        }
                    }
                }
                SidebarContent {
                    SidebarGroup {
                        SidebarGroupContent { class: "sh:px-1.5 sh:md:px-0",
                            SidebarMenu {
                                for (index , title) in FOLDERS.into_iter().enumerate() {
                                    SidebarMenuItem { key: "{title}",
                                        SidebarMenuButton {
                                            tooltip: title,
                                            is_active: active() == index,
                                            class: "sh:px-2.5 sh:md:px-2",
                                            onclick: move |_| {
                                                active.set(index);
                                                sidebar.set_open(true);
                                            },
                                            FolderIcon { index }
                                            span { "{title}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                SidebarFooter { NavUser { user } }
            }
            Sidebar { collapsible: SidebarCollapsible::None, class: "sh:hidden sh:flex-1 sh:md:flex",
                SidebarHeader { class: "sh:gap-3.5 sh:border-b sh:p-4",
                    div { class: "sh:flex sh:w-full sh:items-center sh:justify-between",
                        div { class: "sh:text-base sh:font-medium sh:text-foreground", "{FOLDERS[active()]}" }
                        Label { class: "sh:flex sh:items-center sh:gap-2 sh:text-sm",
                            span { "Unreads" }
                            Switch { class: "sh:shadow-none" }
                        }
                    }
                    SidebarInput { placeholder: "Type to search..." }
                }
                SidebarContent {
                    SidebarGroup { class: "sh:px-0",
                        SidebarGroupContent {
                            for mail in shown {
                                a {
                                    key: "{mail.email}",
                                    href: "#",
                                    class: "sh:flex sh:flex-col sh:items-start sh:gap-2 sh:border-b sh:p-4 sh:text-sm sh:leading-tight sh:whitespace-nowrap sh:last:border-b-0 sh:hover:bg-sidebar-accent sh:hover:text-sidebar-accent-foreground",
                                    div { class: "sh:flex sh:w-full sh:items-center sh:gap-2",
                                        span { "{mail.name}" }
                                        " "
                                        span { class: "sh:ml-auto sh:text-xs", "{mail.date}" }
                                    }
                                    span { class: "sh:font-medium", "{mail.subject}" }
                                    span { class: "sh:line-clamp-2 sh:w-[260px] sh:text-xs sh:whitespace-break-spaces", "{mail.teaser}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
