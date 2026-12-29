use crate::common::{count, render};
use crate::css_block;
use dioxus::prelude::*;
use rv2_kit::components::decision_review_queue::{
    BodyFormat, DecisionReviewQueue, QueueKey, ReviewItem, ReviewRisk, WaitState, diff_lines,
    format_wait, queue_key, reason_for_digit, wait_state,
};

#[test]
fn letter_keys_decide_only_without_ctrl_or_cmd_and_ctrl_z_still_undoes() {
    assert_eq!(queue_key("a", false), Some(QueueKey::Approve));
    assert_eq!(queue_key("e", false), Some(QueueKey::Edit));
    assert_eq!(queue_key("a", true), None);
    assert_eq!(queue_key("r", true), None);
    assert_eq!(queue_key("s", true), None);
    assert_eq!(queue_key("e", true), None);
    assert_eq!(queue_key("z", true), Some(QueueKey::Undo));
    assert_eq!(queue_key("Z", true), Some(QueueKey::Undo));
    assert_eq!(queue_key("z", false), Some(QueueKey::Undo));
}

#[test]
fn review_diff_gives_each_line_a_sign_and_keeps_context_lines() {
    assert_eq!(
        diff_lines("-old line\n+new line\n shared"),
        vec![
            ('-', "old line".to_string()),
            ('+', "new line".to_string()),
            (' ', "shared".to_string()),
        ]
    );
}

#[test]
fn review_queue_at_rest_counts_filters_and_rows() {
    fn app() -> Element {
        let item = |id: &str, risk: ReviewRisk, conf: f64, kind: &str| ReviewItem {
            item_id: id.into(),
            item_title: format!("Item {id}"),
            agent_name: "Release agent".into(),
            model_name: None,
            item_kind: kind.into(),
            risk_level: risk,
            confidence_score: conf,
            created_at: 1_000,
            agent_reasoning: None,
            body_heading: None,
            body_text: Some("Body".into()),
            body_format: BodyFormat::Text,
            flags: vec![],
            file_changes: vec![],
            plan_steps: vec![],
            cited_sources: vec![],
        };
        let items = vec![
            item("a", ReviewRisk::High, 0.5, "Plan"),
            item("b", ReviewRisk::High, 0.9, "Edit"),
            item("c", ReviewRisk::Medium, 0.6, "Refund"),
            item("d", ReviewRisk::Low, 0.95, "Message"),
            item("e", ReviewRisk::Low, 0.95, "Message"),
            item("f", ReviewRisk::Low, 0.95, "Message"),
            item("g", ReviewRisk::Low, 0.4, "Message"),
            item("h", ReviewRisk::Medium, 0.99, "Message"),
        ];
        rsx! {
            DecisionReviewQueue { review_items: items, reviewed_before: 24usize, current_time: 2_000 }
        }
    }
    let html = render(app);
    assert!(html.contains("24 of 32 reviewed"));
    assert_eq!(count(&html, "class=\"kit-drq__row\""), 8);
    assert!(html.contains("class=\"kit-drq__count\">8<"));
    assert!(html.contains("class=\"kit-drq__count\">2<"));
    assert!(html.contains("class=\"kit-drq__count\">3<"));
}

#[test]
fn queue_header_carries_a_progress_bar_from_the_reviewed_count() {
    use rv2_kit::components::decision_review_queue::{DecisionReviewQueue, progress};
    assert_eq!(progress(3, 0, 5), (3, 8));
    fn app() -> Element {
        rsx! {
            DecisionReviewQueue { review_items: vec![], reviewed_before: 2 }
        }
    }
    let html = render(app);
    assert!(html.contains("aria-valuenow=\"2\""));
    assert!(html.contains("aria-valuemax=\"2\""));
    assert!(html.contains("2 of 2 reviewed"));
}

#[test]
fn phone_queue_stays_above_the_pane_with_no_pane_toggle() {
    let css = include_str!("../../assets/decision-review-queue.css");
    assert!(css.contains("grid-template-rows: minmax(0, 12rem) minmax(0, 1fr);"));
    assert!(!css.contains("data-pane=\"list\""));
    assert!(!css.contains("data-pane=\"open\""));
}

#[test]
fn review_wait_state_moves_fresh_to_warning_to_overdue() {
    assert_eq!(wait_state(100, 3600), WaitState::Fresh);
    assert_eq!(wait_state(3000, 3600), WaitState::Warning);
    assert_eq!(wait_state(3601, 3600), WaitState::Overdue);
    assert_eq!(format_wait(125), "2m");
    assert_eq!(
        reason_for_digit('2', &["a".into(), "b".into()]),
        Some("b".into())
    );
    assert_eq!(
        reason_for_digit(
            '5',
            &["a".into(), "b".into(), "c".into(), "d".into(), "e".into()]
        ),
        None
    );
    assert_eq!(ReviewRisk::High.as_str(), "high");
}

#[test]
fn decision_queue_body_fills_the_card_so_each_region_scrolls_inside_it() {
    let css = include_str!("../../assets/decision-review-queue.css");
    assert!(css_block(css, ".kit-drq__body {").contains("grid-template-rows: minmax(0, 1fr)"));
    let queue = css_block(css, ".kit-drq__queue {");
    assert!(queue.contains("min-height: 0"));
    assert!(queue.contains("overflow-y: auto"));
    let content = css_block(css, "\n.kit-drq__content {");
    assert!(content.contains("overflow-y: auto"));
}
