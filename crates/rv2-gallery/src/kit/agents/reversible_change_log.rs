use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn ReversibleChangeLogDemo() -> Element {
    use rv2_kit::agents::reversible_change_log::{
        ChangeRow, ReversibleChangeLog, RowState, ValueChange,
    };
    let _ = RowState::Applied;
    let mut last = use_signal(String::new);
    let mut reverted = use_signal(|| vec!["c1".to_string()]);
    let mut at_rest_reverted = use_signal(Vec::<String>::new);
    let price = ChangeRow {
        row_key: "c5".into(),
        verb_label: "Updated".into(),
        target_label: Some("price table".into()),
        system_label: "Sheets".into(),
        system_mark: None,
        happened_at_ms: NOW_MS - 300_000,
        value_change: Some(ValueChange {
            from_text: "$19".into(),
            to_text: "$24".into(),
        }),
        summary_line: None,
        reversible: true,
        built_on_keys: vec![],
    };
    let rename = ChangeRow {
        row_key: "c1".into(),
        verb_label: "Renamed".into(),
        target_label: Some("Q3 plan".into()),
        system_label: "Docs".into(),
        system_mark: None,
        happened_at_ms: NOW_MS - 10_800_000,
        value_change: Some(ValueChange {
            from_text: "Q3 draft".into(),
            to_text: "Q3 plan".into(),
        }),
        summary_line: None,
        reversible: true,
        built_on_keys: vec![],
    };
    let at_rest = vec![price.clone(), rename.clone()];
    let branched = vec![
        price,
        ChangeRow {
            row_key: "c4".into(),
            verb_label: "Sent".into(),
            target_label: Some("Invoice 204".into()),
            system_label: "Mail".into(),
            system_mark: None,
            happened_at_ms: NOW_MS - 1_800_000,
            value_change: None,
            summary_line: Some("To accounts@acme.test".into()),
            reversible: false,
            built_on_keys: vec![],
        },
        ChangeRow {
            row_key: "c3".into(),
            verb_label: "Deleted".into(),
            target_label: Some("old-export.csv".into()),
            system_label: "Drive".into(),
            system_mark: None,
            happened_at_ms: NOW_MS - 5_400_000,
            value_change: None,
            summary_line: Some("Moved to trash".into()),
            reversible: true,
            built_on_keys: vec![],
        },
        rename,
    ];
    rsx! {
        Item { slug: "reversible-change-log", name: "ReversibleChangeLog",
            ReversibleChangeLog {
                change_rows: at_rest,
                actor_label: Some("Agent".to_string()),
                clock_ms: Some(gallery_now()),
                reverted_keys: Some(at_rest_reverted()),
                on_revert: move |k: Vec<String>| {
                    last.set(format!("revert {}", k.join(",")));
                    at_rest_reverted.with_mut(|list| list.extend(k));
                },
                on_reapply: move |k: Vec<String>| {
                    last.set(format!("reapply {}", k.join(",")));
                    at_rest_reverted.with_mut(|list| list.retain(|key| !k.contains(key)));
                },
            }
            div { class: "gl-out", "data-out": "reversible-change-log", "{last()}" }
        }
        Item { slug: "reversible-change-log-branched", name: "ReversibleChangeLog",
            ReversibleChangeLog {
                change_rows: branched,
                actor_label: Some("Agent".to_string()),
                clock_ms: Some(gallery_now()),
                reverted_keys: Some(reverted()),
                on_revert: move |k: Vec<String>| {
                    last.set(format!("revert {}", k.join(",")));
                    reverted.with_mut(|list| list.extend(k));
                },
                on_reapply: move |k: Vec<String>| {
                    last.set(format!("reapply {}", k.join(",")));
                    reverted.with_mut(|list| list.retain(|key| !k.contains(key)));
                },
            }
            div { class: "gl-out", "data-out": "reversible-change-log-branched", "{last()}" }
        }
    }
}
