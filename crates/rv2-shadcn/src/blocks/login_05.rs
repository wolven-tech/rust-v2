//! shadcn's `login-05` block.
//!
//! Port losses: the original's `/placeholder.svg` image is not shipped; pass
//! `image` to show one. Form fields carry `name` attributes the original
//! lacks, so a native submit sends them.

use dioxus::prelude::*;

use crate::blocks::AuthLinks;

pub mod login_form;

pub use login_form::{Login05Form, LoginForm};

/// A minimal login page to sign in.
#[component]
pub fn Login05(
    #[props(default)] email: Option<Signal<String>>,
    #[props(default)] on_submit: Option<EventHandler<Login05Form>>,
    #[props(default)] error: Option<String>,
    #[props(default)] busy: bool,
    #[props(default)] oauth: Option<Element>,
    #[props(default)] links: AuthLinks,
) -> Element {
    rsx! {
        div { class: "sh:flex sh:min-h-svh sh:flex-col sh:items-center sh:justify-center sh:gap-6 sh:bg-background sh:p-6 sh:md:p-10",
            div { class: "sh:w-full sh:max-w-sm", LoginForm { email, on_submit, error, busy, oauth, links: links.clone() } }
        }
    }
}
