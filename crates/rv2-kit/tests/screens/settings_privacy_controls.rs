use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::settings_privacy_controls::{
    CookieChoices, Session, SettingsPrivacyControls, SharedChat, Visibility, empty_scope_message,
    in_scope,
};

fn privacy_app() -> Element {
    rsx! {
        SettingsPrivacyControls {
            ad_measurement: false,
            product_analytics: true,
            training_on_chats: false,
            cookies: CookieChoices { essential: true, optional: vec![] },
            product_email: true,
            sessions: vec![
                Session { id: "s-here".into(), device_label: "MacBook".into(), place: "Bucharest".into(), last_active: "now".into(), is_current: true },
                Session { id: "s-phone".into(), device_label: "iPhone".into(), place: "Cluj".into(), last_active: "1 day ago".into(), is_current: false },
            ],
            shared_chats: vec![SharedChat {
                id: "c1".into(),
                chat_title: "Roadmap".into(),
                visibility: Visibility::Workspace,
                shared_at: "2026-11-02".into(),
                view_count: 12,
                link: "https://example.com/c1".into(),
            }],
        }
    }
}

#[test]
fn privacy_scope_and_empty_messages() {
    let chat = SharedChat {
        id: "c".into(),
        chat_title: "t".into(),
        visibility: Visibility::Public,
        shared_at: "d".into(),
        view_count: 0,
        link: "l".into(),
    };
    assert!(in_scope(&chat, Visibility::Public));
    assert!(!in_scope(&chat, Visibility::Workspace));
    assert_eq!(
        empty_scope_message(Visibility::Public),
        "No public links are open."
    );
}

#[test]
fn privacy_marks_the_current_device_and_offers_sign_out_elsewhere() {
    let html = render(privacy_app);
    assert!(html.contains("This device"));
    assert!(html.contains("aria-label=\"Sign out iPhone\""));
    assert!(!html.contains("aria-label=\"Sign out MacBook\""));
    assert!(html.contains("Copy link to Roadmap"));
}
