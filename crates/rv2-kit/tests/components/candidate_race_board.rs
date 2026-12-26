//! Amendment checks for the ranking bracket and the candidate race board: the states the gallery shows at rest,
//! the answers and labels a judge or a person reads, and the bracket route.

use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::candidate_race_board::{Candidate, CandidateRaceBoard, RunState};

fn candidate(
    key: &str,
    name: &str,
    state: RunState,
    fraction: f64,
    score: Option<f64>,
    note: &str,
) -> Candidate {
    Candidate {
        candidate_key: key.into(),
        display_name: name.into(),
        method_summary: "Replays the same input".into(),
        model_id: Some("model A".into()),
        mark: None,
        run_state: state,
        fraction_done: Some(fraction),
        current_action: Some(note.into()),
        quality_score: score,
        outcome_note: (state != RunState::Running).then(|| note.to_string()),
        elapsed_secs: Some(12.0),
        run_cost: Some(0.04),
    }
}

fn at_rest_candidates() -> Vec<Candidate> {
    vec![
        candidate(
            "retry",
            "Retry queue",
            RunState::Running,
            0.2,
            None,
            "Calling the gateway",
        ),
        candidate(
            "mock",
            "Mock the gateway",
            RunState::Running,
            0.45,
            None,
            "Writing fixtures",
        ),
        candidate(
            "settle",
            "Wait for settle",
            RunState::Running,
            0.7,
            None,
            "Checking status",
        ),
    ]
}

fn mixed_candidates() -> Vec<Candidate> {
    vec![
        candidate(
            "retry",
            "Retry queue",
            RunState::Finished,
            1.0,
            Some(72.0),
            "Passes all 14 checks",
        ),
        candidate(
            "settle",
            "Wait for settle",
            RunState::Finished,
            1.0,
            Some(64.0),
            "Passes 12 of 14 checks",
        ),
        candidate(
            "mock",
            "Mock the gateway",
            RunState::Halted,
            0.35,
            None,
            "Error: fixture server refused connection",
        ),
        candidate(
            "clock",
            "Stub the clock",
            RunState::Running,
            0.6,
            Some(55.0),
            "Advancing time",
        ),
    ]
}

fn at_rest_app() -> Element {
    rsx! {
        CandidateRaceBoard {
            candidate_list: at_rest_candidates(),
            task_text: "Stop duplicate charges when a payment is retried",
            board_title: Some("Best of 3".to_string()),
        }
    }
}

fn mixed_app() -> Element {
    rsx! {
        CandidateRaceBoard {
            candidate_list: mixed_candidates(),
            task_text: "Stop duplicate charges when a payment is retried",
            board_title: Some("Best of 4".to_string()),
        }
    }
}

#[test]
fn race_at_rest_shows_three_running_rows_with_percent_text_and_no_choice() {
    let html = render(at_rest_app);
    assert_eq!(html.matches("kit-crb__row\"").count(), 3, "{html}");
    for text in [
        "20%",
        "45%",
        "70%",
        "Calling the gateway",
        "0 of 3 finished",
    ] {
        assert!(html.contains(text), "missing {text}: {html}");
    }
    assert!(!html.contains("data-best=\"true\""), "{html}");
    assert!(!html.contains("type=\"radio\""), "{html}");
}

#[test]
fn race_marks_the_highest_finished_row_best_and_in_use() {
    let html = render(mixed_app);
    assert_eq!(html.matches("data-best=\"true\"").count(), 1, "{html}");
    assert_eq!(html.matches("data-in-use=\"true\"").count(), 1, "{html}");
    let best_at = html.find("data-best=\"true\"").expect("best row");
    assert!(
        best_at < html.find("Wait for settle").expect("second row"),
        "{html}"
    );
    let name_at = html.find("Retry queue").expect("first row");
    assert!(
        best_at < name_at && name_at < html.find("Wait for settle").expect("second row"),
        "{html}"
    );
    assert!(
        html.contains(">best<") && html.contains(">in use<"),
        "{html}"
    );
}

#[test]
fn halted_row_keeps_its_percent_and_shows_its_error_note() {
    let html = render(mixed_app);
    assert!(html.contains("35%"), "{html}");
    assert!(
        html.contains("Error: fixture server refused connection"),
        "{html}"
    );
}

#[test]
fn only_finished_rows_offer_a_choice_radio_and_scores_stay_on_them() {
    let html = render(mixed_app);
    assert_eq!(html.matches("type=\"radio\"").count(), 2, "{html}");
    assert!(
        html.contains("aria-label=\"Use Retry queue, score 72\""),
        "{html}"
    );
    // Not a bare "55": instance ids come from a process-wide counter and
    // `kit-crb-55-title` appears whenever another test got there first.
    assert!(
        !html.contains(">55<") && !html.contains("score 55"),
        "running row must not show its score: {html}"
    );
    assert!(
        html.contains("Only finished candidates can be chosen."),
        "{html}"
    );
}
