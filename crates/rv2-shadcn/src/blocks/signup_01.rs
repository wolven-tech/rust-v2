//! shadcn's `signup-01` block.
//!
//! Port losses: the original's `/placeholder.svg` image is not shipped; pass
//! `image` to show one. Form fields carry `name` attributes the original
//! lacks, so a native submit sends them.

use dioxus::prelude::*;

use crate::blocks::AuthLinks;

pub mod signup_form;

pub use signup_form::{Signup01Form, SignupForm};

/// A centred signup card on a plain page.
#[component]
pub fn Signup01(
    #[props(default)] name: Option<Signal<String>>,
    #[props(default)] email: Option<Signal<String>>,
    #[props(default)] password: Option<Signal<String>>,
    #[props(default)] confirm_password: Option<Signal<String>>,
    #[props(default)] on_submit: Option<EventHandler<Signup01Form>>,
    #[props(default)] error: Option<String>,
    #[props(default)] busy: bool,
    #[props(default)] oauth: Option<Element>,
    #[props(default)] links: AuthLinks,
) -> Element {
    rsx! {
        div { class: "sh:flex sh:min-h-svh sh:w-full sh:items-center sh:justify-center sh:p-6 sh:md:p-10",
            div { class: "sh:w-full sh:max-w-sm", SignupForm { name, email, password, confirm_password, on_submit, error, busy, oauth, links: links.clone() } }
        }
    }
}
