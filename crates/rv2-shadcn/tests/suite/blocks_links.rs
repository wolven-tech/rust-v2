//! Login and signup blocks draw a link only where the caller says it goes.

use dioxus::prelude::*;
use rv2_shadcn::blocks::{
    AuthLinks, login_01, login_02, login_03, login_04, login_05, signup_01, signup_02, signup_03,
    signup_04, signup_05,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn links() -> AuthLinks {
    AuthLinks {
        home: Some("/home".into()),
        forgot_password: Some("/forgot".into()),
        sign_up: Some("/signup".into()),
        sign_in: Some("/login".into()),
        terms: Some("/terms".into()),
        privacy: Some("/privacy".into()),
    }
}

type Block = (
    &'static str,
    fn() -> Element,
    fn() -> Element,
    &'static [&'static str],
);

macro_rules! block {
    ($name:literal, $module:ident :: $root:ident, $wants:expr) => {
        (
            $name,
            || rsx! { $module::$root {} },
            || rsx! { $module::$root { links: links() } },
            $wants,
        )
    };
}

const BLOCKS: [Block; 10] = [
    block!("login-01", login_01::Login01, &["/forgot", "/signup"]),
    block!(
        "login-02",
        login_02::Login02,
        &["/home", "/forgot", "/signup"]
    ),
    block!(
        "login-03",
        login_03::Login03,
        &["/home", "/forgot", "/signup", "/terms", "/privacy"]
    ),
    block!(
        "login-04",
        login_04::Login04,
        &["/forgot", "/signup", "/terms", "/privacy"]
    ),
    block!(
        "login-05",
        login_05::Login05,
        &["/home", "/signup", "/terms", "/privacy"]
    ),
    block!("signup-01", signup_01::Signup01, &["/login"]),
    block!("signup-02", signup_02::Signup02, &["/home", "/login"]),
    block!(
        "signup-03",
        signup_03::Signup03,
        &["/home", "/login", "/terms", "/privacy"]
    ),
    block!(
        "signup-04",
        signup_04::Signup04,
        &["/login", "/terms", "/privacy"]
    ),
    block!(
        "signup-05",
        signup_05::Signup05,
        &["/home", "/login", "/terms", "/privacy"]
    ),
];

#[test]
fn without_links_no_block_draws_a_link_that_goes_nowhere() {
    for (name, bare, _, _) in BLOCKS {
        let html = render(bare);
        assert!(!html.contains(r##"href="#""##), "{name}: {html}");
        for text in [
            "Forgot your password?",
            "Sign up<",
            "Sign in<",
            "Terms of Service",
        ] {
            assert!(
                !html.contains(text),
                "{name} draws {text:?} with nowhere to go: {html}"
            );
        }
    }
}

#[test]
fn each_given_link_is_drawn_with_its_href() {
    for (name, _, with, wants) in BLOCKS {
        let html = render(with);
        for href in wants {
            assert!(
                html.contains(&format!(r#"href="{href}""#)),
                "{name} drops {href}: {html}"
            );
        }
    }
}

#[test]
fn dashboard_01_shows_the_apps_nav_and_no_demo_controls() {
    use rv2_shadcn::blocks::dashboard_01::{Dashboard01, DashboardNav, NavIcon, NavItem};
    use rv2_shadcn::blocks::sidebar_07::nav_data::User;
    let html = render(|| {
        let nav = DashboardNav {
            product: "rust-v2".into(),
            product_href: "/".into(),
            title: "Dashboard".into(),
            user: User {
                name: "ada".into(),
                email: "ada@example.test".into(),
                avatar: None,
            },
            main: vec![
                NavItem::new("Dashboard", "/", NavIcon::Dashboard).active(),
                NavItem::new("Posts", "/posts", NavIcon::List),
            ],
            documents: Vec::new(),
            secondary: Vec::new(),
            header_link: None,
            demo_controls: false,
        };
        rsx! { Dashboard01 { nav } }
    });
    for gone in [
        "Acme Inc.",
        "m@example.com",
        "Quick Create",
        "Lifecycle",
        "Data Library",
        "GitHub",
        "Get Help",
    ] {
        assert!(!html.contains(gone), "dashboard-01 still draws {gone:?}");
    }
    for wanted in ["rust-v2", "ada@example.test", r#"href="/posts""#, ">AD<"] {
        assert!(html.contains(wanted), "dashboard-01 drops {wanted:?}");
    }
    assert!(!html.contains(r##"href="#""##), "a link to #");
}

#[test]
fn dashboard_01_keeps_shadcns_demo_by_default() {
    let html = render(|| rsx! { rv2_shadcn::blocks::dashboard_01::Dashboard01 {} });
    for wanted in ["Acme Inc.", "Quick Create", "Lifecycle", "GitHub"] {
        assert!(html.contains(wanted), "the demo lost {wanted:?}");
    }
}
