//! Gallery demo for the run state diagram: one agent run that the buttons step through.
//! The host owns `current` and the counts. Approve and reject answer the waiting step the
//! way a reviewer would, and reset puts the run back to its first state.

use dioxus::prelude::*;
use rv2_kit::agents::run_state_diagram::{
    Agent, RunStateDiagram, Selection, State, StateKind, Transition,
};

/// The states that the stepping button walks through, after the first state.
const SCRIPT: [&str; 8] = [
    "search", "search", "read", "checks", "fix", "checks", "summary", "finish",
];

fn node(id: &str, label: &str, kind: StateKind, visits: u64, col: u32, row: u32) -> State {
    State {
        kind,
        visits: Some(visits),
        col: Some(col),
        row: Some(row),
        ..State::new(id, label)
    }
}

fn demo_states() -> Vec<State> {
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

fn demo_moves() -> Vec<Transition> {
    let mut recall = Transition::new("plan", "recall", "recall");
    recall.count = Some(1);
    vec![
        recall,
        Transition::new("recall", "plan", "not enough"),
        Transition::new("plan", "search", "needs data"),
        Transition::new("search", "search", "retry"),
        Transition::new("search", "read", "tool result"),
        Transition::new("read", "plan", "not enough"),
        Transition::new("plan", "wait", "needs approval"),
        Transition::new("wait", "search", "approved"),
        Transition::new("plan", "delegate", "too big alone"),
        Transition::new("delegate", "read", "subtask report"),
        Transition::new("read", "checks", "code changed"),
        Transition::new("checks", "fix", "failing"),
        Transition::new("fix", "checks", "patched"),
        Transition::new("checks", "summary", "all green"),
        Transition::new("read", "summary", "has the answer"),
        Transition::new("summary", "finish", "sent"),
    ]
}

/// Moves the run to `target`, counting the move when the diagram has one from here.
fn go(
    target: &str,
    current: Signal<String>,
    moves: Signal<Vec<Transition>>,
    states: Signal<Vec<State>>,
) {
    let mut current = current;
    let mut moves = moves;
    let mut states = states;
    let here = current.peek().clone();
    {
        let mut list = moves.write();
        if let Some(m) = list.iter().position(|t| t.from == here && t.to == target) {
            list[m].count = Some(list[m].count.unwrap_or(0) + 1);
        }
    }
    {
        let mut all = states.write();
        if let Some(s) = all.iter_mut().find(|s| s.id == target) {
            s.visits = Some(s.visits.unwrap_or(0) + 1);
        }
    }
    current.set(target.to_string());
}

fn describe(selection: Option<Selection>) -> String {
    match selection {
        None => "Card closed".to_string(),
        Some(Selection::State(state)) => format!("Opened state: {}", state.label),
        Some(Selection::Transition(t)) => format!("Opened move: {}", t.label),
    }
}

#[component]
pub fn RunStateDiagramDemo() -> Element {
    let current = use_signal(|| "plan".to_string());
    let states = use_signal(demo_states);
    let moves = use_signal(demo_moves);
    let step = use_signal(|| 0_usize);
    let log = use_signal(|| "Nothing opened yet".to_string());

    let shown_states = states();
    let shown_moves = moves();
    let now = current();
    let finished = step() >= SCRIPT.len();

    rsx! {
        div { style: "display: grid; gap: var(--kit-space-3); max-width: 1040px;",
            RunStateDiagram {
                states: shown_states,
                transitions: shown_moves,
                current: Some(now.clone()),
                agent: Agent {
                    name: "Atlas".to_string(),
                    model: Some("Nova 5".to_string()),
                    mark: None,
                    logo: None,
                },
                on_approve: move |_: State| {
                    let mut step = step;
                    go("search", current, moves, states);
                    step.set(1);
                },
                on_reject: move |_: State| go("plan", current, moves, states),
                on_select: move |selection: Option<Selection>| {
                    let mut log = log;
                    log.set(describe(selection));
                },
            }
            div { style: "display: flex; flex-wrap: wrap; gap: var(--kit-space-2); align-items: center;",
                button {
                    r#type: "button",
                    disabled: now != "plan",
                    onclick: move |_| go("wait", current, moves, states),
                    "Ask reviewer"
                }
                button {
                    r#type: "button",
                    disabled: finished || now == "wait",
                    onclick: move |_| {
                        let mut step = step;
                        let index = *step.peek();
                        if let Some(target) = SCRIPT.get(index) {
                            go(target, current, moves, states);
                            step.set(index + 1);
                        }
                    },
                    "Next step"
                }
                button {
                    r#type: "button",
                    onclick: move |_| {
                        let mut current = current;
                        let mut moves = moves;
                        let mut states = states;
                        let mut step = step;
                        current.set("plan".to_string());
                        moves.set(demo_moves());
                        states.set(demo_states());
                        step.set(0);
                    },
                    "Reset run"
                }
                p { style: "margin: 0; color: var(--kit-ink-muted); font-size: var(--kit-text-sm);",
                    "{log}"
                }
            }
        }
    }
}
