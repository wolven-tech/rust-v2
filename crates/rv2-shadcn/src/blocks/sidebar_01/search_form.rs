//! The search form of shadcn's `sidebar-01` block.

use dioxus::prelude::*;

use crate::components::label::Label;
use crate::components::sidebar::{SidebarGroup, SidebarGroupContent, SidebarInput};
use crate::icons::SearchIcon;

/// A docs search field at the top of the sidebar.
#[component]
pub fn SearchForm(#[props(default)] onsubmit: Option<EventHandler<FormEvent>>) -> Element {
    rsx! {
        form {
            role: "search",
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                if let Some(handler) = onsubmit {
                    handler.call(event);
                }
            },
            SidebarGroup { class: "sh:py-0",
                SidebarGroupContent { class: "sh:relative",
                    Label { html_for: "sidebar-search", class: "sh:sr-only", "Search" }
                    SidebarInput { id: "sidebar-search", placeholder: "Search the docs...", class: "sh:pl-8" }
                    SearchIcon { class: "sh:pointer-events-none sh:absolute sh:top-1/2 sh:left-2 sh:size-4 sh:-translate-y-1/2 sh:opacity-50 sh:select-none" }
                }
            }
        }
    }
}
