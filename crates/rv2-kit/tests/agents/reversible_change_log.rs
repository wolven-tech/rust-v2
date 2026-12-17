use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::agents::reversible_change_log::{
    ChangeRow, ReversibleChangeLog, RowState, ValueChange, cascade_keys, control_name,
    newest_first, relative_time, row_states,
};

const LEDGER_CSS: &str = include_str!("../../assets/reversible-change-log.css");

fn ledger_value(key: &str, verb: &str, target: &str, at: u64, from: &str, to: &str) -> ChangeRow {
    let mut row = ChangeRow::new(key, verb, "Sheets", at);
    row.target_label = Some(target.to_string());
    row.value_change = Some(ValueChange {
        from_text: from.to_string(),
        to_text: to.to_string(),
    });
    row
}

fn ledger_summary(
    key: &str,
    verb: &str,
    target: &str,
    system: &str,
    at: u64,
    text: &str,
) -> ChangeRow {
    let mut row = ChangeRow::new(key, verb, system, at);
    row.target_label = Some(target.to_string());
    row.summary_line = Some(text.to_string());
    row
}

/// Instance one: two applied value changes, newest first.
fn ledger_at_rest() -> Vec<ChangeRow> {
    vec![
        ledger_value("c1", "Renamed", "Q3 plan", 1_000, "Q3 draft", "Q3 plan"),
        ledger_value("c5", "Updated", "price table", 9_000, "$19", "$24"),
    ]
}

/// Instance two: an applied value change, an applied summary change, a not
/// reversible row, and the reverted rename.
fn ledger_branched() -> Vec<ChangeRow> {
    let mut sent = ledger_summary("c4", "Sent", "Invoice 204", "Mail", 8_200, "To accounts");
    sent.reversible = false;
    vec![
        ledger_value("c5", "Updated", "price table", 9_700, "$19", "$24"),
        sent,
        ledger_summary(
            "c3",
            "Deleted",
            "old-export.csv",
            "Drive",
            4_600,
            "Moved to trash",
        ),
        ledger_value("c1", "Renamed", "Q3 plan", 1_000, "Q3 draft", "Q3 plan"),
    ]
}

#[test]
fn ledger_lists_newest_first_and_strikes_the_old_value_in_each_detail_line() {
    let html = render(|| {
        rsx! { ReversibleChangeLog { change_rows: ledger_at_rest(), clock_ms: 10_000u64 } }
    });
    assert_eq!(html.matches("class=\"kit-rcl__row\"").count(), 2);
    assert_eq!(html.matches("class=\"kit-rcl__from\"").count(), 2);
    let newer = html.find("from $19 to $24").expect("newer row");
    let older = html.find("from Q3 draft to Q3 plan").expect("older row");
    assert!(newer < older);
    assert!(LEDGER_CSS.contains(".kit-rcl__from {\n  text-decoration: line-through;"));
}

#[test]
fn ledger_controls_appear_on_hover_or_focus_and_on_touch() {
    let html = render(|| {
        rsx! { ReversibleChangeLog { change_rows: ledger_at_rest(), clock_ms: 10_000u64 } }
    });
    assert_eq!(html.matches("class=\"kit-rcl__control\"").count(), 2);
    assert!(LEDGER_CSS.contains(".kit-rcl__control {\n"));
    assert!(LEDGER_CSS.contains("  opacity: 0;"));
    assert!(LEDGER_CSS.contains(".kit-rcl__row:hover .kit-rcl__control"));
    assert!(LEDGER_CSS.contains("@media (hover: none)"));
}

#[test]
fn ledger_reverted_row_offers_reapply_and_the_cannot_revert_flag_sits_in_the_slot() {
    let html = render(|| {
        rsx! {
            ReversibleChangeLog {
                change_rows: ledger_branched(),
                clock_ms: 10_000u64,
                reverted_keys: Some(vec!["c1".to_string()]),
            }
        }
    });
    assert!(html.contains("Reapply: Renamed Q3 plan"));
    assert!(html.contains("1 reverted"));
    assert!(html.contains("data-state=\"not_reversible\""));
    assert!(html.contains("Cannot revert"));
    assert_eq!(html.matches("class=\"kit-rcl__control\"").count(), 3);
}

#[test]
fn ledger_time_and_system_share_a_line_and_every_row_keeps_its_slot() {
    let html = render(|| {
        rsx! {
            ReversibleChangeLog {
                change_rows: ledger_branched(),
                clock_ms: 10_000u64,
                reverted_keys: Some(vec!["c1".to_string()]),
            }
        }
    });
    assert_eq!(html.matches("class=\"kit-rcl__meta\"").count(), 4);
    assert_eq!(html.matches("class=\"kit-rcl__slot\"").count(), 4);
    assert!(html.contains("kit-rcl__system\">Drive</span>"));
}

fn change(key: &str, at: u64, built_on: &[&str]) -> ChangeRow {
    let mut row = ChangeRow::new(key, "Edit", "Notion", at);
    row.built_on_keys = built_on.iter().map(|k| k.to_string()).collect();
    row
}

#[test]
fn cascade_starts_with_the_row_and_follows_reversible_dependents() {
    let rows = vec![
        change("a", 1, &[]),
        change("b", 2, &["a"]),
        change("c", 3, &["b"]),
    ];
    assert_eq!(cascade_keys(&rows, "a"), vec!["a", "b", "c"]);
}

#[test]
fn non_reversible_dependent_is_excluded_from_cascade_and_blocked() {
    let mut frozen = change("b", 2, &["a"]);
    frozen.reversible = false;
    let rows = vec![change("a", 1, &[]), frozen];
    assert_eq!(cascade_keys(&rows, "a"), vec!["a"]);
    let states = row_states(&rows, &[]);
    assert_eq!(states, vec![RowState::Applied, RowState::NotReversible]);
    let mut child = change("c", 3, &["b"]);
    child.reversible = true;
    let rows = vec![change("a", 1, &[]), change("b", 2, &["a"])];
    let mut blocked_rows = rows.clone();
    blocked_rows[0].reversible = false;
    let states = row_states(&blocked_rows, &["a".to_string()]);
    assert_eq!(states[1], RowState::Blocked);
}

#[test]
fn reverted_row_built_on_reverted_row_is_also_reverted() {
    let rows = vec![change("a", 1, &[]), change("b", 2, &["a"])];
    let states = row_states(&rows, &["a".to_string(), "b".to_string()]);
    assert_eq!(states, vec![RowState::Reverted, RowState::AlsoReverted]);
}

#[test]
fn control_name_states_dependent_count() {
    assert_eq!(
        control_name("Edit", "page", 2, false),
        "Revert: Edit page, 2 dependents"
    );
    assert_eq!(control_name("Edit", "", 0, true), "Reapply: Edit");
}

#[test]
fn newest_first_orders_by_time_and_relative_time_reads_plainly() {
    let rows = vec![change("old", 1_000, &[]), change("new", 9_000, &[])];
    assert_eq!(newest_first(&rows), vec![1, 0]);
    assert_eq!(relative_time(120_000, 0), "2m ago");
    assert_eq!(relative_time(5_000, 9_000), "just now");
}

#[test]
fn change_log_renders_empty_text_and_cannot_revert_flag() {
    let html = render(|| rsx! { ReversibleChangeLog { change_rows: Vec::new() } });
    assert!(html.contains("No changes yet"));
    let html = render(|| {
        let mut row = ChangeRow::new("x", "Delete", "Drive", 1);
        row.reversible = false;
        rsx! { ReversibleChangeLog { change_rows: vec![row] } }
    });
    assert!(html.contains("Cannot revert"));
    assert!(html.contains("data-state=\"not_reversible\""));
}
