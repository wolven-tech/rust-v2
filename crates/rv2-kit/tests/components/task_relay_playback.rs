//! Task relay playback at rest, host-driven at three times, and the pure playback logic.
//! Pointer, focus and motion behaviour is checked in the browser, not here.

use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::task_relay_playback::{
    LinkState, RelayAgent, RelayCrossing, RelayEvent, RelayOutcome, TaskRelayPlayback, TileKey,
    TileState, accent_for, advance, agent_steps, clock_text, crossings, default_cost, doing_text,
    effective_speed, holder_index, link_states, mark_shape, outcome_at, receive_at, run_length,
    sorted_events, steps_cost, tile_states, tile_step, total_cost,
};

fn agent(id: &str, name: &str, role: &str, model: &str) -> RelayAgent {
    RelayAgent {
        id: id.into(),
        name: name.into(),
        role: Some(role.into()),
        model: Some(model.into()),
        doing: None,
        color: None,
    }
}

fn step(at: f64, agent: &str, text: &str) -> RelayEvent {
    RelayEvent {
        at,
        agent: agent.into(),
        text: text.into(),
        to: None,
        end: None,
        note: None,
        logo: None,
        logo_fill: false,
        cost: None,
    }
}

fn handoff(at: f64, from: &str, to: &str, text: &str, cost: f64) -> RelayEvent {
    let mut event = step(at, from, text);
    event.to = Some(to.into());
    event.cost = Some(cost);
    event
}

fn sample_agents() -> Vec<RelayAgent> {
    vec![
        agent("intake", "Intake", "Triage", "Model A"),
        agent("investigator", "Investigator", "Research", "Model B"),
        agent("drafter", "Drafter", "Writing", "Model C"),
        agent("checker", "Checker", "Review", "Model D"),
    ]
}

/// Deliberately out of time order: the component must sort them.
fn sample_events() -> Vec<RelayEvent> {
    let mut finish = step(15_000.0, "checker", "Approved: summary ready to send");
    finish.end = Some(RelayOutcome::Approved);
    finish.cost = Some(0.019);
    let mut parsing = step(0.0, "intake", "Parsing the request");
    parsing.cost = Some(0.004);
    let mut pulled = step(
        4_200.0,
        "investigator",
        "Pulled 14 notes from the on-call log",
    );
    pulled.cost = Some(0.086);
    vec![
        finish,
        handoff(
            11_800.0,
            "drafter",
            "checker",
            "Summary drafted; handing to the checker",
            0.058,
        ),
        step(0.0, "intake", "Run started from the ticketing source"),
        handoff(
            6_400.0,
            "investigator",
            "drafter",
            "Grouped the notes into three incidents",
            0.031,
        ),
        pulled,
        parsing,
        handoff(
            1_800.0,
            "intake",
            "investigator",
            "Classified the request; handing to the investigator",
            0.012,
        ),
    ]
}

fn rest_app() -> Element {
    rsx! {
        TaskRelayPlayback {
            agents: sample_agents(),
            events: sample_events(),
            task: Some("Write a weekly incident summary from the on-call notes".to_string()),
            auto_play: false,
        }
    }
}

fn host_at_500() -> Element {
    rsx! { TaskRelayPlayback { agents: sample_agents(), events: sample_events(), time: Some(500.0) } }
}

fn host_at_2000() -> Element {
    rsx! { TaskRelayPlayback { agents: sample_agents(), events: sample_events(), time: Some(2_000.0) } }
}

fn host_at_end() -> Element {
    rsx! { TaskRelayPlayback { agents: sample_agents(), events: sample_events(), time: Some(20_000.0) } }
}

fn empty_app() -> Element {
    rsx! { TaskRelayPlayback { agents: Vec::new(), events: Vec::new(), auto_play: false } }
}

fn single_app() -> Element {
    rsx! {
        TaskRelayPlayback {
            agents: vec![agent("solo", "Solo", "Build", "Model A")],
            events: vec![step(0.0, "solo", "Started")],
            auto_play: false,
        }
    }
}

#[test]
fn at_rest_first_agent_holds_and_the_other_three_wait() {
    let html = render(rest_app);
    assert_eq!(html.matches("data-state=\"holding\"").count(), 1);
    assert_eq!(html.matches("data-state=\"waiting\"").count(), 3);
    assert!(!html.contains("data-state=\"done\""));
    assert!(html.contains("aria-label=\"Intake, Triage, Model A, Holding\""));
}

#[test]
fn at_rest_log_shows_only_lines_whose_time_has_passed() {
    let html = render(rest_app);
    assert!(html.contains("Parsing the request"));
    assert!(html.contains("Run started from the ticketing source"));
    assert!(!html.contains("Classified the request"));
    assert!(!html.contains("Approved: summary ready to send"));
}

#[test]
fn at_rest_header_reads_zero_cost_and_zero_elapsed() {
    let html = render(rest_app);
    assert!(html.contains("Cost $0.00"));
    assert!(html.contains("Elapsed 0:00"));
}

#[test]
fn at_rest_footer_names_the_first_agent_with_the_task() {
    let html = render(rest_app);
    assert!(html.contains("kit-relay__foot-name\">Intake<"));
    assert!(!html.contains("kit-relay__foot-result"));
}

#[test]
fn at_rest_controls_offer_restart_and_a_toggle_but_no_replay() {
    let html = render(rest_app);
    assert!(html.contains(">Restart<"));
    assert!(html.contains(">Resume<"));
    assert!(!html.contains(">Replay<"));
}

#[test]
fn tile_names_the_agent_role_model_and_state_word() {
    let html = render(rest_app);
    assert!(html.contains("aria-label=\"Investigator, Research, Model B, Waiting\""));
    assert!(html.contains("aria-haspopup=\"dialog\""));
    assert!(html.contains("aria-expanded=\"false\""));
}

#[test]
fn only_the_focused_tile_is_in_the_tab_order_among_the_tiles() {
    let html = render(rest_app);
    assert_eq!(html.matches("tabindex=\"-1\"").count(), 3);
    assert_eq!(html.matches("tabindex=\"0\"").count(), 2);
}

#[test]
fn host_driven_run_shows_no_controls_and_the_state_at_that_time() {
    let early = render(host_at_500);
    assert!(early.contains("Parsing the request"));
    assert!(!early.contains("Classified the request"));
    assert!(!early.contains(">Restart<"));
    assert!(!early.contains(">Resume<"));
    assert!(!early.contains(">Pause<"));
    let mid = render(host_at_2000);
    assert!(mid.contains("Classified the request"));
    assert!(mid.contains("data-phase=\"host\""));
}

#[test]
fn host_driven_run_at_its_end_shows_the_approval_and_no_replay() {
    let html = render(host_at_end);
    assert!(html.contains("Approved: summary ready to send"));
    assert!(html.contains("data-outcome=\"approved\""));
    assert!(!html.contains(">Replay<"));
    assert_eq!(html.matches("data-state=\"done\"").count(), 4);
}

#[test]
fn empty_agents_draw_no_lane_but_keep_the_log_and_header() {
    let html = render(empty_app);
    assert!(!html.contains("kit-relay__lane-wrap"));
    assert!(html.contains("kit-relay__log"));
    assert!(html.contains("Task Relay Playback"));
}

#[test]
fn single_agent_draws_one_tile_and_no_connectors() {
    let html = render(single_app);
    assert_eq!(html.matches("class=\"kit-relay__tile\"").count(), 1);
    assert!(!html.contains("class=\"kit-relay__link\""));
}

#[test]
fn events_sort_by_time_whatever_order_the_host_gives() {
    let events = sample_events();
    let sorted = sorted_events(&events);
    let times: Vec<f64> = sorted.iter().map(|event| event.at).collect();
    assert!(times.windows(2).all(|pair| pair[0] <= pair[1]));
    assert_eq!(times.first().copied(), Some(0.0));
    assert_eq!(times.last().copied(), Some(15_000.0));
    assert_eq!(run_length(&events), 15_000.0);
}

#[test]
fn holder_moves_at_each_handoff_time() {
    let events = sample_events();
    let agents = sample_agents();
    let sorted = sorted_events(&events);
    assert_eq!(holder_index(&agents, &sorted, 0.0), 0);
    assert_eq!(holder_index(&agents, &sorted, 1_799.0), 0);
    assert_eq!(holder_index(&agents, &sorted, 1_800.0), 1);
    assert_eq!(holder_index(&agents, &sorted, 6_400.0), 2);
    assert_eq!(holder_index(&agents, &sorted, 11_800.0), 3);
}

#[test]
fn tile_states_mark_the_holder_waiting_and_those_who_handed_on_done() {
    let events = sample_events();
    let agents = sample_agents();
    let sorted = sorted_events(&events);
    assert_eq!(
        tile_states(&agents, &sorted, 2_000.0, false),
        vec![
            TileState::Done,
            TileState::Holding,
            TileState::Waiting,
            TileState::Waiting
        ]
    );
    assert_eq!(
        tile_states(&agents, &sorted, 16_000.0, true),
        vec![TileState::Done; 4]
    );
}

#[test]
fn connector_fills_for_the_transit_window_after_its_handoff() {
    let events = sample_events();
    let agents = sample_agents();
    let sorted = sorted_events(&events);
    let at_2000 = link_states(&agents, &sorted, 2_000.0);
    assert_eq!(at_2000[0], LinkState::Filling);
    assert_eq!(at_2000[1], LinkState::Pending);
    assert_eq!(link_states(&agents, &sorted, 2_400.0)[0], LinkState::Filled);
}

#[test]
fn total_cost_sums_only_the_steps_whose_time_has_passed() {
    let events = sample_events();
    assert!((total_cost(&events, 0.0) - 0.004).abs() < 1e-9);
    assert!((total_cost(&events, 2_000.0) - 0.016).abs() < 1e-9);
    assert!((total_cost(&events, 20_000.0) - 0.210).abs() < 1e-9);
}

#[test]
fn outcome_appears_only_at_the_finishing_step() {
    let events = sample_events();
    let sorted = sorted_events(&events);
    assert_eq!(outcome_at(&sorted, 14_999.0), None);
    assert_eq!(
        outcome_at(&sorted, 15_000.0),
        Some((
            RelayOutcome::Approved,
            "Approved: summary ready to send".to_string()
        ))
    );
}

#[test]
fn crossings_report_handoffs_and_finish_within_the_tick_window() {
    let events = sample_events();
    let sorted = sorted_events(&events);
    assert_eq!(
        crossings(&sorted, 1_700.0, 1_900.0),
        vec![RelayCrossing::Handoff {
            from: "intake".into(),
            to: "investigator".into(),
        }]
    );
    assert_eq!(
        crossings(&sorted, 14_900.0, 15_000.0),
        vec![RelayCrossing::Finish]
    );
    assert!(crossings(&sorted, 0.0, 100.0).is_empty());
}

#[test]
fn receive_moment_is_zero_for_the_first_agent_and_the_first_handoff_otherwise() {
    let events = sample_events();
    let agents = sample_agents();
    assert_eq!(receive_at(&agents, &events, "intake"), Some(0.0));
    assert_eq!(receive_at(&agents, &events, "investigator"), Some(1_800.0));
    assert_eq!(receive_at(&agents, &events, "nobody"), None);
}

#[test]
fn card_lists_only_the_steps_of_its_agent() {
    let events = sample_events();
    let sorted = sorted_events(&events);
    let steps = agent_steps(&sorted, "investigator");
    assert_eq!(steps.len(), 2);
    assert!(steps.iter().all(|event| event.agent == "investigator"));
}

#[test]
fn default_cost_is_two_places_with_a_less_than_figure_under_a_cent() {
    assert_eq!(default_cost(0.0), "$0.00");
    assert_eq!(default_cost(0.004), "<$0.01");
    assert_eq!(default_cost(0.01), "$0.01");
    assert_eq!(default_cost(12.5), "$12.50");
}

#[test]
fn clock_reads_minutes_and_seconds() {
    assert_eq!(clock_text(0.0), "0:00");
    assert_eq!(clock_text(65_400.0), "1:05");
}

#[test]
fn keys_move_between_tiles_without_wrapping() {
    assert_eq!(tile_step(4, 0, TileKey::Left), Some(0));
    assert_eq!(tile_step(4, 3, TileKey::Right), Some(3));
    assert_eq!(tile_step(4, 1, TileKey::Right), Some(2));
    assert_eq!(tile_step(4, 1, TileKey::End), Some(3));
    assert_eq!(tile_step(4, 2, TileKey::Home), Some(0));
    assert_eq!(tile_step(0, 0, TileKey::Home), None);
}

#[test]
fn clock_advance_stops_at_the_run_length() {
    assert_eq!(advance(14_950.0, 1.0, 15_000.0), 15_000.0);
    assert_eq!(advance(0.0, 4.0, 15_000.0), 400.0);
}

#[test]
fn speed_falls_back_to_one_when_not_usable() {
    assert_eq!(effective_speed(0.0), 1.0);
    assert_eq!(effective_speed(f64::NAN), 1.0);
    assert_eq!(effective_speed(2.0), 2.0);
}

#[test]
fn accent_defaults_by_position_and_a_given_colour_wins() {
    let mut given = agent("x", "X", "Role", "Model");
    assert_eq!(accent_for(&given, 0), "var(--kit-id-1)");
    assert_eq!(accent_for(&given, 6), "var(--kit-id-1)");
    given.color = Some("#0f766e".into());
    assert_eq!(accent_for(&given, 3), "#0f766e");
}

#[test]
fn identity_mark_shape_is_stable_and_in_range() {
    assert!(mark_shape("intake") < 4);
}

#[test]
fn footer_text_falls_back_to_the_latest_step_of_the_holder() {
    let events = sample_events();
    let agents = sample_agents();
    let sorted = sorted_events(&events);
    assert_eq!(
        doing_text(&agents[0], &sorted, 2_000.0),
        "Classified the request; handing to the investigator"
    );
    assert_eq!(doing_text(&agents[1], &sorted, 2_000.0), "Holds the task");
}

#[test]
fn an_agent_card_total_skips_a_step_whose_cost_is_not_a_number() {
    let events = vec![
        handoff(100.0, "a", "b", "Hands over", 0.25),
        handoff(200.0, "a", "b", "Hands over again", f64::NAN),
    ];
    let sorted = sorted_events(&events);
    let steps = agent_steps(&sorted, "a");
    assert_eq!(default_cost(steps_cost(&steps)), "$0.25");
}
