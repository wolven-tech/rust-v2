//! Token readiness net: the structure amendment's acceptance checks, as SSR renders and pure logic.

use dioxus::prelude::*;
use rv2_kit::components::token_readiness_net::{
    AutoRun, MIN_LEGIBLE_SCALE, Net, NetError, NetEvent, Place, RunStatus, StepStatus,
    TokenReadinessNet, Transition, accessible_name, dot_offsets, fit_scale, inputs_text,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn demo_places() -> Vec<Place> {
    vec![
        Place::new("schema", "Schema ready", 0.0, 1.0).with_tokens(2),
        Place::new("brief", "Client brief", 2.0, 0.0),
        Place::new("tests", "Tests green", 4.0, 0.0),
        Place::new("docs", "Docs written", 2.0, 2.0),
        Place::new("copy", "Copy approved", 4.0, 2.0),
        Place::new("live", "Live", 6.0, 1.0).end(),
    ]
}

fn demo_transitions() -> Vec<Transition> {
    vec![
        Transition::new("migrate", "Migrate schema", 1.0, 0.0)
            .takes(&["schema"])
            .gives(&["brief"])
            .by_agent("data", "Data agent", None),
        Transition::new("update", "Update client", 3.0, 0.0)
            .takes(&["brief"])
            .gives(&["tests"])
            .by_agent("client", "Client agent", None),
        Transition::new("changelog", "Draft changelog", 1.0, 2.0)
            .takes(&["schema"])
            .gives(&["docs"])
            .by_agent("docs", "Docs agent", None),
        Transition::new("review", "Review copy", 3.0, 2.0)
            .takes(&["docs"])
            .gives(&["copy"])
            .by_agent("editor", "Editor agent", None),
        Transition::new("ship", "Ship to live", 5.0, 1.0)
            .takes(&["tests", "copy"])
            .gives(&["live"])
            .by_person("Release lead", None),
    ]
}

fn demo_auto() -> Vec<AutoRun> {
    ["migrate", "changelog", "update", "review", "ship"]
        .iter()
        .map(|id| AutoRun::One(id.to_string()))
        .collect()
}

fn demo_net() -> Net {
    Net::new(
        &demo_places(),
        &demo_transitions(),
        &demo_auto(),
        true,
        1200,
    )
    .expect("demo net is consistent")
}

fn tick_until(net: &mut Net, limit_ms: u32, mut done: impl FnMut(&Net) -> bool) -> u32 {
    let mut elapsed = 0;
    while elapsed < limit_ms && !done(net) {
        net.advance(100);
        elapsed += 100;
    }
    elapsed
}

fn step(net: &Net, id: &str) -> StepStatus {
    net.status_of(net.step_index(id).expect("known step"))
}

fn app_default() -> Element {
    rsx! {
        TokenReadinessNet {
            run_name: "Launch 3.1",
            places: demo_places(),
            transitions: demo_transitions(),
            auto_run: demo_auto(),
            loop_run: true,
        }
    }
}

fn app_dangling() -> Element {
    let mut transitions = demo_transitions();
    transitions.push(
        Transition::new("broken", "Broken", 1.0, 3.0)
            .takes(&["nowhere"])
            .gives(&["live"]),
    );
    rsx! {
        TokenReadinessNet {
            run_name: "Launch 3.1",
            places: demo_places(),
            transitions,
        }
    }
}

#[test]
fn rest_state_shows_counters_and_step_names_at_start() {
    let html = render(app_default);
    assert!(html.contains("Launch 3.1"));
    assert!(html.contains("2 tokens in flight"));
    assert!(html.contains("0/5 fired"));
    assert!(html.contains("Migrate schema, Data agent, ready"));
    assert!(html.contains("Ship to live, Release lead, waiting for inputs"));
}

#[test]
fn rest_state_has_no_popover_and_names_the_canvas() {
    let html = render(app_default);
    assert!(!html.contains("role=\"dialog\""));
    assert!(html.contains("kit-trn__viewport"));
    assert!(html.contains("role=\"status\""));
}

#[test]
fn dangling_place_id_is_rejected_and_announced() {
    let html = render(app_dangling);
    assert!(html.contains("role=\"alert\""));
    assert!(html.contains("unknown place"));
    assert!(!html.contains("kit-trn__viewport"));
}

#[test]
fn partial_inputs_show_count_and_do_not_fire() {
    let places = vec![
        Place::new("a", "Brief", 0.0, 0.0).with_tokens(1),
        Place::new("b", "Spec", 0.0, 1.0),
        Place::new("out", "Done", 2.0, 0.0).end(),
    ];
    let transitions = vec![
        Transition::new("join", "Integrate", 1.0, 0.0)
            .takes(&["a", "b"])
            .gives(&["out"])
            .by_agent("qa", "QA agent", None),
    ];
    let mut net = Net::new(&places, &transitions, &[], true, 1200).unwrap();
    net.advance(100);
    assert_eq!(net.held_inputs(0), 1);
    assert_eq!(inputs_text(1, 2), "1/2 inputs");
    assert_eq!(step(&net, "join"), StepStatus::WaitingForInputs);
    assert!(!net.fire(0));
}

fn join_places(second_token: u32) -> Vec<Place> {
    vec![
        Place::new("a", "Brief", 0.0, 0.0).with_tokens(1),
        Place::new("b", "Spec", 0.0, 1.0).with_tokens(second_token),
        Place::new("out", "Done", 2.0, 0.0).end(),
    ]
}

fn join_transitions() -> Vec<Transition> {
    vec![
        Transition::new("join", "Integrate", 1.0, 0.0)
            .takes(&["a", "b"])
            .gives(&["out"])
            .by_agent("qa", "QA agent", None),
    ]
}

#[test]
fn second_input_makes_auto_agent_step_start_on_its_own() {
    let auto = vec![AutoRun::One("join".into())];
    let mut waiting = Net::new(&join_places(0), &join_transitions(), &auto, false, 1200).unwrap();
    waiting.advance(100);
    assert_eq!(step(&waiting, "join"), StepStatus::WaitingForInputs);

    let mut ready = Net::new(&join_places(1), &join_transitions(), &auto, false, 1200).unwrap();
    ready.advance(100);
    assert_eq!(step(&ready, "join"), StepStatus::Working);
    assert!(ready.take_events().contains(&NetEvent::Started(0)));
}

#[test]
fn completion_moves_one_token_per_input_and_output_and_conserves_the_count() {
    let mut net = demo_net();
    let mut ticks_with_two = 0;
    let limit = 60_000;
    let mut elapsed = 0;
    while step(&net, "ship") != StepStatus::NeedsApproval && elapsed < limit {
        assert_eq!(net.tokens_in_flight(), 2, "count at {elapsed} ms");
        ticks_with_two += 1;
        net.advance(100);
        elapsed += 100;
    }
    assert!(ticks_with_two > 0);
    assert_eq!(step(&net, "ship"), StepStatus::NeedsApproval);
}

#[test]
fn person_step_waits_for_approve_and_then_completes_into_live() {
    let mut net = demo_net();
    tick_until(&mut net, 60_000, |n| {
        step(n, "ship") == StepStatus::NeedsApproval
    });
    tick_until(&mut net, 20_000, |_| false);
    assert_eq!(step(&net, "ship"), StepStatus::NeedsApproval);
    assert_eq!(net.tokens_at("live"), Some(0));
    assert!(net.fire(net.step_index("ship").unwrap()));
    tick_until(&mut net, 10_000, |n| n.tokens_at("live") == Some(1));
    assert_eq!(net.tokens_at("live"), Some(1));
    assert_eq!(net.run_status(), RunStatus::Done);
}

#[test]
fn pause_freezes_tokens_and_working_steps_then_resume_continues() {
    let mut net = demo_net();
    net.advance(500);
    let before = (
        net.tokens_in_flight(),
        net.fired_count(),
        step(&net, "migrate"),
    );
    net.set_paused(true);
    assert_eq!(net.run_status(), RunStatus::Paused);
    for _ in 0..80 {
        net.advance(100);
    }
    let frozen = (
        net.tokens_in_flight(),
        net.fired_count(),
        step(&net, "migrate"),
    );
    assert_eq!(before, frozen);
    assert!(net.take_events().contains(&NetEvent::Paused));
    net.set_paused(false);
    tick_until(&mut net, 10_000, |n| n.fired_count() > 0);
    assert!(net.fired_count() > 0);
}

#[test]
fn reset_returns_every_place_and_step_to_its_start() {
    let mut net = demo_net();
    tick_until(&mut net, 10_000, |n| n.fired_count() >= 2);
    net.reset();
    assert_eq!(net.tokens_at("schema"), Some(2));
    assert_eq!(net.tokens_at("live"), Some(0));
    assert_eq!(net.fired_count(), 0);
    assert!(net.is_paused());
    assert_eq!(step(&net, "migrate"), StepStatus::Ready);
    assert_eq!(step(&net, "update"), StepStatus::WaitingForInputs);
}

#[test]
fn loop_restarts_from_starting_tokens_after_done() {
    let mut net = demo_net();
    tick_until(&mut net, 60_000, |n| {
        step(n, "ship") == StepStatus::NeedsApproval
    });
    net.fire(net.step_index("ship").unwrap());
    tick_until(&mut net, 10_000, |n| n.run_status() == RunStatus::Done);
    assert_eq!(net.run_status(), RunStatus::Done);
    tick_until(&mut net, 4_000, |n| n.tokens_at("schema") == Some(2));
    assert_eq!(net.tokens_at("schema"), Some(2));
    assert_eq!(net.tokens_at("live"), Some(0));
    assert_eq!(net.fired_count(), 0);
}

#[test]
fn without_loop_the_run_stays_done_until_reset() {
    let mut net = Net::new(
        &demo_places(),
        &demo_transitions(),
        &demo_auto(),
        false,
        1200,
    )
    .unwrap();
    tick_until(&mut net, 60_000, |n| {
        step(n, "ship") == StepStatus::NeedsApproval
    });
    net.fire(net.step_index("ship").unwrap());
    tick_until(&mut net, 10_000, |n| n.run_status() == RunStatus::Done);
    tick_until(&mut net, 10_000, |_| false);
    assert_eq!(net.run_status(), RunStatus::Done);
    assert_eq!(net.tokens_at("live"), Some(1));
    net.reset();
    assert_eq!(net.tokens_at("live"), Some(0));
}

#[test]
fn unknown_place_is_rejected_at_construction() {
    let transitions = vec![Transition::new("x", "X", 1.0, 0.0).takes(&["nowhere"])];
    let result = Net::new(&demo_places(), &transitions, &[], true, 1200);
    assert!(matches!(result, Err(NetError::UnknownPlace { .. })));
}

#[test]
fn unknown_auto_run_step_is_rejected_at_construction() {
    let auto = vec![AutoRun::Together(vec!["ghost".into()])];
    let result = Net::new(&demo_places(), &demo_transitions(), &auto, true, 1200);
    assert!(matches!(result, Err(NetError::UnknownTransition { .. })));
}

#[test]
fn canvas_order_reads_top_to_bottom_then_left_to_right() {
    let transitions = demo_transitions();
    let names: Vec<String> = demo_net()
        .canvas_order()
        .into_iter()
        .map(|i| transitions[i].label.clone())
        .collect();
    assert_eq!(
        names,
        vec![
            "Migrate schema",
            "Update client",
            "Ship to live",
            "Draft changelog",
            "Review copy",
        ]
    );
}

#[test]
fn working_step_announces_start_and_fire_in_words() {
    let mut net = demo_net();
    net.advance(100);
    let events = net.take_events();
    let words: Vec<String> = events
        .iter()
        .filter_map(|event| net.describe(event))
        .collect();
    assert!(
        words
            .iter()
            .any(|w| w == "Migrate schema started by Data agent.")
    );
    tick_until(&mut net, 10_000, |n| n.fired_count() >= 1);
    let fired: Vec<String> = net
        .take_events()
        .iter()
        .filter_map(|event| net.describe(event))
        .collect();
    assert!(fired.iter().any(|w| w.ends_with("fired.")));
}

#[test]
fn pause_announcement_carries_token_and_fired_counts() {
    let mut net = demo_net();
    net.set_paused(true);
    let words: Vec<String> = net
        .take_events()
        .iter()
        .filter_map(|event| net.describe(event))
        .collect();
    assert_eq!(
        words,
        vec!["Paused. 2 tokens in flight, 0 of 5 fired.".to_string()]
    );
}

#[test]
fn fit_scale_never_exceeds_natural_and_clamps_to_legible() {
    assert_eq!(fit_scale(1000.0, None), 1.0);
    assert_eq!(fit_scale(1000.0, Some(2000.0)), 1.0);
    assert!((fit_scale(1000.0, Some(800.0)) - 0.8).abs() < 1e-9);
    assert_eq!(fit_scale(1000.0, Some(300.0)), MIN_LEGIBLE_SCALE);
}

#[test]
fn dot_offsets_draw_one_dot_per_token_up_to_six() {
    assert!(dot_offsets(0).is_empty());
    assert_eq!(dot_offsets(1), vec![(0.0, 0.0)]);
    for n in 2..=6 {
        assert_eq!(dot_offsets(n).len(), n as usize);
    }
    assert_eq!(dot_offsets(9).len(), 6);
}

#[test]
fn accessible_name_carries_step_agent_and_state_word() {
    assert_eq!(
        accessible_name("Integrate", "QA agent", StepStatus::WaitingForInputs),
        "Integrate, QA agent, waiting for inputs"
    );
    assert_eq!(
        accessible_name("Ship to live", "Release lead", StepStatus::NeedsApproval),
        "Ship to live, Release lead, needs approval"
    );
}
