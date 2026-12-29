use crate::common::render;
use crate::item;
use dioxus::prelude::*;
use rv2_kit::components::pending_decision_stack::{
    DecisionItem, PendingDecisionStack, RequestKind, RequestStatus, StatusOverrides,
    blocking_counts, rotate, run_state_word, top_position,
};

fn pending_item(
    id: &str,
    kind: RequestKind,
    status: RequestStatus,
    waiting: &[&str],
    decided_ago: &str,
) -> DecisionItem {
    DecisionItem {
        requester: "Ops agent".into(),
        request_kind: kind,
        decided_ago: decided_ago.into(),
        ..item(id, status, waiting)
    }
}

fn pending_history_app() -> Element {
    let items = vec![
        pending_item(
            "a",
            RequestKind::File,
            RequestStatus::Open,
            &["Deploy", "Notify", "Archive"],
            "",
        ),
        pending_item("b", RequestKind::Message, RequestStatus::Open, &[], ""),
        pending_item(
            "c",
            RequestKind::Tool,
            RequestStatus::Approved,
            &[],
            "4 min ago",
        ),
    ];
    rsx! {
        PendingDecisionStack { decision_items: items, run_subject: "Migration", is_running: false }
    }
}

#[test]
fn pending_stack_names_held_steps_pages_the_open_count_and_words_each_history_row() {
    let html = render(pending_history_app);
    assert!(html.contains("Holds 3 steps: Deploy, Notify and 1 more"));
    assert!(html.contains("Ask for changes"));
    assert!(html.contains("1 of 2"));
    assert!(html.contains("4 min ago"));
    assert!(html.contains("Approved"));
}

#[test]
fn pending_stack_edges_its_cards_from_a_token_with_a_dark_value() {
    let css = include_str!("../../assets/pending-decision-stack.css");
    assert!(css.contains("[data-theme=\"dark\"] .kit-pds"));
    assert!(css.contains("--kit-pds-edge: color-mix"));
}

#[test]
fn blocking_banner_counts_steps_and_items_held_by_open_work() {
    let items = vec![
        item("a", RequestStatus::Open, &["deploy", "notify"]),
        item("b", RequestStatus::Open, &[]),
        item("c", RequestStatus::Approved, &["x"]),
    ];
    let overrides: StatusOverrides = Vec::new();
    assert_eq!(blocking_counts(&items, &overrides), (2, 1));
    assert_eq!(run_state_word(1, true, 0), "Paused");
    assert_eq!(run_state_word(0, true, 0), "Running");
    assert_eq!(run_state_word(0, false, 1), "Stopped");
    assert_eq!(run_state_word(0, false, 0), "All decided");
}

#[test]
fn stack_rotation_wraps_and_top_follows_it() {
    assert_eq!(rotate(0, -1, 3), 2);
    assert_eq!(rotate(2, 1, 3), 0);
    assert_eq!(top_position(2, 3), Some(1));
    assert_eq!(top_position(0, 0), None);
    assert_eq!(RequestStatus::Rejected.label(), "Rejected");
}
