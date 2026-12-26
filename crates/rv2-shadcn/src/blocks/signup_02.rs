//! shadcn's `signup-02` block.
//!
//! Port losses: the original's `/placeholder.svg` image is not shipped; pass
//! `image` to show one. Form fields carry `name` attributes the original
//! lacks, so a native submit sends them.

use dioxus::prelude::*;

use crate::blocks::AuthLinks;

pub mod signup_form;

use crate::icons::GalleryVerticalEndIcon;
pub use signup_form::{Signup02Form, SignupForm};

/// A two-column signup page: the form beside an image panel.
#[component]
pub fn Signup02(
    #[props(default)] name: Option<Signal<String>>,
    #[props(default)] email: Option<Signal<String>>,
    #[props(default)] password: Option<Signal<String>>,
    #[props(default)] confirm_password: Option<Signal<String>>,
    #[props(default)] on_submit: Option<EventHandler<Signup02Form>>,
    #[props(default)] error: Option<String>,
    #[props(default)] busy: bool,
    #[props(default)] oauth: Option<Element>,
    #[props(default)] links: AuthLinks,
    #[props(default = "Acme Inc.".to_string())] brand: String,
    #[props(default)] image: Option<String>,
) -> Element {
    rsx! {
        div { class: "sh:grid sh:min-h-svh sh:lg:grid-cols-2",
            div { class: "sh:flex sh:flex-col sh:gap-4 sh:p-6 sh:md:p-10",
                div { class: "sh:flex sh:justify-center sh:gap-2 sh:md:justify-start",
                    a { href: links.home_href(), class: "sh:flex sh:items-center sh:gap-2 sh:font-medium",
                        div { class: "sh:flex sh:size-6 sh:items-center sh:justify-center sh:rounded-md sh:bg-primary sh:text-primary-foreground",
                            GalleryVerticalEndIcon { class: "sh:size-4" }
                        }
                        "{brand}"
                    }
                }
                div { class: "sh:flex sh:flex-1 sh:items-center sh:justify-center",
                    div { class: "sh:w-full sh:max-w-xs", SignupForm { name, email, password, confirm_password, on_submit, error, busy, oauth, links: links.clone() } }
                }
            }
            div { class: "sh:relative sh:hidden sh:bg-muted sh:lg:block",
                if let Some(image) = image {
                    img { src: image, alt: "Image", class: "sh:absolute sh:inset-0 sh:h-full sh:w-full sh:object-cover sh:dark:brightness-[0.2] sh:dark:grayscale" }
                }
            }
        }
    }
}
