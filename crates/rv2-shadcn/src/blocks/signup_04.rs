//! shadcn's `signup-04` block.
//!
//! Port losses: the original's `/placeholder.svg` image is not shipped; pass
//! `image` to show one. Form fields carry `name` attributes the original
//! lacks, so a native submit sends them.

use dioxus::prelude::*;

use crate::blocks::AuthLinks;

pub mod signup_form;

pub use signup_form::{Signup04Form, SignupForm};

/// A wide two-panel signup card on a muted page.
#[component]
pub fn Signup04(
    #[props(default)] email: Option<Signal<String>>,
    #[props(default)] password: Option<Signal<String>>,
    #[props(default)] confirm_password: Option<Signal<String>>,
    #[props(default)] on_submit: Option<EventHandler<Signup04Form>>,
    #[props(default)] error: Option<String>,
    #[props(default)] busy: bool,
    #[props(default)] oauth: Option<Element>,
    #[props(default)] links: AuthLinks,
) -> Element {
    rsx! {
        div { class: "sh:flex sh:min-h-svh sh:flex-col sh:items-center sh:justify-center sh:bg-muted sh:p-6 sh:md:p-10",
            div { class: "sh:w-full sh:max-w-sm sh:md:max-w-4xl", SignupForm { email, password, confirm_password, on_submit, error, busy, oauth, links: links.clone() } }
        }
    }
}
