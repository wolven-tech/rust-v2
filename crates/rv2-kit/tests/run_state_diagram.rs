//! SSR and pure-logic checks for the run state diagram. The gallery run renders one
//! current state with its start marker, one visit and one taken move. Filtering,
//! placement, durations and accessible names follow their rules, and the stylesheet
//! uses rv2 registers only and stops motion under reduced motion.

use dioxus::prelude::*;
use rv2_kit::agents::run_state_diagram::{
    Agent, RunStateDiagram, State, StateKind, Tool, Transition, abbreviate, default_duration,
    grid_cells, move_name, state_name, usable,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn node(id: &str, label: &str, kind: StateKind, visits: u64, col: u32, row: u32) -> State {
    State {
        kind,
        visits: Some(visits),
        col: Some(col),
        row: Some(row),
        ..State::new(id, label)
    }
}

fn gallery_states() -> Vec<State> {
    let mut plan = node("plan", "Plan", StateKind::Normal, 1, 0, 1);
    plan.time_ms = Some(4_200.0);
    vec![
        plan,
        node("recall", "Recall notes", StateKind::Normal, 1, 1, 0),
        node("search", "Call search tool", StateKind::Normal, 0, 1, 1),
        node("wait", "Wait for reviewer", StateKind::Waiting, 0, 1, 2),
        node("delegate", "Delegate", StateKind::Normal, 0, 2, 2),
        node("read", "Read results", StateKind::Normal, 0, 2, 1),
        node("checks", "Run checks", StateKind::Normal, 0, 3, 0),
        node("fix", "Fix failure", StateKind::Error, 0, 4, 2),
        node("summary", "Write summary", StateKind::Normal, 0, 4, 1),
        node("finish", "Finish", StateKind::Final, 0, 5, 1),
    ]
}

fn gallery_moves() -> Vec<Transition> {
    let mut recall = Transition::new("plan", "recall", "recall");
    recall.count = Some(1);
    let plan = |to: &str, label: &str| Transition::new("plan", to, label);
    vec![
        recall,
        Transition::new("recall", "plan", "not enough"),
        plan("search", "needs data"),
        Transition::new("search", "search", "retry"),
        Transition::new("search", "read", "tool result"),
        Transition::new("read", "plan", "not enough"),
        plan("wait", "needs approval"),
        Transition::new("wait", "search", "approved"),
        plan("delegate", "too big alone"),
        Transition::new("delegate", "read", "subtask report"),
        Transition::new("read", "checks", "code changed"),
        Transition::new("checks", "fix", "failing"),
        Transition::new("fix", "checks", "patched"),
        Transition::new("checks", "summary", "all green"),
        Transition::new("read", "summary", "has the answer"),
        Transition::new("summary", "finish", "sent"),
    ]
}

fn agent() -> Agent {
    Agent {
        name: "Atlas".into(),
        model: Some("Nova 5".into()),
        ..Default::default()
    }
}

fn gallery_app() -> Element {
    rsx! {
        RunStateDiagram {
            states: gallery_states(),
            transitions: gallery_moves(),
            current: Some("plan".to_string()),
            agent: agent(),
        }
    }
}

fn waiting_app() -> Element {
    rsx! {
        RunStateDiagram {
            states: gallery_states(),
            transitions: gallery_moves(),
            current: Some("wait".to_string()),
            agent: agent(),
            on_approve: move |_| {},
            on_reject: move |_| {},
        }
    }
}

fn tools_app() -> Element {
    let mut fetch = State::new("fetch", "Fetch");
    fetch.tools = (1..=4)
        .map(|n| Tool {
            name: format!("Tool {n}"),
            logo: None,
        })
        .collect();
    fetch.visits = Some(2);
    rsx! {
        RunStateDiagram {
            states: vec![fetch],
            transitions: Vec::<Transition>::new(),
            agent: agent(),
        }
    }
}

fn empty_app() -> Element {
    rsx! {
        RunStateDiagram {
            states: Vec::<State>::new(),
            transitions: Vec::<Transition>::new(),
            agent: agent(),
        }
    }
}

#[test]
fn gallery_renders_one_current_state_and_its_start_marker() {
    let html = render(gallery_app);
    assert_eq!(html.matches("data-current=\"true\"").count(), 1);
    assert_eq!(html.matches("kit-rsd__start").count(), 1);
    assert!(
        html.contains("aria-label=\"Plan, current, visited 1 time, 0 minutes 4 seconds spent\"")
    );
}

#[test]
fn only_the_recall_move_reads_one_and_every_other_count_reads_zero() {
    let html = render(gallery_app);
    assert!(html.contains("aria-label=\"recall: Plan to Recall notes, 1 time\""));
    assert_eq!(html.matches("0 times\"").count(), 15);
    assert_eq!(html.matches("1 time\"").count(), 2);
    assert!(html.contains("aria-label=\"Recall notes, visited 1 time\""));
}

#[test]
fn waiting_error_and_final_states_are_announced_by_kind() {
    let html = render(gallery_app);
    assert!(html.contains("aria-label=\"Wait for reviewer, Waiting, not visited\""));
    assert!(html.contains("aria-label=\"Fix failure, Error, not visited\""));
    assert!(html.contains("aria-label=\"Finish, Final, not visited\""));
}

#[test]
fn approve_and_reject_stay_out_of_a_card_that_is_not_open() {
    let html = render(waiting_app);
    assert!(!html.contains("kit-rsd__approve"));
    assert!(!html.contains("kit-rsd__reject"));
}

#[test]
fn four_tools_show_two_tiles_and_a_plus_two_tile() {
    let html = render(tools_app);
    assert_eq!(html.matches("class=\"kit-rsd__tile\"").count(), 2);
    assert!(html.contains("kit-rsd__tile is-more\">+2<"));
    assert!(html.contains("kit-rsd__visits"));
    assert!(!html.contains("kit-rsd__time"));
}

#[test]
fn empty_diagram_renders_the_header_and_no_canvas() {
    let html = render(empty_app);
    assert!(html.contains("kit-rsd__head"));
    assert!(html.contains("Atlas"));
    assert!(!html.contains("kit-rsd__canvas"));
}

#[test]
fn a_current_value_matching_no_state_highlights_nothing() {
    fn app() -> Element {
        rsx! {
            RunStateDiagram {
                states: gallery_states(),
                transitions: gallery_moves(),
                current: Some("gone".to_string()),
                agent: agent(),
            }
        }
    }
    let html = render(app);
    assert_eq!(html.matches("data-current=\"true\"").count(), 0);
    assert!(!html.contains("Running"));
}

#[test]
fn usable_drops_moves_with_a_missing_end_and_repeated_ids() {
    let states = vec![State::new("a", "A"), State::new("b", "B")];
    let mut first = Transition::new("a", "b", "go");
    first.id = Some("t1".into());
    let mut repeat = Transition::new("b", "a", "back");
    repeat.id = Some("t1".into());
    let missing = Transition::new("a", "zzz", "nowhere");
    let (kept_states, kept_moves) = usable(&states, &[first.clone(), repeat, missing]);
    assert_eq!(kept_states.len(), 2);
    assert_eq!(kept_moves, vec![first]);
}

#[test]
fn grid_follows_the_shortest_path_and_keeps_pinned_cells() {
    let states = vec![
        State::new("a", "A"),
        State::new("b", "B"),
        State::new("c", "C"),
        State {
            col: Some(0),
            row: Some(2),
            ..State::new("d", "D")
        },
    ];
    let moves = vec![
        Transition::new("a", "b", "x"),
        Transition::new("b", "c", "y"),
    ];
    assert_eq!(
        grid_cells(&states, &moves),
        vec![(0, 0), (1, 0), (2, 0), (0, 2)]
    );
}

#[test]
fn a_loop_reads_as_a_retry() {
    let t = Transition::new("search", "search", "retry");
    let name = move_name(&t, "Call search tool", "Call search tool", 0);
    assert_eq!(name, "retry: retry of Call search tool, 0 times");
}

#[test]
fn durations_and_counts_are_formatted() {
    assert_eq!(default_duration(42_000.0), "42s");
    assert_eq!(default_duration(125_000.0), "2m 05s");
    assert_eq!(abbreviate(1_234), "1,234");
    assert_eq!(abbreviate(12_345), "12k");
}

#[test]
fn a_state_name_omits_time_until_the_state_is_reached() {
    let mut read = State::new("read", "Read results");
    read.time_ms = Some(9_000.0);
    assert_eq!(state_name(&read, false), "Read results, not visited");
    assert_eq!(
        state_name(&read, true),
        "Read results, current, not visited, 0 minutes 9 seconds spent"
    );
}

#[test]
fn stylesheet_uses_rv2_registers_and_stops_motion_under_reduced_motion() {
    let css = include_str!("../assets/run-state-diagram.css");
    assert!(!css.contains('#'));
    assert!(!css.contains("rgb("));
    let block = css
        .split("@media (prefers-reduced-motion: reduce)")
        .nth(1)
        .expect("reduced-motion block");
    assert!(block.contains(".kit-rsd__pulse"));
    assert!(block.contains("animation: none !important"));
}
