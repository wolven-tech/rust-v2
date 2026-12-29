use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::agent_action_log::{
    Actor, AgentActionLog, AppRecord, StepFilter, StepRecord, UndoState, ago_text, clock_text,
    day_heading, move_index as log_move, undo_state,
};

const MINUTE: u64 = 60_000;

const NOW: u64 = 1_795_219_200_000 + (16 * 60 + 42) * MINUTE;

fn step(id: &str, occurred_at: u64, sentence: &str) -> StepRecord {
    StepRecord {
        id: id.into(),
        occurred_at,
        app_id: "mail".into(),
        sentence: sentence.into(),
        task_name: Some("Weekly update".into()),
        actor: Actor::Automatic,
        rule_label: None,
        approved_at: None,
        detail_rows: vec![],
        preview_lines: vec![],
        undo_window: None,
        final_reason: None,
        is_undone: false,
        undone_at: None,
        cost_label: None,
    }
}

fn apps() -> Vec<AppRecord> {
    vec![AppRecord {
        id: "mail".into(),
        entry_name: "Mail".into(),
        account: Some("dana@acme.example".into()),
        mark: None,
    }]
}

fn two_day_app() -> Element {
    let steps = vec![
        step("a", NOW - 12 * MINUTE, "Sent one"),
        step("b", NOW - 40 * MINUTE, "Sent two"),
        step("c", NOW - 24 * 60 * MINUTE - 5 * MINUTE, "Sent three"),
    ];
    rsx! {
        AgentActionLog { app_list: apps(), step_list: steps, selected_step_id: Some("a".to_string()), clock_ms: Some(NOW) }
    }
}

#[test]
fn relative_times_read_in_minutes_then_hours() {
    assert_eq!(ago_text(NOW, NOW - 12 * MINUTE), "12 minutes ago");
    assert_eq!(ago_text(NOW, NOW - 14 * MINUTE), "14 minutes ago");
    assert_eq!(ago_text(NOW, NOW - 90 * MINUTE), "1 hour ago");
    assert_eq!(ago_text(NOW, NOW - 200 * MINUTE), "3 hours ago");
    assert_eq!(ago_text(NOW, NOW), "just now");
}

#[test]
fn each_day_heading_carries_the_count_of_rows_under_it() {
    let html = render(two_day_app);
    assert_eq!(html.matches("class=\"kit-al__day\"").count(), 2);
    assert!(html.contains("<span class=\"kit-al__daycount\">2</span>"));
    assert!(html.contains("<span class=\"kit-al__daycount\">1</span>"));
}

#[test]
fn the_open_step_panel_lists_its_sections_in_order() {
    let html = render(two_day_app);
    let order = ["Content", "Authority", "Reversal"];
    let positions: Vec<usize> = order
        .iter()
        .map(|title| {
            html.find(&format!("kit-al__section-title\">{title}<"))
                .unwrap_or(usize::MAX)
        })
        .collect();
    assert!(positions.iter().all(|p| *p != usize::MAX), "{positions:?}");
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(html.contains("kit-al__tab-close"));
}

#[test]
fn every_row_puts_its_actor_and_task_on_line_two() {
    let html = render(two_day_app);
    assert_eq!(html.matches("kit-al__meta2").count(), 3);
}

#[test]
fn undo_is_available_until_the_window_closes() {
    use rv2_kit::screens::agent_action_log::{Actor, StepRecord, UndoWindow};
    let step = StepRecord {
        id: "s".to_string(),
        occurred_at: 0,
        app_id: "a".to_string(),
        sentence: "Sent a reply".to_string(),
        task_name: None,
        actor: Actor::Automatic,
        rule_label: None,
        approved_at: None,
        detail_rows: vec![],
        preview_lines: vec![],
        undo_window: Some(UndoWindow {
            available_until: 1_000,
            entry_description: "delete the reply".to_string(),
        }),
        final_reason: None,
        is_undone: false,
        undone_at: None,
        cost_label: None,
    };
    assert_eq!(undo_state(&step, 500), UndoState::Available);
    assert_eq!(undo_state(&step, 1_500), UndoState::Expired);
    assert!(!StepFilter::Undone.admits(&step));
}

#[test]
fn action_log_day_headings_and_clock_text() {
    let day = 86_400_000u64;
    assert_eq!(day_heading(3 * day, 3 * day + 1), "Today");
    assert_eq!(day_heading(3 * day, 2 * day), "Yesterday");
    assert_eq!(day_heading(5 * day, 2 * day), "3 days ago");
    assert_eq!(clock_text(3_600_000 + 5 * 60_000), "01:05");
}

#[test]
fn action_log_moves_clamp_at_the_ends() {
    let order = vec!["a".to_string(), "b".to_string()];
    assert_eq!(log_move(&order, Some("b"), 1).as_deref(), Some("b"));
    assert_eq!(log_move(&order, None, -1).as_deref(), Some("b"));
}

#[test]
fn action_log_empty_shows_the_note_and_permissions_action() {
    let html = render(action_log_empty_app);
    assert!(html.contains("Steps appear here"));
}

fn action_log_empty_app() -> Element {
    rsx! { AgentActionLog { is_empty: true } }
}

#[test]
fn arrow_keys_move_the_open_row_like_j_and_k() {
    use rv2_kit::screens::agent_action_log::row_delta;
    assert_eq!(row_delta(&Key::ArrowDown), Some(1));
    assert_eq!(row_delta(&Key::ArrowUp), Some(-1));
    assert_eq!(row_delta(&Key::Character("j".into())), Some(1));
    assert_eq!(row_delta(&Key::Character("k".into())), Some(-1));
    assert_eq!(row_delta(&Key::Character("u".into())), None);
}
