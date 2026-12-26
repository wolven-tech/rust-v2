//! shadcn's `login-04` block.
//!
//! Port losses: the original's `/placeholder.svg` image is not shipped; pass
//! `image` to show one. Form fields carry `name` attributes the original
//! lacks, so a native submit sends them.

use dioxus::prelude::*;

use crate::blocks::AuthLinks;

pub mod login_form;

pub use login_form::{Login04Form, LoginForm};

/// A wide two-panel login card to sign in, on a muted page.
#[component]
pub fn Login04(
    #[props(default)] email: Option<Signal<String>>,
    #[props(default)] password: Option<Signal<String>>,
    #[props(default)] on_submit: Option<EventHandler<Login04Form>>,
    #[props(default)] error: Option<String>,
    #[props(default)] busy: bool,
    #[props(default)] oauth: Option<Element>,
    #[props(default)] links: AuthLinks,
) -> Element {
    rsx! {
        div { class: "sh:flex sh:min-h-svh sh:flex-col sh:items-center sh:justify-center sh:bg-muted sh:p-6 sh:md:p-10",
            div { class: "sh:w-full sh:max-w-sm sh:md:max-w-4xl", LoginForm { email, password, on_submit, error, busy, oauth, links: links.clone() } }
        }
    }
}
