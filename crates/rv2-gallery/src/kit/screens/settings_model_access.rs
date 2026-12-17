use crate::kit::Item;
use crate::kit::screens::FRAME_HEIGHT;
use dioxus::prelude::*;
use rv2_kit::screens::settings_model_access::{
    AccessLevel, ApiKey, HostingRegion, ModelEntry, ModelKind, ProviderEntry, SettingsModelAccess,
};

/// The at-rest model list: two EU-hosted providers, one global, one custom endpoint. Eurocloud is the only
/// provider with an image model, so the image selector has one choice.
fn rest_providers() -> Vec<ProviderEntry> {
    let model = |id: &str,
                 name: &str,
                 model_kind: ModelKind,
                 is_enabled: bool,
                 access_level: AccessLevel| ModelEntry {
        id: id.into(),
        display_name: name.into(),
        model_kind,
        is_enabled,
        access_level,
    };
    let provider = |id: &str,
                    name: &str,
                    hosting_region: HostingRegion,
                    model_list: Vec<ModelEntry>| ProviderEntry {
        id: id.into(),
        display_name: name.into(),
        hosting_region,
        logo_url: None,
        model_list,
    };
    vec![
        provider(
            "eurocloud",
            "Eurocloud",
            HostingRegion::Eu,
            vec![
                model(
                    "eu-chat",
                    "Euro Chat",
                    ModelKind::Chat,
                    true,
                    AccessLevel::Everyone,
                ),
                model(
                    "eu-write",
                    "Euro Writer",
                    ModelKind::Chat,
                    true,
                    AccessLevel::Engineering,
                ),
                model(
                    "eu-img",
                    "Euro Picture",
                    ModelKind::Image,
                    true,
                    AccessLevel::Admins,
                ),
            ],
        ),
        provider(
            "nordhost",
            "Nordhost",
            HostingRegion::Eu,
            vec![model(
                "nord-chat",
                "Nord Chat",
                ModelKind::Chat,
                false,
                AccessLevel::Everyone,
            )],
        ),
        provider(
            "global-host",
            "Global Host",
            HostingRegion::Global,
            vec![model(
                "gl-chat",
                "Global Chat",
                ModelKind::Chat,
                true,
                AccessLevel::Everyone,
            )],
        ),
        provider(
            "lab-endpoint",
            "Lab endpoint",
            HostingRegion::Custom,
            vec![model(
                "lab-1",
                "Lab One",
                ModelKind::Chat,
                true,
                AccessLevel::Everyone,
            )],
        ),
    ]
}

#[component]
pub fn SettingsModelAccessDemo() -> Element {
    let mut last = use_signal(|| "no save yet".to_string());
    rsx! {
        Item { slug: "settings-model-access", name: "SettingsModelAccess",
            div { class: "gl-canvas", style: FRAME_HEIGHT,
                SettingsModelAccess {
                    provider_list: rest_providers(),
                    default_chat: "auto".to_string(),
                    default_image: "eu-img".to_string(),
                    open_provider: Some("eurocloud".to_string()),
                    api_keys: vec![
                        ApiKey { provider_id: "eurocloud".into(), masked_value: "sk-…4c2a".into(), added_at: "3 Nov 2026".into() },
                        ApiKey { provider_id: "global-host".into(), masked_value: "sk-…9f1e".into(), added_at: "18 Oct 2026".into() },
                    ],
                    on_save: move |state: rv2_kit::screens::settings_model_access::ModelAccessState| last.set(format!("on_save chat={} image={}", state.default_chat, state.default_image)),
                    on_add_key: move |(provider, _value): (String, String)| last.set(format!("on_add_key {provider}")),
                }
            }
            p { class: "gl-out", "data-out": "settings-model-access", "{last()}" }
        }
    }
}
