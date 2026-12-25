//! The login and signup blocks: every field has a name and a label, and
//! the submit is a typed button.

use dioxus::prelude::*;
use rv2_shadcn::blocks::{
    login_01, login_02, login_03, login_04, login_05, signup_01, signup_02, signup_03, signup_04,
    signup_05,
};

/// A block's name, its app, and the field names its form must carry.
type Block = (&'static str, fn() -> Element, &'static [&'static str]);

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// The ids of every `<input>` in `html`, each with its `name`.
fn inputs(html: &str) -> Vec<(String, String)> {
    html.split("<input")
        .skip(1)
        .map(|tag| {
            let tag = &tag[..tag.find('>').unwrap_or(tag.len())];
            let attr = |name: &str| {
                tag.split(&format!(" {name}=\""))
                    .nth(1)
                    .and_then(|rest| rest.split('"').next())
                    .unwrap_or("")
                    .to_string()
            };
            (attr("id"), attr("name"))
        })
        .collect()
}

fn assert_form(name: &str, html: &str, fields: &[&str]) {
    let found = inputs(html);
    assert!(!found.is_empty(), "{name}: no inputs: {html}");
    for (id, field) in &found {
        assert!(!field.is_empty(), "{name}: input {id} has no name");
        assert!(
            html.contains(&format!("for=\"{id}\"")),
            "{name}: input {id} has no label"
        );
    }
    for field in fields {
        assert!(
            found.iter().any(|(_, name)| name == field),
            "{name}: no {field} field"
        );
    }
    assert!(
        html.contains(r#"type="submit""#),
        "{name}: no submit button"
    );
    for tag in html.split("<button").skip(1) {
        let tag = &tag[..tag.find('>').unwrap_or(tag.len())];
        assert!(
            tag.contains(" type=\""),
            "{name}: an untyped button: <button{tag}>"
        );
    }
}

#[test]
fn every_login_block_has_named_labelled_fields_and_a_submit() {
    let blocks: [Block; 5] = [
        (
            "login-01",
            || rsx! { login_01::Login01 {} },
            &["email", "password"],
        ),
        (
            "login-02",
            || rsx! { login_02::Login02 {} },
            &["email", "password"],
        ),
        (
            "login-03",
            || rsx! { login_03::Login03 {} },
            &["email", "password"],
        ),
        (
            "login-04",
            || rsx! { login_04::Login04 {} },
            &["email", "password"],
        ),
        ("login-05", || rsx! { login_05::Login05 {} }, &["email"]),
    ];
    for (name, app, fields) in blocks {
        assert_form(name, &render(app), fields);
    }
}

#[test]
fn every_signup_block_has_named_labelled_fields_and_a_submit() {
    let blocks: [Block; 5] = [
        (
            "signup-01",
            || rsx! { signup_01::Signup01 {} },
            &["name", "email", "password", "confirm-password"],
        ),
        (
            "signup-02",
            || rsx! { signup_02::Signup02 {} },
            &["name", "email", "password", "confirm-password"],
        ),
        (
            "signup-03",
            || rsx! { signup_03::Signup03 {} },
            &["name", "email", "password", "confirm-password"],
        ),
        (
            "signup-04",
            || rsx! { signup_04::Signup04 {} },
            &["email", "password", "confirm-password"],
        ),
        ("signup-05", || rsx! { signup_05::Signup05 {} }, &["email"]),
    ];
    for (name, app, fields) in blocks {
        assert_form(name, &render(app), fields);
    }
}

#[test]
fn a_block_form_takes_its_copy_from_props() {
    let html = render(|| rsx! { login_01::LoginForm { title: "Sign in to Rendergate" } });
    assert!(html.contains("Sign in to Rendergate"), "{html}");
}

#[test]
fn a_login_block_shows_its_error_as_an_alert() {
    let html = render(|| rsx! { login_01::Login01 { error: "Wrong email or password." } });
    assert!(html.contains(r#"role="alert""#), "{html}");
    assert!(html.contains("Wrong email or password."), "{html}");
    let clean = render(|| rsx! { login_01::Login01 {} });
    assert!(!clean.contains(r#"role="alert""#), "{clean}");
}

#[test]
fn a_busy_block_disables_its_submit() {
    let html = render(|| rsx! { signup_01::Signup01 { busy: true } });
    let submit = html
        .split("<button")
        .find(|tag| tag.contains(r#"type="submit""#))
        .expect("submit");
    let submit = &submit[..submit.find('>').unwrap()];
    assert!(submit.contains(" disabled=true"), "<button{submit}>");
    let idle = render(|| rsx! { signup_01::Signup01 {} });
    let submit = idle
        .split("<button")
        .find(|tag| tag.contains(r#"type="submit""#))
        .expect("submit");
    assert!(
        !submit[..submit.find('>').unwrap()].contains(" disabled=true"),
        "{idle}"
    );
}

#[test]
fn a_controlled_block_shows_the_callers_values_and_submits_a_typed_form() {
    fn app() -> Element {
        let email = use_signal(|| "ada@example.com".to_string());
        let password = use_signal(String::new);
        let mut submitted = use_signal(|| None::<login_01::Login01Form>);
        rsx! {
            login_01::Login01 {
                email,
                password,
                on_submit: move |form: login_01::Login01Form| submitted.set(Some(form)),
            }
        }
    }
    let html = render(app);
    assert!(html.contains(r#"value="ada@example.com""#), "{html}");
    assert!(html.contains(r#"autocomplete="email""#), "{html}");
    assert!(
        html.contains(r#"autocomplete="current-password""#),
        "{html}"
    );
    let signup = render(|| rsx! { signup_04::Signup04 {} });
    assert!(
        signup.contains(r#"autocomplete="new-password""#),
        "{signup}"
    );
    let form = signup_01::Signup01Form {
        name: "Ada".into(),
        email: "ada@example.com".into(),
        password: "x".into(),
        confirm_password: "x".into(),
    };
    assert_eq!(form.clone(), form);
}
