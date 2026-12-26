//! The `LoginForm` of shadcn's `login-03` block.

use dioxus::prelude::*;

use crate::blocks::AuthLinks;

use crate::class::merge;
use crate::components::button::Button;
use crate::components::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::components::field::{
    Field, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldSeparator,
};
use crate::components::input::Input;
use crate::dom;

/// What `LoginForm` submits: the field values at the moment of submit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Login03Form {
    pub email: String,
    pub password: String,
}

/// A field's value: the caller's signal, or a local one.
fn field(value: Option<Signal<String>>, local: Signal<String>) -> Signal<String> {
    value.unwrap_or(local)
}

/// A login card with an optional provider slot above the email form.
#[component]
pub fn LoginForm(
    #[props(default = "Welcome back".to_string())] title: String,
    #[props(default = "Login with your email and password".to_string())] description: String,
    /// The `email` field; controlled when `Some`.
    #[props(default)]
    email: Option<Signal<String>>,
    /// The `password` field; controlled when `Some`.
    #[props(default)]
    password: Option<Signal<String>>,
    #[props(default)] on_submit: Option<EventHandler<Login03Form>>,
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
            handler.call(Login03Form {
                email: email(),
                password: password(),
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
                            if let Some(oauth) = oauth.clone() {
                                Field { {oauth} }
                                FieldSeparator { class: "sh:*:data-[slot=field-separator-content]:bg-card", "Or continue with" }
                            }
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
                                if let Some(href) = links.sign_up.clone() { FieldDescription { class: "sh:text-center", "Don't have an account? " a { href, "Sign up" } } }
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
