use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ContextFillGridDemo() -> Element {
    use rv2_kit::components::context_fill_grid::{
        ContextFillGrid, ContextItem, ContextPart, FooterAction,
    };
    use rv2_kit::components::series_trend_chart::SeriesTone;
    let mut last = use_signal(String::new);
    let parts = vec![
        ContextPart {
            part_key: "sys".into(),
            part_name: "System prompt".into(),
            token_count: Some(3_200.0),
            sub_items: vec![ContextItem {
                item_key: "rules".into(),
                item_name: "Rules".into(),
                item_tokens: 2_000.0,
            }],
            is_locked: true,
            can_compact: false,
            part_color: Some(SeriesTone::Muted),
        },
        ContextPart {
            part_key: "docs".into(),
            part_name: "Documents".into(),
            token_count: Some(48_000.0),
            sub_items: vec![
                ContextItem {
                    item_key: "spec".into(),
                    item_name: "spec.md".into(),
                    item_tokens: 30_000.0,
                },
                ContextItem {
                    item_key: "notes".into(),
                    item_name: "notes.md".into(),
                    item_tokens: 18_000.0,
                },
            ],
            is_locked: false,
            can_compact: true,
            part_color: Some(SeriesTone::Warn),
        },
        ContextPart {
            part_key: "tools".into(),
            part_name: "Tool results".into(),
            token_count: Some(21_500.0),
            sub_items: vec![
                ContextItem {
                    item_key: "search".into(),
                    item_name: "Web search".into(),
                    item_tokens: 14_000.0,
                },
                ContextItem {
                    item_key: "sql".into(),
                    item_name: "SQL result".into(),
                    item_tokens: 7_500.0,
                },
            ],
            is_locked: false,
            can_compact: true,
            part_color: Some(SeriesTone::Ok),
        },
        ContextPart {
            part_key: "chat".into(),
            part_name: "Conversation".into(),
            token_count: Some(36_000.0),
            sub_items: vec![],
            is_locked: false,
            can_compact: true,
            part_color: Some(SeriesTone::Ink),
        },
    ];
    rsx! {
        Item { slug: "context-fill-grid", name: "ContextFillGrid",
            ContextFillGrid {
                part_list: parts,
                window_size: 200_000.0,
                model_name: "Model A",
                panel_title: "Context usage",
                on_item_remove: move |(p, i): (String, String)| last.set(format!("remove {p}/{i}")),
                on_compact_request: move |p: String| last.set(format!("compact {p}")),
                footer_action: Some(FooterAction { action_text: "Manage context".into(), on_activate: EventHandler::new(move |_| last.set("manage".into())) }),
            }
            div { class: "gl-out", "data-out": "context-fill-grid", "{last()}" }
        }
    }
}
