//! The `SignupForm` of shadcn's `signup-03` block.

use dioxus::prelude::*;

use crate::blocks::AuthLinks;

use crate::class::merge;
use crate::components::button::Button;
use crate::components::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::components::field::{Field, FieldDescription, FieldError, FieldGroup, FieldLabel};
use crate::components::input::Input;
use crate::dom;

/// What `SignupForm` submits: the field values at the moment of submit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signup03Form {
    pub name: String,
    pub email: String,
    pub password: String,
    pub confirm_password: String,
}

/// A field's value: the caller's signal, or a local one.
fn field(value: Option<Signal<String>>, local: Signal<String>) -> Signal<String> {
    value.unwrap_or(local)
}

/// A signup card with the passwords side by side.
#[component]
pub fn SignupForm(
    #[props(default = "Create your account".to_string())] title: String,
    #[props(default = "Enter your email below to create your account".to_string())]
    description: String,
    /// The `name` field; controlled when `Some`.
    #[props(default)]
    name: Option<Signal<String>>,
    /// The `email` field; controlled when `Some`.
    #[props(default)]
    email: Option<Signal<String>>,
    /// The `password` field; controlled when `Some`.
    #[props(default)]
    password: Option<Signal<String>>,
    /// The `confirm-password` field; controlled when `Some`.
    #[props(default)]
    confirm_password: Option<Signal<String>>,
    #[props(default)] on_submit: Option<EventHandler<Signup03Form>>,
    /// Shown under the fields as an alert.
    #[props(default)]
    error: Option<String>,
    /// Disables submit while a submit is in flight.
    #[props(default)]
    busy: bool,
    /// Sign-up providers, such as a "Continue with Google" link, drawn under
    /// the submit button. Without it none are drawn.
    #[props(default)]
    oauth: Option<Element>,
    /// Where its links go; a link left `None` is not drawn.
    #[props(default)]
    links: AuthLinks,
    #[props(default)] class: Option<String>,
) -> Element {
    let ids = use_hook(|| dom::next_id("signupform"));
    let name_local = use_signal(String::new);
    let mut name = field(name, name_local);
    let email_local = use_signal(String::new);
    let mut email = field(email, email_local);
    let password_local = use_signal(String::new);
    let mut password = field(password, password_local);
    let confirm_password_local = use_signal(String::new);
    let mut confirm_password = field(confirm_password, confirm_password_local);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if let Some(handler) = on_submit {
            handler.call(Signup03Form {
                name: name(),
                email: email(),
                password: password(),
                confirm_password: confirm_password(),
            });
        }
    };
    rsx! {
        div { class: merge("sh:flex sh:flex-col sh:gap-6", &class),
            Card {
                CardHeader { class: "sh:text-center",
                    CardTitle { class: "sh:text-xl", "{title}" }
                    CardDescription { "{description}" }
                }
                CardContent {
                    form { onsubmit: submit,
                        FieldGroup {
            Field {
                FieldLabel { html_for: "{ids}-name", "Full Name" }
                Input { id: "{ids}-name", name: "name", autocomplete: "name", value: name(), oninput: move |event: FormEvent| name.set(event.value()), r#type: "text", placeholder: "John Doe", required: true }
            }
            Field {
                FieldLabel { html_for: "{ids}-email", "Email" }
                Input { id: "{ids}-email", name: "email", autocomplete: "email", value: email(), oninput: move |event: FormEvent| email.set(event.value()), r#type: "email", placeholder: "m@example.com", required: true }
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
                            Field {
                                Button { r#type: "submit", disabled: busy, "Create Account" }
                                {oauth.clone()}
                                if let Some(href) = links.sign_in.clone() { FieldDescription { class: "sh:text-center", "Already have an account? " a { href, "Sign in" } } }
                            }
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
