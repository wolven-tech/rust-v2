//! The secondary links of shadcn's `sidebar-08` block.

use dioxus::prelude::*;

use crate::components::sidebar::{
    SidebarGroup, SidebarGroupContent, SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize,
    SidebarMenuItem,
};
use crate::icons::{LifeBuoyIcon, SendIcon};

/// Which icon a secondary link shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecondaryIcon {
    LifeBuoy,
    Send,
}

/// A small link at the bottom of the sidebar.
#[derive(Clone, Debug, PartialEq)]
pub struct SecondaryLink {
    pub title: String,
    pub url: String,
    pub icon: SecondaryIcon,
}

/// The block's Support and Feedback links.
pub fn demo_secondary() -> Vec<SecondaryLink> {
    vec![
        SecondaryLink {
            title: "Support".into(),
            url: "#".into(),
            icon: SecondaryIcon::LifeBuoy,
        },
        SecondaryLink {
            title: "Feedback".into(),
            url: "#".into(),
            icon: SecondaryIcon::Send,
        },
    ]
}

/// Small links pinned below the main navigation.
#[component]
pub fn NavSecondary(items: Vec<SecondaryLink>, #[props(default)] class: Option<String>) -> Element {
    rsx! {
        SidebarGroup { class,
            SidebarGroupContent {
                SidebarMenu {
                    for link in items {
                        SidebarMenuItem { key: "{link.title}",
                            SidebarMenuButton { href: link.url, size: SidebarMenuButtonSize::Sm,
                                match link.icon {
                                    SecondaryIcon::LifeBuoy => rsx! { LifeBuoyIcon {} },
                                    SecondaryIcon::Send => rsx! { SendIcon {} },
                                }
                                span { "{link.title}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
