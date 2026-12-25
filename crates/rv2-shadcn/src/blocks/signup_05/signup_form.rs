//! The `SignupForm` of shadcn's `signup-05` block.

use dioxus::prelude::*;

use crate::blocks::AuthLinks;

use crate::class::merge;
use crate::components::button::Button;
use crate::components::field::{
    Field, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldSeparator,
};
use crate::components::input::Input;
use crate::dom;
use crate::icons::GalleryVerticalEndIcon;

/// What `SignupForm` submits: the field values at the moment of submit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signup05Form {
    pub email: String,
}

/// A field's value: the caller's signal, or a local one.
fn field(value: Option<Signal<String>>, local: Signal<String>) -> Signal<String> {
    value.unwrap_or(local)
}

/// A minimal email-only signup with an optional provider slot.
#[component]
pub fn SignupForm(
    #[props(default = "Acme Inc.".to_string())] brand: String,
    /// The `email` field; controlled when `Some`.
    #[props(default)]
    email: Option<Signal<String>>,
    #[props(default)] on_submit: Option<EventHandler<Signup05Form>>,
    /// Shown under the fields as an alert.
    #[props(default)]
    error: Option<String>,
    /// Disables submit while a submit is in flight.
    #[props(default)]
    busy: bool,
    /// Sign-in providers, such as a "Continue with Google" link, drawn where
    /// the original had its provider buttons. Without it none are drawn: a
    /// provider button that goes nowhere is worse than none.
    #[props(default)]
    oauth: Option<Element>,
    /// Where its links go; a link left `None` is not drawn.
    #[props(default)]
    links: AuthLinks,
    #[props(default)] class: Option<String>,
) -> Element {
    let ids = use_hook(|| dom::next_id("signupform"));
    let email_local = use_signal(String::new);
    let mut email = field(email, email_local);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if let Some(handler) = on_submit {
            handler.call(Signup05Form { email: email() });
        }
    };
    rsx! {
        div { class: merge("sh:flex sh:flex-col sh:gap-6", &class),
            form { onsubmit: submit,
                FieldGroup {
                    div { class: "sh:flex sh:flex-col sh:items-center sh:gap-2 sh:text-center",
                        a { href: links.home_href(), class: "sh:flex sh:flex-col sh:items-center sh:gap-2 sh:font-medium",
                            div { class: "sh:flex sh:size-8 sh:items-center sh:justify-center sh:rounded-md", GalleryVerticalEndIcon { class: "sh:size-6" } }
                            span { class: "sh:sr-only", "{brand}" }
                        }
                        h1 { class: "sh:text-xl sh:font-bold", "Welcome to {brand}" }
                        if let Some(href) = links.sign_in.clone() { FieldDescription { "Already have an account? " a { href, "Sign in" } } }
                    }
            Field {
                FieldLabel { html_for: "{ids}-email", "Email" }
                Input { id: "{ids}-email", name: "email", autocomplete: "email", value: email(), oninput: move |event: FormEvent| email.set(event.value()), r#type: "email", placeholder: "m@example.com", required: true }
            }
                    if let Some(error) = error.clone() {
                        FieldError { errors: vec![error] }
                    }
                    Field { Button { r#type: "submit", disabled: busy, "Create Account" } }
                    if let Some(oauth) = oauth.clone() {
                        FieldSeparator { "Or" }
                        Field { {oauth} }
                    }
                }
            }
        if let (Some(terms), Some(privacy)) = (links.terms.clone(), links.privacy.clone()) { FieldDescription { class: "sh:px-6 sh:text-center",
            "By clicking continue, you agree to our "
            a { href: terms, "Terms of Service" }
            " and "
            a { href: privacy, "Privacy Policy" }
            "."
        } }
        }
    }
}
