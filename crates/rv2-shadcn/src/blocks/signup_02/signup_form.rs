//! The `SignupForm` of shadcn's `signup-02` block.

use dioxus::prelude::*;

use crate::blocks::AuthLinks;

use crate::class::merge;
use crate::components::button::Button;
use crate::components::field::{
    Field, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldSeparator,
};
use crate::components::input::Input;
use crate::dom;

/// What `SignupForm` submits: the field values at the moment of submit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signup02Form {
    pub name: String,
    pub email: String,
    pub password: String,
    pub confirm_password: String,
}

/// A field's value: the caller's signal, or a local one.
fn field(value: Option<Signal<String>>, local: Signal<String>) -> Signal<String> {
    value.unwrap_or(local)
}

/// A signup form with an optional provider slot, for a split page.
#[component]
pub fn SignupForm(
    #[props(default = "Create your account".to_string())] title: String,
    #[props(default = "Fill in the form below to create your account".to_string())]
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
    #[props(default)] on_submit: Option<EventHandler<Signup02Form>>,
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
            handler.call(Signup02Form {
                name: name(),
                email: email(),
                password: password(),
                confirm_password: confirm_password(),
            });
        }
    };
    rsx! {
        form { class: merge("sh:flex sh:flex-col sh:gap-6", &class), onsubmit: submit,
            FieldGroup {
                div { class: "sh:flex sh:flex-col sh:items-center sh:gap-1 sh:text-center",
                    h1 { class: "sh:text-2xl sh:font-bold", "{title}" }
                    p { class: "sh:text-sm sh:text-balance sh:text-muted-foreground", "{description}" }
                }
            Field {
                FieldLabel { html_for: "{ids}-name", "Full Name" }
                Input { id: "{ids}-name", name: "name", autocomplete: "name", value: name(), oninput: move |event: FormEvent| name.set(event.value()), r#type: "text", placeholder: "John Doe", required: true }
            }
            Field {
                FieldLabel { html_for: "{ids}-email", "Email" }
                Input { id: "{ids}-email", name: "email", autocomplete: "email", value: email(), oninput: move |event: FormEvent| email.set(event.value()), r#type: "email", placeholder: "m@example.com", required: true }
                FieldDescription { "We'll use this to contact you. We will not share your email with anyone else." }
            }
            Field {
                FieldLabel { html_for: "{ids}-password", "Password" }
                Input { id: "{ids}-password", name: "password", autocomplete: "new-password", value: password(), oninput: move |event: FormEvent| password.set(event.value()), r#type: "password", required: true }
                FieldDescription { "Must be at least 8 characters long." }
            }
            Field {
                FieldLabel { html_for: "{ids}-confirm-password", "Confirm Password" }
                Input { id: "{ids}-confirm-password", name: "confirm-password", autocomplete: "new-password", value: confirm_password(), oninput: move |event: FormEvent| confirm_password.set(event.value()), r#type: "password", required: true }
                FieldDescription { "Please confirm your password." }
            }
                if let Some(error) = error.clone() {
                    FieldError { errors: vec![error] }
                }
                Field { Button { r#type: "submit", disabled: busy, "Create Account" } }
                if oauth.is_some() {
                    FieldSeparator { "Or continue with" }
                }
                Field {
                    {oauth.clone()}
                    if let Some(href) = links.sign_in.clone() { FieldDescription { class: "sh:px-6 sh:text-center", "Already have an account? " a { href, "Sign in" } } }
                }
            }
        }
    }
}
