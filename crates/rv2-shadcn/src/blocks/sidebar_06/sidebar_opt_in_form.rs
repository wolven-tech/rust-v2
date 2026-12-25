//! The newsletter card of shadcn's `sidebar-06` block.

use dioxus::prelude::*;

use crate::components::button::{Button, ButtonSize};
use crate::components::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::components::sidebar::SidebarInput;

/// A small newsletter sign-up card for the sidebar footer.
#[component]
pub fn SidebarOptInForm(#[props(default)] onsubmit: Option<EventHandler<FormEvent>>) -> Element {
    rsx! {
        Card { class: "sh:gap-2 sh:py-4 sh:shadow-none",
            CardHeader { class: "sh:px-4",
                CardTitle { class: "sh:text-sm", "Subscribe to our newsletter" }
                CardDescription { "Opt-in to receive updates and news about the sidebar." }
            }
            CardContent { class: "sh:px-4",
                form {
                    onsubmit: move |event: FormEvent| {
                        event.prevent_default();
                        if let Some(handler) = onsubmit {
                            handler.call(event);
                        }
                    },
                    div { class: "sh:grid sh:gap-2.5",
                        SidebarInput { placeholder: "Email" }
                        Button { r#type: "submit", size: ButtonSize::Sm, class: "sh:w-full sh:bg-sidebar-primary sh:text-sidebar-primary-foreground sh:shadow-none", "Subscribe" }
                    }
                }
            }
        }
    }
}
