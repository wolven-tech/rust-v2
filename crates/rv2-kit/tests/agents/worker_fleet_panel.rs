use crate::common::render;
use crate::sub;
use dioxus::prelude::*;
use rv2_kit::agents::worker_fleet_panel::{
    FleetState, LeadAgent, SubAgent, WorkerFleetPanel, done_share, fleet_totals, next_lead,
    response_actions, urgent_phrase,
};

fn lead(id: &str, state: FleetState, subs: Vec<SubAgent>) -> LeadAgent {
    LeadAgent {
        id: id.to_string(),
        name: id.to_string(),
        assignment: String::new(),
        model_label: None,
        picture: None,
        tool_marks: Vec::new(),
        state,
        spend: Some(1.0),
        started_at_ms: None,
        ended_at_ms: None,
        sub_agents: subs,
    }
}

#[test]
fn fleet_totals_count_each_spend_once() {
    let fleet = vec![lead(
        "l",
        FleetState::Running,
        vec![
            sub("a", FleetState::Waiting, 2.0),
            sub("b", FleetState::Failed, 3.0),
        ],
    )];
    let totals = fleet_totals(&fleet);
    assert_eq!(totals.agents, 1);
    assert_eq!(totals.sub_agents, 2);
    assert_eq!(totals.needs_you, 1);
    assert_eq!(totals.spend, 6.0);
}

#[test]
fn urgent_phrase_prefers_needs_you_then_failed() {
    let subs = vec![
        sub("a", FleetState::Failed, 0.0),
        sub("b", FleetState::Waiting, 0.0),
    ];
    assert_eq!(urgent_phrase(&subs), Some("Needs you"));
    assert_eq!(done_share(&subs), (0, 2));
    assert_eq!(response_actions(FleetState::Failed).len(), 2);
    assert!(response_actions(FleetState::Done).is_empty());
    assert_eq!(next_lead(3, 0, "End"), Some(2));
}

#[test]
fn fleet_panel_renders_lead_state_and_totals() {
    let html = render(|| {
        let fleet = vec![lead(
            "planner",
            FleetState::Waiting,
            vec![sub("coder", FleetState::Done, 0.5)],
        )];
        rsx! { WorkerFleetPanel { lead_agents: fleet } }
    });
    assert!(html.contains("planner, Needs you"));
    assert!(html.contains("aria-expanded=\"false\""));
}
