use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::prompt_test_board::{
    Account as PromptAccount, CaseFilter, CaseStatus, ChangeKind, Decision, InlineSegment,
    KeyFigure as PromptFigure, PassPoint, PromptTestBoard, ProposedChange, TestCase, Trend,
    Version, figure_tone, inline_segments, pending_count, unplaced_changes, visible_cases,
};

fn prompt_change(id: &str, before: &str, after: &str) -> ProposedChange {
    ProposedChange {
        id: id.into(),
        kind: ChangeKind::Replace,
        before: before.into(),
        after: after.into(),
        author: "Mina".into(),
    }
}

fn prompt_cases() -> Vec<TestCase> {
    let case = |id: &str, status: CaseStatus| TestCase {
        id: id.into(),
        input: format!("input {id}"),
        expected: "Polite refusal".into(),
        output: None,
        score: None,
        max_score: 5.0,
        latency_ms: Some(820.0),
        status,
    };
    vec![
        case("c1", CaseStatus::Pass),
        case("c2", CaseStatus::Fail),
        case("c3", CaseStatus::Fail),
        case("c4", CaseStatus::Partial),
    ]
}

#[test]
fn inline_marks_replace_and_leaves_missing_targets_out() {
    let changes = vec![prompt_change("p1", "be brief", "be concise")];
    let segments = inline_segments("Answer, be brief.", &changes, &[]);
    assert_eq!(
        segments,
        vec![
            InlineSegment::Plain("Answer, ".into()),
            InlineSegment::Removed {
                change_id: "p1".into(),
                text: "be brief".into()
            },
            InlineSegment::Added {
                change_id: "p1".into(),
                text: "be concise".into()
            },
            InlineSegment::Plain(".".into()),
        ]
    );
    let accepted = inline_segments(
        "Answer, be brief.",
        &changes,
        &[("p1".into(), Decision::Accepted)],
    );
    assert_eq!(
        accepted,
        vec![
            InlineSegment::Plain("Answer, ".into()),
            InlineSegment::Plain("be concise".into()),
            InlineSegment::Plain(".".into()),
        ]
    );
    let rejected = inline_segments(
        "Answer, be brief.",
        &changes,
        &[("p1".into(), Decision::Rejected)],
    );
    assert_eq!(
        rejected,
        vec![InlineSegment::Plain("Answer, be brief.".into())]
    );
    let missing = inline_segments("Answer.", &[prompt_change("p2", "absent", "x")], &[]);
    assert_eq!(missing, vec![InlineSegment::Plain("Answer.".into())]);
}

#[test]
fn pending_count_drops_once_a_change_is_decided() {
    let changes = vec![prompt_change("a", "x", "y"), prompt_change("b", "x", "y")];
    assert_eq!(pending_count(&changes, &[]), 2);
    assert_eq!(
        pending_count(&changes, &[("a".into(), Decision::Accepted)]),
        1
    );
}

#[test]
fn fail_filter_admits_only_failing_cases() {
    let cases = prompt_cases();
    let fails = visible_cases(&cases, CaseFilter::Fail);
    assert_eq!(fails.len(), 2);
    assert!(fails.iter().all(|c| c.status == CaseStatus::Fail));
    assert_eq!(visible_cases(&cases, CaseFilter::All).len(), 4);
}

#[test]
fn figure_tone_uses_the_direction_that_is_good() {
    assert_eq!(figure_tone(Trend::Up, Trend::Up), "positive");
    assert_eq!(figure_tone(Trend::Up, Trend::Down), "negative");
    assert_eq!(figure_tone(Trend::Flat, Trend::Down), "neutral");
}

fn prompt_loaded_app() -> Element {
    rsx! {
        PromptTestBoard {
            account: PromptAccount { name: "Mina Okafor".into(), avatar_url: None },
            prompt_name: "Support reply",
            versions: vec![
                Version { id: "v1".into(), label: "v1".into(), created_at: "Nov 2".into(), pass_rate: 62.0 },
                Version { id: "v2".into(), label: "v2".into(), created_at: "Nov 12".into(), pass_rate: 78.0 },
            ],
            current_version: "v2",
            model: "Model A",
            last_run_text: "last run two hours ago",
            key_figures: vec![PromptFigure {
                label: "Median latency".into(),
                value: "1.2 s".into(),
                delta: "−0.3 s".into(),
                trend: Trend::Down,
                good_when: Trend::Down,
            }],
            pass_rate_series: vec![
                PassPoint { version_label: "v1".into(), pass_rate: 62.0 },
                PassPoint { version_label: "v2".into(), pass_rate: 78.0 },
            ],
            prompt_text: "Answer, be brief. Cite the policy.",
            proposed_changes: vec![prompt_change("p1", "be brief", "be concise")],
            test_cases: prompt_cases(),
        }
    }
}

fn prompt_empty_app() -> Element {
    rsx! {
        PromptTestBoard {
            account: PromptAccount { name: "Mina Okafor".into(), avatar_url: None },
            prompt_name: "Support reply",
            is_empty: true,
        }
    }
}

fn prompt_loading_app() -> Element {
    rsx! {
        PromptTestBoard {
            account: PromptAccount { name: "Mina Okafor".into(), avatar_url: None },
            prompt_name: "Support reply",
            is_loading: true,
        }
    }
}

#[test]
fn prompt_board_marks_tones_bars_and_pending_changes() {
    let html = render(prompt_loaded_app);
    assert!(html.contains("data-tone=\"positive\""));
    assert!(html.contains("Pass rate by version"));
    assert!(html.contains("<del"));
    assert!(html.contains("<ins"));
    assert!(html.contains("Accept all (1)"));
    assert!(html.contains("Fail "));
}

#[test]
fn prompt_board_empty_hides_charts_and_changes() {
    let html = render(prompt_empty_app);
    assert!(html.contains("No test cases yet"));
    assert!(html.contains("Add a test case"));
    assert!(!html.contains("Pass rate by version"));
    assert!(!html.contains("Changes"));
}

#[test]
fn prompt_board_loading_keeps_run_control_usable() {
    let html = render(prompt_loading_app);
    assert!(html.contains("Run evaluation"));
    assert!(html.contains("aria-busy=\"true\""));
    assert!(!html.contains("No test cases yet"));
}

#[test]
fn tablist_keys_move_the_filter_and_wrap() {
    use rv2_kit::screens::prompt_test_board::filter_after_key;
    assert_eq!(
        filter_after_key(CaseFilter::All, "ArrowRight"),
        Some(CaseFilter::Pass)
    );
    assert_eq!(
        filter_after_key(CaseFilter::All, "ArrowLeft"),
        Some(CaseFilter::Fail)
    );
    assert_eq!(
        filter_after_key(CaseFilter::Fail, "ArrowRight"),
        Some(CaseFilter::All)
    );
    assert_eq!(
        filter_after_key(CaseFilter::Partial, "End"),
        Some(CaseFilter::Fail)
    );
    assert_eq!(
        filter_after_key(CaseFilter::Partial, "Home"),
        Some(CaseFilter::All)
    );
    assert_eq!(filter_after_key(CaseFilter::All, "Enter"), None);
}

#[test]
fn an_unplaced_remove_lists_the_text_it_removes() {
    let change = ProposedChange {
        kind: ChangeKind::Remove,
        ..prompt_change("c1", "Always apologise.", "")
    };
    assert_eq!(
        unplaced_changes("Be brief.", &[change], &[]),
        vec!["Remove: Always apologise.".to_string()]
    );
}

#[test]
fn a_second_change_on_already_marked_text_is_listed_under_the_text() {
    let changes = vec![
        prompt_change("c1", "brief", "short"),
        prompt_change("c2", "brief", "terse"),
    ];
    assert_eq!(
        unplaced_changes("Be brief.", &changes, &[]),
        vec!["Replace: terse".to_string()]
    );
}
