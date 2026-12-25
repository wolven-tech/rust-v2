//! shadcn's `signup-05` block.
//!
//! Port losses: the original's `/placeholder.svg` image is not shipped; pass
//! `image` to show one. Form fields carry `name` attributes the original
//! lacks, so a native submit sends them.

use dioxus::prelude::*;

use crate::blocks::AuthLinks;

pub mod signup_form;

pub use signup_form::{Signup05Form, SignupForm};

/// A minimal signup page.
#[component]
pub fn Signup05(
    #[props(default)] email: Option<Signal<String>>,
    #[props(default)] on_submit: Option<EventHandler<Signup05Form>>,
    #[props(default)] error: Option<String>,
    #[props(default)] busy: bool,
    #[props(default)] oauth: Option<Element>,
    #[props(default)] links: AuthLinks,
) -> Element {
    rsx! {
        div { class: "sh:flex sh:min-h-svh sh:flex-col sh:items-center sh:justify-center sh:gap-6 sh:bg-background sh:p-6 sh:md:p-10",
            div { class: "sh:w-full sh:max-w-sm", SignupForm { email, on_submit, error, busy, oauth, links: links.clone() } }
        }
    }
}
