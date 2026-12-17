use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn CandidateRaceBoardDemo() -> Element {
    use rv2_kit::components::candidate_race_board::{Candidate, CandidateRaceBoard, RunState};
    let mut last = use_signal(String::new);
    let c = |key: &str,
             name: &str,
             model: &str,
             method: &str,
             state: RunState,
             frac: f64,
             score: Option<f64>,
             note: &str,
             cost: f64,
             secs: f64| Candidate {
        candidate_key: key.into(),
        display_name: name.into(),
        method_summary: method.into(),
        model_id: Some(model.into()),
        mark: None,
        run_state: state,
        fraction_done: Some(frac),
        current_action: Some(note.into()),
        quality_score: score,
        outcome_note: (state != RunState::Running).then(|| note.to_string()),
        elapsed_secs: Some(secs),
        run_cost: Some(cost),
    };
    rsx! {
        Item { slug: "candidate-race-board", name: "CandidateRaceBoard",
            CandidateRaceBoard {
                candidate_list: vec![
                    c("retry", "Retry queue", "model A", "Replays failed charges in order", RunState::Running, 0.2, None, "Calling the gateway", 0.03, 8.0),
                    c("mock", "Mock the gateway", "model B", "Stubs the payment API", RunState::Running, 0.45, None, "Writing fixtures", 0.05, 14.0),
                    c("settle", "Wait for settle", "model C", "Polls until the charge settles", RunState::Running, 0.7, None, "Checking status", 0.02, 21.0),
                ],
                task_text: "Stop duplicate charges when a payment is retried",
                board_title: Some("Best of 3".to_string()),
                on_choose: move |cand: Candidate| last.set(format!("choose {}", cand.candidate_key)),
            }
        }
        Item { slug: "candidate-race-board-mixed", name: "CandidateRaceBoard",
            CandidateRaceBoard {
                candidate_list: vec![
                    c("retry", "Retry queue", "model A", "Replays failed charges in order", RunState::Finished, 1.0, Some(72.0), "Passes all 14 checks", 0.07, 42.0),
                    c("settle", "Wait for settle", "model C", "Polls until the charge settles", RunState::Finished, 1.0, Some(64.0), "Passes 12 of 14 checks", 0.04, 38.0),
                    c("mock", "Mock the gateway", "model B", "Stubs the payment API", RunState::Halted, 0.35, None, "Error: fixture server refused connection", 0.02, 11.0),
                    c("clock", "Stub the clock", "model D", "Advances time instead of sleeping", RunState::Running, 0.6, None, "Advancing time", 0.03, 25.0),
                ],
                task_text: "Stop duplicate charges when a payment is retried",
                board_title: Some("Best of 4".to_string()),
                on_choose: move |cand: Candidate| last.set(format!("choose {}", cand.candidate_key)),
            }
            div { class: "gl-out", "data-out": "candidate-race-board-mixed", "{last()}" }
        }
    }
}
