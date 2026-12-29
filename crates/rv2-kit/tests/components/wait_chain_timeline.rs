//! SSR and pure-logic tests for the wait-chain timeline.

use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::wait_chain_timeline::{
    Lane, RunState, Span, SpanKind, WaitChainTimeline, critical_chain, follow_ups,
    format_default_duration, lane_edge, lane_neighbour, lane_step, move_to_lane, normalize,
    schedule, tick_step,
};

fn lane(id: &str, name: &str) -> Lane {
    Lane {
        id: id.into(),
        name: name.into(),
        ..Default::default()
    }
}

fn step(id: &str, lane: &str, duration: u64, deps: &[&str]) -> Span {
    Span {
        id: id.into(),
        name: format!("Step {id}"),
        lane: lane.into(),
        kind: SpanKind::Tool,
        duration,
        deps: deps.iter().map(|d| d.to_string()).collect(),
        ..Default::default()
    }
}

/// Plan on A; B waits for plan and runs 3 s; C waits for B and runs 2 s; D waits for plan and runs 1 s.
fn chain_fixture() -> (Vec<Span>, Vec<Lane>) {
    let lanes = vec![lane("a", "Alpha"), lane("b", "Beta")];
    let spans = vec![
        Span {
            start: Some(0),
            ..step("plan", "a", 4_000, &[])
        },
        step("build", "b", 3_000, &["plan"]),
        step("ship", "b", 2_000, &["build"]),
        step("notes", "a", 1_000, &["plan"]),
    ];
    (spans, lanes)
}

fn fixture_state() -> (Vec<Span>, Vec<Lane>, RunState) {
    let (spans, lanes) = chain_fixture();
    let spans = normalize(&spans, &lanes);
    let state = RunState::supplied(&spans, &lanes);
    (spans, lanes, state)
}

fn ids(spans: &[Span], indices: &[usize]) -> Vec<String> {
    indices.iter().map(|&i| spans[i].id.clone()).collect()
}

#[test]
fn forward_pass_starts_each_step_after_its_dependencies_and_lane() {
    let (spans, _, state) = fixture_state();
    let sched = schedule(&spans, &state);
    assert_eq!(sched.run_end, 9_000);
    assert_eq!(sched.starts[1], 4_000);
    assert_eq!(sched.starts[2], 7_000);
    assert_eq!(sched.starts[3], 4_000);
}

#[test]
fn zero_slack_chain_is_critical_and_the_side_branch_has_slack() {
    let (spans, _, state) = fixture_state();
    let sched = schedule(&spans, &state);
    assert_eq!(
        ids(&spans, &critical_chain(&spans, &sched)),
        ["plan", "build", "ship"]
    );
    assert_eq!(sched.slack[3], 4_000);
    assert!(!sched.is_critical(3));
}

#[test]
fn shortening_a_span_with_slack_leaves_the_run_end_alone() {
    let (spans, _, mut state) = fixture_state();
    state.durations.insert("notes".into(), 500);
    let sched = schedule(&spans, &state);
    assert_eq!(sched.run_end, 9_000);
}

#[test]
fn shortening_a_critical_span_lowers_the_run_end_by_what_it_saved() {
    let (spans, _, mut state) = fixture_state();
    state.durations.insert("build".into(), 1_000);
    let sched = schedule(&spans, &state);
    assert_eq!(sched.run_end, 7_000);
}

#[test]
fn a_shortening_that_moves_the_chain_changes_its_members() {
    let (spans, _, mut state) = fixture_state();
    state.durations.insert("build".into(), 500);
    let sched = schedule(&spans, &state);
    assert_eq!(sched.run_end, 6_500);
    assert!(sched.is_critical(0));
    assert!(sched.is_critical(1));
    assert!(sched.is_critical(2));
}

#[test]
fn cycles_and_unknown_ids_are_dropped_without_panicking() {
    let lanes = vec![lane("a", "Alpha")];
    let spans = normalize(
        &[
            step("x", "a", 1_000, &["y", "ghost"]),
            step("y", "a", 1_000, &["x"]),
        ],
        &lanes,
    );
    let state = RunState::supplied(&spans, &lanes);
    let sched = schedule(&spans, &state);
    assert_eq!(sched.edges.len(), 1);
    assert!(sched.run_end >= 2_000);
}

#[test]
fn normalize_drops_unknown_lanes_and_raises_short_durations() {
    let lanes = vec![lane("a", "Alpha")];
    let spans = normalize(
        &[
            step("ok", "a", 100, &[]),
            step("lost", "nowhere", 1_000, &[]),
            step("ok", "a", 9_000, &[]),
        ],
        &lanes,
    );
    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].duration, 500);
}

#[test]
fn default_duration_format_reads_seconds_then_minutes() {
    assert_eq!(format_default_duration(20_000), "20 seconds");
    assert_eq!(format_default_duration(1_000), "1 second");
    assert_eq!(format_default_duration(22_500), "22.5 seconds");
    assert_eq!(format_default_duration(400), "0.4 seconds");
    assert_eq!(format_default_duration(65_000), "1 min 5 s");
}

#[test]
fn tick_step_rounds_up_to_one_two_or_five() {
    assert_eq!(tick_step(1), 1);
    assert_eq!(tick_step(10_800), 20_000);
    assert_eq!(tick_step(4_000), 5_000);
}

#[test]
fn lane_navigation_follows_lane_order_and_time() {
    let (spans, lanes, state) = fixture_state();
    let sched = schedule(&spans, &state);
    let lane_ids: Vec<String> = lanes.iter().map(|l| l.id.clone()).collect();
    assert_eq!(lane_neighbour(&state, &lane_ids, "build", false), None);
    assert_eq!(
        lane_neighbour(&state, &lane_ids, "build", true),
        Some("ship".into())
    );
    assert_eq!(
        lane_edge(&state, &lane_ids, "ship", false),
        Some("build".into())
    );
    assert_eq!(
        lane_edge(&state, &lane_ids, "build", true),
        Some("ship".into())
    );
    assert_eq!(
        lane_step(&spans, &state, &sched, &lane_ids, "notes", true),
        Some("build".into())
    );
}

#[test]
fn moving_a_span_pins_its_start_as_a_floor_and_queues_behind_its_new_lane() {
    let (spans, lanes, state) = fixture_state();
    let sched = schedule(&spans, &state);
    let lane_ids: Vec<String> = lanes.iter().map(|l| l.id.clone()).collect();
    let moved = move_to_lane(&spans, &state, &sched, &lane_ids, "notes", true)
        .expect("beta is below alpha");
    assert_eq!(moved.floors.get("notes"), Some(&4_000));
    assert_eq!(moved.lanes["b"], ["build", "notes", "ship"]);
    let after = schedule(&spans, &moved);
    assert_eq!(after.starts[3], 7_000);
}

#[test]
fn follow_ups_lists_dependents_in_time_order() {
    let (spans, _, state) = fixture_state();
    let sched = schedule(&spans, &state);
    assert_eq!(
        ids(&spans, &follow_ups(&sched, 0)),
        ["plan", "build", "notes", "ship"]
    );
}

fn demo_like() -> Element {
    let lanes = vec![lane("a", "Alpha"), lane("b", "Beta")];
    let mut plan = step("plan", "a", 4_000, &[]);
    plan.kind = SpanKind::Agent;
    plan.start = Some(0);
    let mut build = step("build", "b", 3_000, &["plan"]);
    build.detail = vec!["src/one.rs".into()];
    let mut broken = step("broken", "a", 2_000, &["plan"]);
    broken.failed = true;
    rsx! {
        WaitChainTimeline {
            title: "Test run",
            lanes,
            spans: vec![plan, build, broken, step("cycle", "b", 1_000, &["cycle"])],
        }
    }
}

#[test]
fn rest_state_draws_every_lane_bar_and_the_end_line() {
    let html = render(demo_like);
    assert!(html.contains("aria-label=\"Test run\""));
    assert_eq!(html.matches("class=\"kit-wct__row\"").count(), 2);
    assert_eq!(html.matches("class=\"kit-wct__bar\"").count(), 4);
    assert!(html.contains("class=\"kit-wct__end\""));
    assert!(!html.contains("class=\"kit-wct__baseline\""));
}

#[test]
fn rest_state_holds_the_hint_and_an_inert_reset_control() {
    let html = render(demo_like);
    assert!(html.contains("class=\"kit-wct__hint\""));
    assert!(html.contains("disabled"));
    assert!(html.contains("Reset what-if"));
}

#[test]
fn critical_and_failed_bars_are_marked_and_the_card_stays_closed() {
    let html = render(demo_like);
    assert!(html.contains("data-failed=\"true\""));
    assert!(html.contains("aria-expanded=\"false\""));
    assert!(!html.contains("class=\"kit-wct__card\""));
    assert!(!html.contains("kit-wct__card-note"));
}

#[test]
fn unknown_and_cyclic_connectors_are_not_drawn() {
    let html = render(demo_like);
    assert_eq!(html.matches("class=\"kit-wct__link\"").count(), 2);
}

fn empty_run() -> Element {
    rsx! {
        WaitChainTimeline { lanes: Vec::<Lane>::new(), spans: Vec::<Span>::new(), title: "Empty" }
    }
}

#[test]
fn empty_run_shows_head_and_scale_only() {
    let html = render(empty_run);
    assert!(html.contains("0 spans"));
    assert!(!html.contains("class=\"kit-wct__end\""));
    assert!(!html.contains("class=\"kit-wct__hint\""));
    assert!(!html.contains("class=\"kit-wct__row\""));
}

fn no_hint() -> Element {
    let (spans, lanes) = chain_fixture();
    rsx! {
        WaitChainTimeline { lanes, spans, hint: None }
    }
}

#[test]
fn hint_false_hides_the_hint_line() {
    let html = render(no_hint);
    assert!(!html.contains("class=\"kit-wct__hint\""));
}

thread_local! {
    static WITH_LATE_SPAN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn growing_app() -> Element {
    let (mut spans, lanes) = chain_fixture();
    if WITH_LATE_SPAN.with(|flag| flag.get()) {
        spans.push(Span {
            name: "Late arrival".into(),
            ..step("late", "b", 1_000, &[])
        });
    }
    rsx! { WaitChainTimeline { lanes, spans } }
}

#[test]
fn a_span_the_host_adds_after_mount_renders_on_its_lane() {
    WITH_LATE_SPAN.with(|flag| flag.set(false));
    let mut dom = VirtualDom::new(growing_app);
    dom.rebuild_in_place();
    assert!(!dioxus_ssr::render(&dom).contains("Late arrival"));
    WITH_LATE_SPAN.with(|flag| flag.set(true));
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    assert!(dioxus_ssr::render(&dom).contains("Late arrival"));
}
