use crate::kit::{Item, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn ChangeLogTimelineDemo() -> Element {
    use rv2_kit::components::change_log_timeline::{
        Change, ChangeLogTimeline, ChangeWriter, KindStyle, Timestamp,
    };
    use std::collections::BTreeMap;
    let mut last = use_signal(String::new);
    let now = gallery_now() as i64 / 1000;
    let writer = |name: &str, agent: bool| ChangeWriter {
        writer_name: name.into(),
        is_agent: agent,
        lane_color: None,
        writer_mark: None,
    };
    let change = |id: &str, msg: &str, who: ChangeWriter, ago: i64, kind: &str| Change {
        change_id: id.into(),
        change_message: msg.into(),
        change_author: who,
        co_author: None,
        changed_at: Some(Timestamp::Epoch(now - ago)),
        change_kind: Some(kind.into()),
        file_count: None,
        lines_added: None,
        lines_removed: None,
        change_body: None,
        merged_changes: vec![],
        in_progress: false,
    };
    let sized = |mut c: Change, files: u32, added: u32, removed: u32| {
        c.file_count = Some(files);
        c.lines_added = Some(added);
        c.lines_removed = Some(removed);
        c
    };
    let mut writing = change(
        "c1",
        "Wire `retry.rs` into the sync loop",
        writer("Drafting agent", true),
        30,
        "new_capability",
    );
    writing.in_progress = true;
    let mut schema = sized(
        change(
            "c2",
            "Add `cursor.toml` schema",
            writer("Ines", false),
            240,
            "new_capability",
        ),
        4,
        88,
        3,
    );
    schema.co_author = Some(writer("Drafting agent", true));
    schema.change_body = Some("Per-branch cursor retention and the resume position.".into());
    let mut merge = change(
        "m1",
        "`sync-cursor/retry`",
        writer("Marek", false),
        900,
        "merge",
    );
    merge.merged_changes = vec![
        sized(
            change(
                "m1a",
                "Spread retries with jitter",
                writer("Marek", false),
                1000,
                "correction",
            ),
            1,
            6,
            2,
        ),
        sized(
            change(
                "m1b",
                "Cap total retry time",
                writer("Ines", false),
                1100,
                "correction",
            ),
            1,
            9,
            1,
        ),
        sized(
            change(
                "m1c",
                "Log each attempt",
                writer("Drafting agent", true),
                1200,
                "documentation",
            ),
            2,
            40,
            0,
        ),
    ];
    let changes = vec![
        writing,
        schema,
        merge,
        sized(
            change(
                "c3",
                "Pin `build.lock` in CI",
                writer("Marek", false),
                3600,
                "housekeeping",
            ),
            1,
            5,
            1,
        ),
        sized(
            change(
                "c4",
                "Draft the cursor notes",
                writer("Ines", false),
                7200,
                "documentation",
            ),
            3,
            120,
            0,
        ),
        sized(
            change(
                "c5",
                "Fix `sync.rs` race on resume",
                writer("Marek", false),
                18_000,
                "correction",
            ),
            2,
            9,
            4,
        ),
        sized(
            change(
                "c6",
                "Start `sync-cursor` scaffold",
                writer("Ines", false),
                172_800,
                "new_capability",
            ),
            7,
            210,
            0,
        ),
    ];
    let configured = |color: &str| KindStyle {
        label: None,
        color: Some(color.into()),
    };
    let mut kinds = BTreeMap::new();
    kinds.insert("new_capability".to_string(), configured("var(--kit-id-1)"));
    kinds.insert("correction".to_string(), configured("var(--kit-series-3)"));
    kinds.insert("documentation".to_string(), configured("var(--kit-id-3)"));
    let short_history = vec![
        sized(
            change(
                "s1",
                "Pin `Cargo.lock` in CI",
                writer("Ben", false),
                3600,
                "housekeeping",
            ),
            1,
            5,
            1,
        ),
        change(
            "s2",
            "Start `ledger-sync` scaffold",
            writer("Ada", false),
            172_800,
            "new_capability",
        ),
    ];
    let mut open_id = use_signal(|| Option::<String>::None);
    let mut expanded = use_signal(|| vec!["m1".to_string()]);
    rsx! {
        Item { slug: "change-log-timeline", name: "ChangeLogTimeline",
            ChangeLogTimeline {
                change_list: changes,
                current_branch: "sync-cursor",
                now_secs: now,
                release_tag: Some("rc 3".to_string()),
                has_older: true,
                kind_overrides: kinds,
                open_change_id: open_id(),
                on_open_change: move |id: Option<String>| {
                    last.set(format!("open {id:?}"));
                    open_id.set(id);
                },
                expanded_merge_ids: Some(expanded()),
                on_merge_expand_change: move |ids: Vec<String>| expanded.set(ids),
            }
            div { class: "gl-out", "data-out": "change-log-timeline", "{last()}" }
        }
        Item { slug: "change-log-timeline-branches", name: "ChangeLogTimeline",
            ChangeLogTimeline {
                change_list: short_history,
                branch_names: vec!["ledger-sync".to_string(), "main".to_string()],
                current_branch: "main",
                now_secs: now,
            }
        }
    }
}
