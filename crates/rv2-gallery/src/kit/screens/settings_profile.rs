use crate::kit::Item;
use crate::kit::screens::{FRAME_HEIGHT, profile};
use dioxus::prelude::*;
use rv2_kit::screens::settings_profile::{ProfileRecord, SettingsProfile};

#[component]
pub fn SettingsProfileDemo() -> Element {
    let mut last = use_signal(|| "no save yet".to_string());
    rsx! {
        Item { slug: "settings-profile", name: "SettingsProfile",
            div { class: "gl-canvas", style: FRAME_HEIGHT,
                SettingsProfile {
                    profile_record: profile(),
                    role_options: vec!["Founder".to_string(), "Engineer".to_string()],
                    timezone_options: vec!["Europe/Bucharest".to_string(), "UTC".to_string()],
                    docs_href: "/components/settings-profile".to_string(),
                    on_save: move |value: ProfileRecord| last.set(format!("on_save first_name={}", value.first_name)),
                }
            }
            p { class: "gl-out", "data-out": "settings-profile", "{last()}" }
        }
    }
}
