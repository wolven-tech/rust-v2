use crate::kit::Item;
use crate::kit::screens::FRAME_HEIGHT;
use dioxus::prelude::*;
use rv2_kit::screens::settings_model_access::ModelKind;
use rv2_kit::screens::settings_personal_preferences::{
    AllowedModel, ChatTool, Instructions, Memory, SettingsPersonalPreferences, Theme,
};

#[component]
pub fn SettingsPersonalPreferencesDemo() -> Element {
    let mut last = use_signal(|| "no save yet".to_string());
    rsx! {
        Item { slug: "settings-personal-preferences", name: "SettingsPersonalPreferences",
            div { class: "gl-canvas", style: FRAME_HEIGHT,
                SettingsPersonalPreferences {
                    default_model: "auto".to_string(),
                    default_image_model: "img-1".to_string(),
                    models: vec![
                        AllowedModel { id: "chat-1".into(), name: "Chat One".into(), kind: ModelKind::Chat },
                        AllowedModel { id: "img-1".into(), name: "Image One".into(), kind: ModelKind::Image },
                    ],
                    language: "English".to_string(),
                    theme: Theme::System,
                    chat_tools: vec![
                        ChatTool { id: "search".into(), label: "Web search".into(), description: "Look things up".into(), is_enabled: true },
                        ChatTool { id: "memory".into(), label: "Memory".into(), description: "Keep useful notes".into(), is_enabled: true },
                        ChatTool { id: "images".into(), label: "Image generation".into(), description: "Make pictures".into(), is_enabled: false },
                    ],
                    instructions: Instructions { is_enabled: true, about_text: "I run a small product team.".into(), response_style: "Short, plain sentences.".into() },
                    memories: vec![Memory { id: "k1".into(), text: "Prefers weekly reviews on Monday.".into(), saved_at: "2 Nov 2026".into() }],
                    memory_on: true,
                    on_save: move |prefs: rv2_kit::screens::settings_personal_preferences::Preferences| last.set(format!("on_save theme={} memories={}", prefs.theme.as_str(), prefs.memories.len())),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                }
            }
            p { class: "gl-out", "data-out": "settings-personal-preferences", "{last()}" }
        }
    }
}
