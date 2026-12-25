//! shadcn's `signup-03` block.
//!
//! Port losses: the original's `/placeholder.svg` image is not shipped; pass
//! `image` to show one. Form fields carry `name` attributes the original
//! lacks, so a native submit sends them.

use dioxus::prelude::*;

use crate::blocks::AuthLinks;

pub mod signup_form;

use crate::icons::GalleryVerticalEndIcon;
pub use signup_form::{Signup03Form, SignupForm};

/// A signup card under the brand, on a muted page.
#[component]
pub fn Signup03(
    #[props(default = "Acme Inc.".to_string())] brand: String,
    #[props(default)] name: Option<Signal<String>>,
    #[props(default)] email: Option<Signal<String>>,
    #[props(default)] password: Option<Signal<String>>,
    #[props(default)] confirm_password: Option<Signal<String>>,
    #[props(default)] on_submit: Option<EventHandler<Signup03Form>>,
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
                SignupForm { name, email, password, confirm_password, on_submit, error, busy, oauth, links: links.clone() }
            }
        }
    }
}
