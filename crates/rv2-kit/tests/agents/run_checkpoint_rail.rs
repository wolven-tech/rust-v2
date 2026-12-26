use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::agents::run_checkpoint_rail::{
    CheckpointEntry, RunCheckpointRail, RunState, append_restart, attempt_numbers, move_focus,
    on_path,
};

const RAIL_CSS: &str = include_str!("../../assets/run-checkpoint-rail.css");

/// Instance one: two done entries on the main line and the running current entry.
fn rail_at_rest() -> Vec<CheckpointEntry> {
    let plan = CheckpointEntry::new("a", "Plan approved");
    let mut draft = CheckpointEntry::new("b", "Drafted section 1");
    draft.follows_id = Some("a".into());
    let mut review = CheckpointEntry::new("c", "Review pass");
    review.follows_id = Some("b".into());
    review.run_state = RunState::Running;
    vec![plan, draft, review]
}

/// Instance two: a failed entry left behind on the main line, and the restart from
/// the second entry carrying the current attempt on a branch line.
fn rail_branched() -> Vec<CheckpointEntry> {
    let plan = CheckpointEntry::new("a", "Plan approved");
    let mut draft = CheckpointEntry::new("b", "Drafted section 1");
    draft.follows_id = Some("a".into());
    let mut figures = CheckpointEntry::new("c", "Figures and tables");
    figures.follows_id = Some("b".into());
    figures.run_state = RunState::Failed;
    let mut rewrite = CheckpointEntry::new("d", "Rewrite section 2");
    rewrite.follows_id = Some("b".into());
    rewrite.run_state = RunState::Running;
    vec![plan, draft, figures, rewrite]
}

#[test]
fn rail_at_rest_shows_three_rows_with_the_last_current_and_no_branch() {
    let html = render(|| {
        rsx! { RunCheckpointRail { entries: rail_at_rest(), current_id: "c".to_string() } }
    });
    assert_eq!(html.matches("class=\"kit-rcr__row\"").count(), 3);
    assert_eq!(html.matches("data-current=\"true\"").count(), 1);
    assert!(html.contains("Review pass"));
    assert!(!html.contains("kit-rcr__lane"));
    assert!(!html.contains("attempts"));
}

#[test]
fn rail_bar_counts_rows_and_names_attempts_only_after_a_restart() {
    let at_rest = render(|| {
        rsx! { RunCheckpointRail { entries: rail_at_rest(), current_id: "c".to_string() } }
    });
    assert!(at_rest.contains("3 entries"));
    assert!(!at_rest.contains("attempts"));
    let branched = render(|| {
        rsx! { RunCheckpointRail { entries: rail_branched(), current_id: "d".to_string() } }
    });
    assert!(branched.contains("4 entries"));
    assert!(branched.contains("2 attempts"));
    assert_eq!(branched.matches("class=\"kit-rcr__row\"").count(), 4);
}

#[test]
fn abandoned_rows_stay_muted_on_the_main_line_and_the_new_attempt_sits_left_of_it() {
    let html = render(|| {
        rsx! { RunCheckpointRail { entries: rail_branched(), current_id: "d".to_string() } }
    });
    assert_eq!(html.matches("data-left-behind=\"true\"").count(), 1);
    assert!(html.contains("data-state=\"failed\""));
    assert!(html.contains("Figures and tables"));
    assert_eq!(html.matches("data-branch=\"true\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-rcr__lane\"").count(), 1);
    assert!(html.contains("--rcr-x: 8px"));
    assert!(html.contains("--rcr-gutter: 16px"));
}

#[test]
fn no_row_prints_an_attempt_number() {
    let html = render(|| {
        rsx! { RunCheckpointRail { entries: rail_branched(), current_id: "d".to_string() } }
    });
    assert!(!html.contains("attempt 2"));
    assert!(!html.contains("kit-rcr__attempt"));
}

#[test]
fn current_node_is_filled_and_done_nodes_are_not() {
    let current_rule = RAIL_CSS
        .split(".kit-rcr__row[data-current=\"true\"] .kit-rcr__node {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .unwrap_or_default();
    assert!(current_rule.contains("background: var(--kit-accent);"));
    let node_rule = RAIL_CSS
        .split(".kit-rcr__node {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .unwrap_or_default();
    assert!(node_rule.contains("background: var(--kit-surface);"));
}

#[test]
fn restart_from_a_row_opens_a_second_attempt_and_keeps_the_old_one() {
    let base = vec![
        CheckpointEntry::new("1", "plan"),
        CheckpointEntry::new("2", "build"),
        CheckpointEntry::new("3", "test"),
    ];
    let next = append_restart(&base, "1", "4", "plan again");
    assert_eq!(next.len(), 4);
    assert_eq!(next[3].follows_id.as_deref(), Some("1"));
    assert_eq!(attempt_numbers(&next), vec![1, 1, 1, 2]);
    let path = on_path(&next, 3);
    assert_eq!(path, vec![true, false, false, true]);
}

#[test]
fn checkpoint_focus_moves_by_key() {
    assert_eq!(move_focus(5, 2, "ArrowDown"), Some(3));
    assert_eq!(move_focus(5, 0, "ArrowUp"), Some(0));
    assert_eq!(move_focus(5, 2, "End"), Some(4));
    assert_eq!(move_focus(5, 2, "Home"), Some(0));
    assert_eq!(move_focus(5, 2, "a"), None);
}

#[test]
fn checkpoint_rail_marks_current_and_renders_failed_text() {
    let html = render(|| {
        let mut bad = CheckpointEntry::new("b", "tests");
        bad.run_state = rv2_kit::agents::run_checkpoint_rail::RunState::Failed;
        let entries = vec![CheckpointEntry::new("a", "plan"), bad];
        rsx! { RunCheckpointRail { entries: entries, current_id: "b".to_string() } }
    });
    assert!(html.contains("aria-current=\"step\""));
    assert!(html.contains("Failed"));
    assert!(html.contains("aria-live=\"polite\""));
}

#[test]
fn checkpoint_elapsed_is_clock_minus_start() {
    let html = render(|| {
        let mut entry = CheckpointEntry::new("a", "plan");
        entry.started_ms = Some(1_000);
        rsx! { RunCheckpointRail { entries: vec![entry], clock_ms: 61_000u64 } }
    });
    assert!(html.contains("1:00"));
    assert!(!html.contains("29999990"));
}
