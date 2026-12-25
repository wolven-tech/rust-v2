//! The `SignupForm` of shadcn's `signup-04` block.

use dioxus::prelude::*;

use crate::blocks::AuthLinks;

use crate::class::merge;
use crate::components::button::Button;
use crate::components::card::{Card, CardContent};
use crate::components::field::{
    Field, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldSeparator,
};
use crate::components::input::Input;
use crate::dom;

/// What `SignupForm` submits: the field values at the moment of submit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signup04Form {
    pub email: String,
    pub password: String,
    pub confirm_password: String,
}

/// A field's value: the caller's signal, or a local one.
fn field(value: Option<Signal<String>>, local: Signal<String>) -> Signal<String> {
    value.unwrap_or(local)
}

/// A wide signup card: the form beside an image, with three social buttons.
#[component]
pub fn SignupForm(
    #[props(default = "Create your account".to_string())] title: String,
    #[props(default = "Enter your email below to create your account".to_string())]
    description: String,
    #[props(default)] image: Option<String>,
    /// The `email` field; controlled when `Some`.
    #[props(default)]
    email: Option<Signal<String>>,
    /// The `password` field; controlled when `Some`.
    #[props(default)]
    password: Option<Signal<String>>,
    /// The `confirm-password` field; controlled when `Some`.
    #[props(default)]
    confirm_password: Option<Signal<String>>,
    #[props(default)] on_submit: Option<EventHandler<Signup04Form>>,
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
    let password_local = use_signal(String::new);
    let mut password = field(password, password_local);
    let confirm_password_local = use_signal(String::new);
    let mut confirm_password = field(confirm_password, confirm_password_local);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if let Some(handler) = on_submit {
            handler.call(Signup04Form {
                email: email(),
                password: password(),
                confirm_password: confirm_password(),
            });
        }
    };
    rsx! {
        div { class: merge("sh:flex sh:flex-col sh:gap-6", &class),
            Card { class: "sh:overflow-hidden sh:p-0",
                CardContent { class: "sh:grid sh:p-0 sh:md:grid-cols-2",
                    form { class: "sh:p-6 sh:md:p-8", onsubmit: submit,
                        FieldGroup {
                            div { class: "sh:flex sh:flex-col sh:items-center sh:gap-2 sh:text-center",
                                h1 { class: "sh:text-2xl sh:font-bold", "{title}" }
                                p { class: "sh:text-sm sh:text-balance sh:text-muted-foreground", "{description}" }
                            }
            Field {
                FieldLabel { html_for: "{ids}-email", "Email" }
                Input { id: "{ids}-email", name: "email", autocomplete: "email", value: email(), oninput: move |event: FormEvent| email.set(event.value()), r#type: "email", placeholder: "m@example.com", required: true }
                FieldDescription { "We'll use this to contact you. We will not share your email with anyone else." }
            }
                            Field {
                                Field { class: "sh:grid sh:grid-cols-2 sh:gap-4",
                                    Field {
                                        FieldLabel { html_for: "{ids}-password", "Password" }
                                        Input { id: "{ids}-password", name: "password", autocomplete: "new-password", value: password(), oninput: move |event: FormEvent| password.set(event.value()), r#type: "password", required: true }
                                    }
                                    Field {
                                        FieldLabel { html_for: "{ids}-confirm-password", "Confirm Password" }
                                        Input { id: "{ids}-confirm-password", name: "confirm-password", autocomplete: "new-password", value: confirm_password(), oninput: move |event: FormEvent| confirm_password.set(event.value()), r#type: "password", required: true }
                                    }
                                }
                                FieldDescription { "Must be at least 8 characters long." }
                            }
                            if let Some(error) = error.clone() {
                                FieldError { errors: vec![error] }
                            }
                            Field { Button { r#type: "submit", disabled: busy, "Create Account" } }
                            if let Some(oauth) = oauth.clone() {
                                FieldSeparator { class: "sh:*:data-[slot=field-separator-content]:bg-card", "Or continue with" }
                                Field { {oauth} }
                            }
                            if let Some(href) = links.sign_in.clone() { FieldDescription { class: "sh:text-center", "Already have an account? " a { href, "Sign in" } } }
                        }
                    }
                    div { class: "sh:relative sh:hidden sh:bg-muted sh:md:block",
                        if let Some(image) = image {
                            img { src: image, alt: "Image", class: "sh:absolute sh:inset-0 sh:h-full sh:w-full sh:object-cover sh:dark:brightness-[0.2] sh:dark:grayscale" }
                        }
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
