use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::connector_settings_card::{
    ConnectorSettingsCard, ConnectorValues, discarded_enabled, mask_key, validate_site_url,
};

fn card_without_key() -> Element {
    rsx! {
        ConnectorSettingsCard {
            service_name: "Storefront",
            initial_values: ConnectorValues { is_enabled: true, ..Default::default() },
        }
    }
}

fn card_with_key() -> Element {
    rsx! {
        ConnectorSettingsCard {
            service_name: "Storefront",
            initial_values: ConnectorValues {
                is_enabled: true,
                api_key: "rv2_demo_0000000000000abc".into(),
                ..Default::default()
            },
        }
    }
}

#[test]
fn key_field_without_a_key_says_no_key_yet_and_hints_how_to_get_one() {
    let html = render(card_without_key);
    assert!(html.contains("placeholder=\"No key yet\""));
    assert!(html.contains("Generate a key to link this service."));
}

#[test]
fn key_field_with_a_key_drops_the_empty_state_hint() {
    let html = render(card_with_key);
    assert!(!html.contains("Generate a key to link this service."));
}

#[test]
fn settings_validates_scheme_and_host() {
    assert!(validate_site_url("https://shop.example/path").is_ok());
    assert!(validate_site_url("shop.example").is_err());
    assert!(validate_site_url("ftp://x.y").is_err());
    assert!(validate_site_url("https://").is_err());
    assert_eq!(mask_key("abcd1234"), "••••••••••••1234");
}

#[test]
fn settings_card_renders_enabled_switch_and_fields() {
    let html = render(
        || rsx! { rv2_kit::components::connector_settings_card::ConnectorSettingsCard { service_name: "Shop" } },
    );
    assert!(html.contains("Shop"));
    assert!(html.contains("role=\"switch\""));
}

#[test]
fn discard_reports_the_enabled_state_it_restores_only_when_it_changes() {
    let saved = ConnectorValues {
        is_enabled: true,
        ..Default::default()
    };
    let toggled_off = ConnectorValues {
        is_enabled: false,
        ..Default::default()
    };
    let url_edit = ConnectorValues {
        is_enabled: true,
        site_url: "x".into(),
        ..Default::default()
    };
    assert_eq!(discarded_enabled(&saved, &toggled_off), Some(true));
    assert_eq!(discarded_enabled(&saved, &url_edit), None);
}
