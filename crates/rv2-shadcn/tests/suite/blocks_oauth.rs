//! The login and signup blocks draw sign-in providers only through their
//! `oauth` slot: without it there is no provider button that goes nowhere.

use dioxus::prelude::*;
use rv2_shadcn::blocks::{
    login_01, login_02, login_03, login_04, login_05, signup_01, signup_02, signup_03, signup_04,
    signup_05,
};

type Block = (&'static str, fn() -> Element, fn() -> Element);

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn provider() -> Element {
    rsx! { a { href: "/auth/oauth/google/start", "Continue with Google" } }
}

const PROVIDERS: &[&str] = &["Google", "Apple", "GitHub", "Meta"];
const SEPARATORS: &[&str] = &["Or continue with", ">Or<"];

macro_rules! block {
    ($name:literal, $module:ident :: $root:ident) => {
        (
            $name,
            || rsx! { $module::$root {} },
            || rsx! { $module::$root { oauth: provider() } },
        )
    };
}

const BLOCKS: [Block; 10] = [
    block!("login-01", login_01::Login01),
    block!("login-02", login_02::Login02),
    block!("login-03", login_03::Login03),
    block!("login-04", login_04::Login04),
    block!("login-05", login_05::Login05),
    block!("signup-01", signup_01::Signup01),
    block!("signup-02", signup_02::Signup02),
    block!("signup-03", signup_03::Signup03),
    block!("signup-04", signup_04::Signup04),
    block!("signup-05", signup_05::Signup05),
];

#[test]
fn without_an_oauth_slot_no_block_draws_a_provider_or_its_separator() {
    for (name, bare, _) in BLOCKS {
        let html = render(bare);
        for provider in PROVIDERS {
            assert!(
                !html.contains(provider),
                "{name} draws a {provider} provider: {html}"
            );
        }
        for separator in SEPARATORS {
            assert!(
                !html.contains(separator),
                "{name} draws `{separator}`: {html}"
            );
        }
    }
}

#[test]
fn the_oauth_slot_is_drawn_in_every_block() {
    for (name, _, with) in BLOCKS {
        let html = render(with);
        assert!(
            html.contains(r#"href="/auth/oauth/google/start""#),
            "{name} drops its oauth slot: {html}"
        );
        assert_eq!(
            html.matches("Continue with Google").count(),
            1,
            "{name}: {html}"
        );
    }
}
