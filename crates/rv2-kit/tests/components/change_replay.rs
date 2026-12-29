use crate::close;
use crate::common::{count, render};
use dioxus::prelude::*;
use rv2_kit::components::change_replay::{
    ChangeEvent, ChangeReplay, ReplayAuthor, ReplayKey, clock, compact, default_axis, file_rows,
    scale_max, shown_events, split_path, step_index, totals,
};

fn replay_app() -> Element {
    rsx! {
        ChangeReplay {
            author: ReplayAuthor {
                author_id: "agent-7".into(),
                author_name: "Refactor agent".into(),
            },
        }
    }
}

#[test]
fn change_replay_legend_names_added_removed_and_baseline_swatches() {
    let html = render(replay_app);
    assert!(html.contains("kit-replay__legend"), "{html}");
    assert_eq!(count(&html, "kit-replay__key"), 3, "{html}");
    assert!(html.contains("Lines added") && html.contains("Lines removed"));
}

fn event(at: f64, file: &str, add: u32, rem: u32) -> ChangeEvent {
    ChangeEvent {
        at_offset: at,
        file_path: file.to_string(),
        lines_added: add,
        lines_removed: rem,
        line_details: vec![],
    }
}

#[test]
fn replay_totals_follow_shown_offset_and_net_is_difference() {
    let events = vec![event(10.0, "a.rs", 5, 1), event(70.0, "b.rs", 2, 4)];
    let all = totals(&events, None);
    assert_eq!((all.added, all.removed, all.net, all.files), (7, 5, 2, 2));
    let early = totals(&events, Some(30.0));
    assert_eq!((early.added, early.removed, early.files), (5, 1, 1));
    assert_eq!(shown_events(&events, Some(30.0)).len(), 1);
}

#[test]
fn replay_file_row_appears_at_first_event_and_keeps_position() {
    let events = vec![
        event(1.0, "a.rs", 1, 0),
        event(2.0, "b.rs", 1, 0),
        event(3.0, "a.rs", 1, 0),
    ];
    let rows = file_rows(&events, None);
    assert_eq!(
        rows.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(),
        vec!["a.rs", "b.rs"]
    );
    assert_eq!(file_rows(&events, Some(1.5)).len(), 1);
}

#[test]
fn replay_axis_rounds_to_minute_and_scale_covers_all_events() {
    let events = vec![event(61.0, "a", 3, 9)];
    assert!(close(default_axis(&events), 120.0));
    assert!(close(scale_max(&events), 9.0));
}

#[test]
fn replay_arrows_step_and_compact_formats() {
    assert_eq!(step_index(3, None, ReplayKey::Right), Some(0));
    assert_eq!(step_index(3, Some(2), ReplayKey::Right), Some(2));
    assert_eq!(compact(4800), "4.8k");
    assert_eq!(clock(75.0), "1:15");
    assert_eq!(
        split_path("src/lib.rs"),
        ("src/".to_string(), "lib.rs".to_string())
    );
}

#[test]
fn change_replay_renders_status_for_in_progress() {
    fn app() -> Element {
        let events = vec![event(5.0, "src/main.rs", 2, 1)];
        rsx! {
            ChangeReplay {
                author: ReplayAuthor { author_id: "agent-1".into(), author_name: "Builder".into() },
                change_events: events,
                in_progress: true,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("Editing src/main.rs"));
}

#[test]
fn a_file_with_only_removals_still_gets_a_bar() {
    fn app() -> Element {
        rsx! {
            ChangeReplay {
                author: ReplayAuthor { author_id: "agent-1".into(), author_name: "Builder".into() },
                change_events: vec![event(5.0, "a.rs", 0, 3), event(9.0, "b.rs", 0, 1)],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("width: 75.0%;"), "{html}");
    assert!(html.contains("width: 25.0%;"), "{html}");
}
