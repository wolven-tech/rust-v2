use crate::kit::Item;
use crate::kit::screens::FRAME_HEIGHT;
use dioxus::prelude::*;
use rv2_kit::screens::settings_privacy_controls::{
    CookieChoices, Session, SettingsPrivacyControls, SharedChat, Visibility,
};

#[component]
pub fn SettingsPrivacyControlsDemo() -> Element {
    let mut last = use_signal(|| "no action yet".to_string());
    let mut saved = use_signal(|| "no save yet".to_string());
    rsx! {
        Item { slug: "settings-privacy-controls", name: "SettingsPrivacyControls",
            div { class: "gl-canvas", style: FRAME_HEIGHT,
                SettingsPrivacyControls {
                    ad_measurement: false,
                    product_analytics: true,
                    training_on_chats: false,
                    cookies: CookieChoices { essential: true, optional: vec!["Preferences".into()] },
                    product_email: true,
                    sessions: vec![
                        Session { id: "s1".into(), device_label: "MacBook Pro".into(), place: "Cluj-Napoca".into(), last_active: "now".into(), is_current: true },
                        Session { id: "s2".into(), device_label: "iPhone".into(), place: "Bucharest".into(), last_active: "yesterday".into(), is_current: false },
                    ],
                    shared_chats: vec![
                        SharedChat { id: "c1".into(), chat_title: "Q4 roadmap".into(), visibility: Visibility::Workspace, shared_at: "5 Nov 2026".into(), view_count: 4, link: "https://example.com/c1".into() },
                        SharedChat { id: "c2".into(), chat_title: "Launch notes".into(), visibility: Visibility::Public, shared_at: "9 Nov 2026".into(), view_count: 31, link: "https://example.com/c2".into() },
                    ],
                    on_save: move |values: rv2_kit::screens::settings_privacy_controls::PrivacyValues| saved.set(format!("on_save sessions={} links={}", values.sessions.len(), values.shared_chats.len())),
                    on_sign_out_session: move |id: String| last.set(format!("on_sign_out_session {id}")),
                    on_sign_out_others: move |_| last.set("on_sign_out_others".to_string()),
                    on_stop_share: move |id: String| last.set(format!("on_stop_share {id}")),
                    on_copy_link: move |id: String| last.set(format!("on_copy_link {id}")),
                    on_export: move |_| last.set("on_export".to_string()),
                    on_delete_chats: move |_| last.set("on_delete_chats".to_string()),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                }
            }
            p { class: "gl-out", "data-out": "settings-privacy-controls", "{last()} / {saved()}" }
        }
    }
}
