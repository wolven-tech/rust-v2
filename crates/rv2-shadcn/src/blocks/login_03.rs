//! shadcn's `login-03` block.
//!
//! Port losses: the original's `/placeholder.svg` image is not shipped; pass
//! `image` to show one. Form fields carry `name` attributes the original
//! lacks, so a native submit sends them.

use dioxus::prelude::*;

use crate::blocks::AuthLinks;

pub mod login_form;

use crate::icons::GalleryVerticalEndIcon;
pub use login_form::{Login03Form, LoginForm};

/// A login card to sign in under the brand, on a muted page.
#[component]
pub fn Login03(
    #[props(default = "Acme Inc.".to_string())] brand: String,
    #[props(default)] email: Option<Signal<String>>,
    #[props(default)] password: Option<Signal<String>>,
    #[props(default)] on_submit: Option<EventHandler<Login03Form>>,
    #[props(default)] error: Option<String>,
    #[props(default)] busy: bool,
    #[props(default)] oauth: Option<Element>,
    #[props(default)] links: AuthLinks,
) -> Element {
    rsx! {
        div { class: "sh:flex sh:min-h-svh sh:flex-col sh:items-center sh:justify-center sh:gap-6 sh:bg-muted sh:p-6 sh:md:p-10",
            div { class: "sh:flex sh:w-full sh:max-w-sm sh:flex-col sh:gap-6",
                a { href: links.home_href(), class: "sh:flex sh:items-center sh:gap-2 sh:self-center sh:font-medium",
                    div { class: "sh:flex sh:size-6 sh:items-center sh:justify-center sh:rounded-md sh:bg-primary sh:text-primary-foreground",
                        GalleryVerticalEndIcon { class: "sh:size-4" }
                    }
                    "{brand}"
                }
                LoginForm { email, password, on_submit, error, busy, oauth, links: links.clone() }
            }
        }
    }
}
