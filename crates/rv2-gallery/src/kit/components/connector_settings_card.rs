use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ConnectorSettingsCardDemo() -> Element {
    use rv2_kit::components::connector_settings_card::{ConnectorSettingsCard, ConnectorValues};
    let mut last = use_signal(String::new);
    rsx! {
        Item { slug: "connector-settings-card", name: "ConnectorSettingsCard",
            ConnectorSettingsCard {
                service_name: "Analytics",
                item_count: Some(3),
                subtitle_text: "Sends events to the analytics workspace",
                site_url_hint: "https://your-site.example",
                time_zone_options: vec!["UTC".to_string(), "Europe/Berlin".to_string()],
                initial_values: ConnectorValues { is_enabled: true, site_url: "https://app.example".into(), time_zone: "UTC".into(), api_key: String::new() },
                on_save: move |v: ConnectorValues| last.set(format!("save {} enabled={}", v.site_url, v.is_enabled)),
                on_enabled_change: move |on: bool| last.set(format!("enabled {on}")),
            }
            div { class: "gl-out", "data-out": "connector-settings-card", "{last()}" }
        }
    }
}
