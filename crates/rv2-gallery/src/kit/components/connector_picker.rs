use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ConnectorPickerDemo() -> Element {
    use rv2_kit::components::connector_picker::{Connector, ConnectorLabels, ConnectorPicker};
    let mut last = use_signal(String::new);
    let conn = |id: &str, name: &str, category: &str, connected: bool| Connector {
        connector_id: id.into(),
        connector_name: name.into(),
        connector_domain: format!("{id}.example.com"),
        connector_category: category.into(),
        connector_summary: format!("Keep {name} records in step with the workspace."),
        connector_features: vec![
            "Two-way sync".into(),
            "Scheduled refresh".into(),
            "Field mapping".into(),
        ],
        connector_mark: None,
        is_connected: connected,
    };
    let mut connectors = use_signal(|| {
        vec![
            conn("files", "Files", "Storage", true),
            conn("calendar", "Calendar", "Planning", true),
            conn("mail", "Mail", "Messaging", true),
            conn("warehouse", "Warehouse", "Data", true),
            conn("drive", "Drive", "Storage", false),
            conn("planner", "Planner", "Planning", false),
            conn("chat", "Chat", "Messaging", false),
            conn("sheets", "Sheets", "Data", false),
            conn("notes", "Notes", "Storage", false),
            conn("board", "Board", "Planning", false),
        ]
    });
    rsx! {
        Item { slug: "connector-picker", name: "ConnectorPicker",
            ConnectorPicker {
                connector_list: Some(connectors()),
                product_name: "Harbor",
                label_text: ConnectorLabels {
                    explore: Some("Open settings".into()),
                    ..ConnectorLabels::default()
                },
                on_connection_change: move |(id, on): (String, bool)| {
                    last.set(format!("connection {id} {on}"));
                    connectors.with_mut(|list| {
                        for connector in list.iter_mut().filter(|c| c.connector_id == id) {
                            connector.is_connected = on;
                        }
                    });
                },
                on_explore: move |id: String| last.set(format!("explore {id}")),
            }
            div { class: "gl-out", "data-out": "connector-picker", "{last()}" }
        }
    }
}
