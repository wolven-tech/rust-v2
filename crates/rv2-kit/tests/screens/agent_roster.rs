use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::agent_roster::{
    AgentRoster, Provider, RunState, form_ready, name_mark, paused_after_request, summary_text,
};

#[test]
fn roster_counts_and_summary_follow_run_states() {
    assert_eq!(summary_text(&[]), "0 working · 0 idle · 0 paused");
    assert_eq!(
        paused_after_request(RunState::Working, true),
        RunState::Paused
    );
    assert_eq!(
        paused_after_request(RunState::Paused, false),
        RunState::Idle
    );
    assert_eq!(name_mark("ada"), "A");
    assert_eq!(name_mark(""), "?");
    assert!(!form_ready("   "));
    let _ = Provider::Other;
}

#[test]
fn roster_empty_shows_only_the_note_and_new_agent() {
    let html = render(roster_empty_app);
    assert!(html.contains("No agents yet"));
    assert!(!html.contains("kit-ro__cards"));
}

fn roster_empty_app() -> Element {
    rsx! { AgentRoster { is_empty: true } }
}
