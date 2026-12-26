//! The `LoginForm` of shadcn's `login-01` block.

use dioxus::prelude::*;

use crate::blocks::AuthLinks;

use crate::class::merge;
use crate::components::button::Button;
use crate::components::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::components::field::{Field, FieldDescription, FieldError, FieldGroup, FieldLabel};
use crate::components::input::Input;
use crate::dom;

/// What `LoginForm` submits: the field values at the moment of submit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Login01Form {
    pub email: String,
    pub password: String,
}

/// A field's value: the caller's signal, or a local one.
fn field(value: Option<Signal<String>>, local: Signal<String>) -> Signal<String> {
    value.unwrap_or(local)
}

/// A login card: email, password and an optional provider slot.
#[component]
pub fn LoginForm(
    #[props(default = "Login to your account".to_string())] title: String,
    #[props(default = "Enter your email below to login to your account".to_string())]
    description: String,
    /// The `email` field; controlled when `Some`.
    #[props(default)]
    email: Option<Signal<String>>,
    /// The `password` field; controlled when `Some`.
    #[props(default)]
    password: Option<Signal<String>>,
    #[props(default)] on_submit: Option<EventHandler<Login01Form>>,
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
    let ids = use_hook(|| dom::next_id("loginform"));
    let email_local = use_signal(String::new);
    let mut email = field(email, email_local);
    let password_local = use_signal(String::new);
    let mut password = field(password, password_local);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if let Some(handler) = on_submit {
            handler.call(Login01Form {
                email: email(),
                password: password(),
            });
        }
    };
    rsx! {
        div { class: merge("sh:flex sh:flex-col sh:gap-6", &class),
            Card {
                CardHeader {
                    CardTitle { "{title}" }
                    CardDescription { "{description}" }
                }
                CardContent {
                    form { onsubmit: submit,
                        FieldGroup {
            Field {
                FieldLabel { html_for: "{ids}-email", "Email" }
                Input { id: "{ids}-email", name: "email", autocomplete: "email", value: email(), oninput: move |event: FormEvent| email.set(event.value()), r#type: "email", placeholder: "m@example.com", required: true }
            }
            Field {
                div { class: "sh:flex sh:items-center",
                    FieldLabel { html_for: "{ids}-password", "Password" }
                    if let Some(href) = links.forgot_password.clone() { a { href, class: "sh:ml-auto sh:inline-block sh:text-sm sh:underline-offset-4 sh:hover:underline", "Forgot your password?" } }
                }
                Input { id: "{ids}-password", name: "password", autocomplete: "current-password", value: password(), oninput: move |event: FormEvent| password.set(event.value()), r#type: "password", required: true }
            }
                            if let Some(error) = error.clone() {
                                FieldError { errors: vec![error] }
                            }
                            Field {
                                Button { r#type: "submit", disabled: busy, "Login" }
                                {oauth.clone()}
                                if let Some(href) = links.sign_up.clone() { FieldDescription { class: "sh:text-center", "Don't have an account? " a { href, "Sign up" } } }
                            }
                        }
                    }
                }
            }
        }
    }
}
