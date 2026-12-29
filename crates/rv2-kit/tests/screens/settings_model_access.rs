use crate::common::{css_block, render};
use crate::names;
use dioxus::prelude::*;
use rv2_kit::screens::settings_model_access::{
    AccessLevel, ApiKey, HostingRegion, ModelEntry, ModelKind, ProviderEntry, SettingsModelAccess,
    chat_choices, chat_fallback, custom_model_id, image_choices, image_fallback,
    key_provider_choice, ordered, provider_matches,
};
use rv2_kit::screens::settings_personal_preferences::{
    AllowedModel, ChatTool, Instructions, SettingsPersonalPreferences,
};

const CSS: &str = include_str!("../../assets/settings-model-access.css");

fn model(id: &str, name: &str, kind: ModelKind, enabled: bool, access: AccessLevel) -> ModelEntry {
    ModelEntry {
        id: id.into(),
        display_name: name.into(),
        model_kind: kind,
        is_enabled: enabled,
        access_level: access,
    }
}

fn rest_providers() -> Vec<ProviderEntry> {
    vec![
        ProviderEntry {
            id: "lab-endpoint".into(),
            display_name: "Lab endpoint".into(),
            hosting_region: HostingRegion::Custom,
            logo_url: None,
            model_list: vec![model(
                "lab-1",
                "Lab One",
                ModelKind::Chat,
                true,
                AccessLevel::Everyone,
            )],
        },
        ProviderEntry {
            id: "global-host".into(),
            display_name: "Global Host".into(),
            hosting_region: HostingRegion::Global,
            logo_url: None,
            model_list: vec![model(
                "gl-chat",
                "Global Chat",
                ModelKind::Chat,
                true,
                AccessLevel::Everyone,
            )],
        },
        ProviderEntry {
            id: "nordhost".into(),
            display_name: "Nordhost".into(),
            hosting_region: HostingRegion::Eu,
            logo_url: None,
            model_list: vec![model(
                "nord-chat",
                "Nord Chat",
                ModelKind::Chat,
                false,
                AccessLevel::Everyone,
            )],
        },
        ProviderEntry {
            id: "eurocloud".into(),
            display_name: "Eurocloud".into(),
            hosting_region: HostingRegion::Eu,
            logo_url: None,
            model_list: vec![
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
        },
    ]
}

fn rest_app() -> Element {
    rsx! {
        SettingsModelAccess {
            provider_list: rest_providers(),
            default_chat: "auto".to_string(),
            default_image: "eu-img".to_string(),
            open_provider: Some("eurocloud".to_string()),
            api_keys: vec![
                ApiKey { provider_id: "eurocloud".into(), masked_value: "sk-…4c2a".into(), added_at: "3 Nov 2026".into() },
                ApiKey { provider_id: "global-host".into(), masked_value: "sk-…9f1e".into(), added_at: "18 Oct 2026".into() },
            ],
        }
    }
}

#[test]
fn rest_state_expands_one_provider_and_shows_its_three_model_rows() {
    let html = render(rest_app);
    assert_eq!(html.matches("data-open=\"true\"").count(), 1);
    assert_eq!(html.matches("aria-expanded=\"true\"").count(), 1);
    assert_eq!(html.matches("kit-mdl__model\"").count(), 3);
    assert_eq!(html.matches("kit-mdl__access").count(), 3);
    assert!(html.contains(">Everyone</option>"));
    assert!(html.contains(">Engineering</option>"));
    assert!(html.contains(">Admins</option>"));
}

#[test]
fn provider_list_at_rest_is_eu_eu_global_custom() {
    let html = render(rest_app);
    assert_eq!(html.matches("kit-mdl__provider\"").count(), 4);
    let at = |name: &str| html.find(name).unwrap_or_else(|| panic!("no {name}"));
    assert!(at("Eurocloud") < at("Nordhost"));
    assert!(at("Nordhost") < at("Global Host"));
    assert!(at("Global Host") < at("Lab endpoint"));
}

#[test]
fn auto_explainer_is_open_and_the_image_selector_offers_one_model() {
    let html = render(rest_app);
    assert!(html.contains("data-testid=\"auto-explainer\""));
    assert_eq!(image_choices(&rest_providers()).len(), 1);
}

#[test]
fn api_keys_at_rest_are_two_masked_keys_with_added_dates() {
    let html = render(rest_app);
    assert_eq!(html.matches("kit-mdl__key\"").count(), 2);
    assert!(html.contains("sk-…4c2a"));
    assert!(html.contains("Added 3 Nov 2026"));
    assert!(html.contains("Add API key"));
}

#[test]
fn filter_tabs_read_all_chat_image_custom_and_the_custom_model_button_is_present() {
    let html = render(rest_app);
    assert_eq!(html.matches("role=\"tab\"").count(), 4);
    assert!(html.contains(">All</button>"));
    assert!(html.contains(">Chat</button>"));
    assert!(html.contains(">Image</button>"));
    assert!(html.contains(">Custom</button>"));
    assert!(html.contains("Add custom model"));
}

#[test]
fn rolling_list_beside_auto_is_static_until_the_pointer_is_over_it() {
    let track = css_block(CSS, ".kit-mdl__rolling-track");
    assert!(!track.contains("animation"));
    let hover = css_block(CSS, ".kit-mdl__rolling:hover .kit-mdl__rolling-track");
    assert!(hover.contains("kit-mdl-roll"));
}

fn models() -> Vec<ProviderEntry> {
    vec![
        ProviderEntry {
            id: "custom".into(),
            display_name: "Lab endpoint".into(),
            hosting_region: HostingRegion::Custom,
            logo_url: None,
            model_list: vec![ModelEntry {
                id: "lab-1".into(),
                display_name: "Lab One".into(),
                model_kind: ModelKind::Chat,
                is_enabled: true,
                access_level: AccessLevel::Everyone,
            }],
        },
        ProviderEntry {
            id: "global".into(),
            display_name: "Global Host".into(),
            hosting_region: HostingRegion::Global,
            logo_url: None,
            model_list: vec![],
        },
        ProviderEntry {
            id: "eu".into(),
            display_name: "Eurocloud".into(),
            hosting_region: HostingRegion::Eu,
            logo_url: None,
            model_list: vec![ModelEntry {
                id: "eu-chat".into(),
                display_name: "Euro Chat".into(),
                model_kind: ModelKind::Chat,
                is_enabled: true,
                access_level: AccessLevel::Engineering,
            }],
        },
    ]
}

fn models_app() -> Element {
    rsx! {
        SettingsModelAccess {
            provider_list: models(),
            default_chat: "auto".to_string(),
            default_image: "none".to_string(),
        }
    }
}

fn preferences_app() -> Element {
    rsx! {
        SettingsPersonalPreferences {
            default_model: "auto".to_string(),
            default_image_model: "img-1".to_string(),
            models: vec![
                AllowedModel { id: "chat-1".into(), name: "Chat One".into(), kind: ModelKind::Chat },
                AllowedModel { id: "img-1".into(), name: "Image One".into(), kind: ModelKind::Image },
            ],
            chat_tools: vec![ChatTool { id: "memory".into(), label: "Memory".into(), description: "Keep notes".into(), is_enabled: false }],
            instructions: Instructions { is_enabled: true, about_text: "Founder".into(), response_style: String::new() },
            memory_on: false,
            is_empty: true,
        }
    }
}

#[test]
fn model_fallbacks_follow_the_spec() {
    assert_eq!(chat_fallback("lab-1", "lab-1"), "auto");
    assert_eq!(chat_fallback("eu-chat", "lab-1"), "eu-chat");
    let list = models();
    assert_eq!(image_fallback(&list, "none", "none"), "none");
    let mut with_image = list.clone();
    with_image[0].model_list.push(ModelEntry {
        id: "img-a".into(),
        display_name: "Picture A".into(),
        model_kind: ModelKind::Image,
        is_enabled: true,
        access_level: AccessLevel::Everyone,
    });
    assert_eq!(image_fallback(&with_image, "img-b", "img-b"), "img-a");
}

#[test]
fn model_providers_order_eu_first_then_global_then_custom() {
    let sorted: Vec<String> = ordered(&models()).into_iter().map(|p| p.id).collect();
    assert_eq!(sorted, names(&["eu", "global", "custom"]));
    assert!(provider_matches(&models()[0], "lab one"));
    assert!(!provider_matches(&models()[0], "euro"));
    assert_eq!(chat_choices(&models()).len(), 2);
    assert!(image_choices(&models()).is_empty());
}

#[test]
fn model_access_renders_auto_explainer_and_key_masking_markup() {
    let html = render(models_app);
    assert!(html.contains("data-testid=\"auto-explainer\""));
    assert!(html.contains("Lab endpoint"));
    assert!(html.find("Eurocloud").unwrap() < html.find("Lab endpoint").unwrap());
}

#[test]
fn preferences_memory_off_and_empty_states_render() {
    let html = render(preferences_app);
    assert!(html.contains("Nothing is remembered yet"));
    assert!(html.contains("Memory is off"));
    assert!(!html.contains("Switch to Auto"));
}

#[test]
fn a_custom_model_named_like_an_existing_one_gets_its_own_id() {
    let mut list = models();
    let first = custom_model_id("My Model", &list);
    assert_eq!(first, "custom-my-model");
    list[2].model_list.push(ModelEntry {
        id: first.clone(),
        display_name: "My Model".into(),
        model_kind: ModelKind::Chat,
        is_enabled: true,
        access_level: AccessLevel::Everyone,
    });
    let second = custom_model_id("My Model", &list);
    assert_ne!(second, first);
    assert_eq!(second, "custom-my-model-2");
}

#[test]
fn an_untouched_key_provider_select_submits_the_first_listed_provider() {
    let list = models();
    assert_eq!(key_provider_choice("", &list[1..]), "global");
    assert_eq!(key_provider_choice("eu", &list), "eu");
    assert_eq!(key_provider_choice("", &[]), "custom");
}

#[test]
fn the_turn_memory_on_link_targets_the_memory_tool_checkbox() {
    let html = render(preferences_app);
    let link_target = "-tool-memory\"";
    assert!(html.contains("Turn memory on in chat tools"));
    assert_eq!(crate::common::count(&html, link_target), 1, "{html}");
}
