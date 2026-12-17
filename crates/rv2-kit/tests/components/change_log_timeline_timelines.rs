use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::change_log_timeline::{
    Change, ChangeLogTimeline, ChangeWriter, KindStyle, KindTone, MessagePart, RowKey, flatten,
    format_utc, kind_label, kind_tone, looks_like_file, message_parts, next_row, relative_time,
};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn backticked_names_become_chips_and_extension_decides_file() {
    assert!(looks_like_file("lib.rs"));
    assert!(!looks_like_file("feature/login"));
    let parts = message_parts("touch `lib.rs` on `main`");
    assert_eq!(
        parts,
        vec![
            MessagePart::Text("touch ".into()),
            MessagePart::Name {
                name: "lib.rs".into(),
                is_file: true
            },
            MessagePart::Text(" on ".into()),
            MessagePart::Name {
                name: "main".into(),
                is_file: false
            },
        ]
    );
}

#[test]
fn unconfigured_kind_renders_neutral() {
    let overrides: BTreeMap<String, KindStyle> = BTreeMap::new();
    assert_eq!(kind_tone("mystery", &overrides), KindTone::Neutral);
    assert_eq!(kind_tone("speed", &overrides), KindTone::Neutral);
    assert_eq!(kind_label("new_capability", &overrides), "New capability");
}

#[test]
fn change_log_relative_time_and_utc_format() {
    assert_eq!(relative_time(1000, 1000 - 30), "just now");
    assert_eq!(relative_time(10_000, 10_000 - 7_200), "2 h ago");
    assert_eq!(format_utc(0), "1970-01-01 00:00 UTC");
}

pub(crate) fn change(id: &str, msg: &str, merged: Vec<Change>, in_progress: bool) -> Change {
    Change {
        change_id: id.to_string(),
        change_message: msg.to_string(),
        change_author: ChangeWriter {
            writer_name: "Ada".into(),
            is_agent: false,
            lane_color: None,
            writer_mark: None,
        },
        co_author: None,
        changed_at: None,
        change_kind: None,
        file_count: None,
        lines_added: None,
        lines_removed: None,
        change_body: None,
        merged_changes: merged,
        in_progress,
    }
}

#[test]
fn merge_folds_its_changes_until_expanded() {
    let changes = vec![change(
        "m",
        "Merge",
        vec![change("c1", "a", vec![], false)],
        false,
    )];
    let folded = flatten(&changes, &BTreeSet::new());
    assert_eq!(folded.len(), 1);
    let mut open = BTreeSet::new();
    open.insert("m".to_string());
    let expanded = flatten(&changes, &open);
    assert_eq!(expanded.len(), 2);
    assert_eq!(expanded[1].depth, 1);
}

#[test]
fn change_keyboard_moves_clamp() {
    assert_eq!(next_row(3, Some(1), RowKey::Up), Some(0));
    assert_eq!(next_row(3, Some(2), RowKey::Down), Some(2));
    assert_eq!(next_row(3, None, RowKey::End), Some(2));
}

#[test]
fn change_log_renders_in_progress_as_non_button() {
    fn app() -> Element {
        let changes = vec![change("w", "Writing the thing", vec![], true)];
        rsx! { ChangeLogTimeline { change_list: changes, current_branch: "main" } }
    }
    let html = render(app);
    assert!(html.contains("Writing…"));
    assert!(html.contains("kit-log__row is-progress"));
}
