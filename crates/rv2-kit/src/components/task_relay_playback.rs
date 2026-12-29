//! Task relay playback: one task passing from agent to agent as a run unfolds. It shows which agent
//! holds the task, what each step cost, and the order of the handoffs. It replays a run with pause,
//! restart and replay, or shows the state at a `time` the host drives.
//!
//! Design choice: every visible state is derived from the run time at render, so a host that moves
//! `time` backwards gets the earlier state with no reset step.
//! Design choice: the holder changes at a handoff's `at`; its connector fills over `TRANSIT_MS` after
//! that moment. The receiver takes the holder treatment at `at`, not when the fill ends.
//! Design choice: the agent card lists every step the agent performed in the run, with its cost.
//! Design choice: the log is a fixed window of five lines that scrolls, and it keeps the newest line in
//! view while the run plays.
//! Design choice: the tile row uses a roving tab stop: Tab enters on the last focused tile and leaves
//! to the log, so the group is one tab stop.
//! Not implemented: the card does not flip above the lane when there is no room below. It always opens
//! under the lane. A press outside the frame does not close the card; only a press in the frame does.
//! Not implemented: with `autoPlay` off the toggle reads "Resume" at rest, since a control states its
//! action and the run has not started.
//! Browser checks: the connector fill and its trail, the pulses on completed connectors resting while
//! paused, the holder's ambient mark and name highlight, the card's position at mid and narrow widths,
//! the log glide, the playback pace at speeds 0.5 and 4, and reduced motion leaving the final state.

use dioxus::prelude::*;
use rv2_affect::dialog::tab_wrap;

use crate::agents::single_run_status_card::{format_mm_ss, initial_of};
use crate::components::series_trend_chart::non_negative;
use crate::internal::{
    KIT_CSS, class_list, focus_after_frame, focus_id, next_id, sleep, use_pin_to_end,
};

const CSS: Asset = asset!("/assets/task-relay-playback.css");

/// Clock step in run time, before `speed` scales it.
const TICK_MS: u32 = 100;
/// Run time over which a connector fills after the handoff that drives it.
const TRANSIT_MS: f64 = 600.0;
/// Seconds between the pulse starts on successive completed connectors.
const PULSE_STAGGER_S: f64 = 0.7;

/// One agent in the chain. `id` is its identity; the other fields are shown as given.
#[derive(Clone, Debug, PartialEq)]
pub struct RelayAgent {
    pub id: String,
    pub name: String,
    pub role: Option<String>,
    pub model: Option<String>,
    /// What the footer says while this agent holds the task. Defaults to its latest step text.
    pub doing: Option<String>,
    /// Accent colour. Defaults to an identity slot chosen by position in the chain.
    pub color: Option<String>,
}

/// How a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelayOutcome {
    Approved,
    Failed,
}

impl RelayOutcome {
    pub fn word(self) -> &'static str {
        match self {
            Self::Approved => "Approved",
            Self::Failed => "Failed",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Approved => "approved",
            Self::Failed => "failed",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Approved => "✓",
            Self::Failed => "✕",
        }
    }
}

/// One step of the run. `at` is milliseconds from the start of the run, not a wall-clock time.
#[derive(Clone, PartialEq)]
pub struct RelayEvent {
    pub at: f64,
    /// Id of the agent that performed the step.
    pub agent: String,
    pub text: String,
    /// Id of the agent receiving the task. Makes this step a handoff.
    pub to: Option<String>,
    /// Ends the run at this step.
    pub end: Option<RelayOutcome>,
    pub note: Option<String>,
    /// Logo of the tool used in this step, on a small light tile.
    pub logo: Option<Element>,
    /// The logo is a square that fills its tile edge to edge.
    pub logo_fill: bool,
    pub cost: Option<f64>,
}

/// Where the task is at a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileState {
    Holding,
    Waiting,
    Done,
}

impl TileState {
    pub fn word(self) -> &'static str {
        match self {
            Self::Holding => "Holding",
            Self::Waiting => "Waiting",
            Self::Done => "Done",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Holding => "holding",
            Self::Waiting => "waiting",
            Self::Done => "done",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Holding => "●",
            Self::Waiting => "○",
            Self::Done => "✓",
        }
    }
}

/// Connector between two consecutive agents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkState {
    Pending,
    Filling,
    Filled,
}

impl LinkState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Filling => "filling",
            Self::Filled => "filled",
        }
    }
}

/// A key that moves focus along the agent tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileKey {
    Left,
    Right,
    Home,
    End,
}

/// A change to the run between two clock readings, in time order.
#[derive(Clone, Debug, PartialEq)]
pub enum RelayCrossing {
    Handoff { from: String, to: String },
    Finish,
}

/// Negative, non-finite and missing times count as zero.
pub fn sanitize_ms(value: f64) -> f64 {
    non_negative(value)
}

/// Playback speed; a non-positive or non-finite rate plays at 1.
pub fn effective_speed(speed: f64) -> f64 {
    if speed.is_finite() && speed > 0.0 {
        speed
    } else {
        1.0
    }
}

/// Events ordered by `at`. The sort is stable, so events at the same time keep their order.
pub fn sorted_events(events: &[RelayEvent]) -> Vec<&RelayEvent> {
    let mut sorted: Vec<&RelayEvent> = events.iter().collect();
    sorted.sort_by(|a, b| sanitize_ms(a.at).total_cmp(&sanitize_ms(b.at)));
    sorted
}

/// The time of the last event, which is the length of the replay.
pub fn run_length(events: &[RelayEvent]) -> f64 {
    events
        .iter()
        .map(|event| sanitize_ms(event.at))
        .fold(0.0, f64::max)
}

pub fn agent_index(agents: &[RelayAgent], id: &str) -> Option<usize> {
    agents.iter().position(|agent| agent.id == id)
}

fn agent_name(agents: &[RelayAgent], id: &str) -> String {
    agent_index(agents, id)
        .map(|index| agents[index].name.clone())
        .unwrap_or_else(|| id.to_string())
}

/// Index of the agent holding the task at `at_ms`: the first agent until a handoff, then each
/// receiver in turn.
pub fn holder_index(agents: &[RelayAgent], sorted: &[&RelayEvent], at_ms: f64) -> usize {
    sorted
        .iter()
        .filter(|event| sanitize_ms(event.at) <= at_ms)
        .filter_map(|event| event.to.as_deref().and_then(|to| agent_index(agents, to)))
        .next_back()
        .unwrap_or(0)
}

/// The moment `id` received the task: 0 for the first agent, else its first handoff in.
pub fn receive_at(agents: &[RelayAgent], events: &[RelayEvent], id: &str) -> Option<f64> {
    if agents.first().is_some_and(|first| first.id == id) {
        return Some(0.0);
    }
    events
        .iter()
        .filter(|event| event.to.as_deref() == Some(id))
        .map(|event| sanitize_ms(event.at))
        .reduce(f64::min)
}

fn handed_on(sorted: &[&RelayEvent], id: &str, at_ms: f64) -> bool {
    sorted
        .iter()
        .any(|event| event.agent == id && event.to.is_some() && sanitize_ms(event.at) <= at_ms)
}

/// Holding, waiting or done for each agent. Holder and finished run are done once the run ends;
/// agents that handed the task on are done.
pub fn tile_states(
    agents: &[RelayAgent],
    sorted: &[&RelayEvent],
    at_ms: f64,
    ended: bool,
) -> Vec<TileState> {
    let holder = holder_index(agents, sorted, at_ms);
    agents
        .iter()
        .enumerate()
        .map(|(index, agent)| {
            if index == holder {
                if ended {
                    TileState::Done
                } else {
                    TileState::Holding
                }
            } else if handed_on(sorted, &agent.id, at_ms) {
                TileState::Done
            } else {
                TileState::Waiting
            }
        })
        .collect()
}

/// One connector per consecutive pair. A connector fills for `TRANSIT_MS` after its handoff.
pub fn link_states(agents: &[RelayAgent], sorted: &[&RelayEvent], at_ms: f64) -> Vec<LinkState> {
    agents
        .windows(2)
        .map(|pair| {
            let (from, to) = (pair[0].id.as_str(), pair[1].id.as_str());
            let first = sorted
                .iter()
                .filter(|event| event.agent == from && event.to.as_deref() == Some(to))
                .map(|event| sanitize_ms(event.at))
                .reduce(f64::min);
            match first {
                Some(at) if at_ms >= at + TRANSIT_MS => LinkState::Filled,
                Some(at) if at_ms >= at => LinkState::Filling,
                _ => LinkState::Pending,
            }
        })
        .collect()
}

/// The first finish at or before `at_ms`, with its text.
pub fn outcome_at(sorted: &[&RelayEvent], at_ms: f64) -> Option<(RelayOutcome, String)> {
    sorted
        .iter()
        .find(|event| event.end.is_some() && sanitize_ms(event.at) <= at_ms)
        .and_then(|event| event.end.map(|kind| (kind, event.text.clone())))
}

/// Sum of the costs of the steps at or before `at_ms`.
pub fn total_cost(events: &[RelayEvent], at_ms: f64) -> f64 {
    events
        .iter()
        .filter(|event| sanitize_ms(event.at) <= at_ms)
        .filter_map(|event| event.cost.filter(|cost| cost.is_finite()))
        .sum()
}

/// Sum of the finite step costs; a NaN or infinite cost would turn the card total into "$NaN".
pub fn steps_cost(steps: &[&RelayEvent]) -> f64 {
    steps
        .iter()
        .filter_map(|event| event.cost.filter(|cost| cost.is_finite()))
        .sum()
}

/// Steps the agent with `id` performed, in run order.
pub fn agent_steps<'a>(sorted: &[&'a RelayEvent], id: &str) -> Vec<&'a RelayEvent> {
    sorted
        .iter()
        .copied()
        .filter(|event| event.agent == id)
        .collect()
}

/// The footer text for a holder: its `doing`, else its latest step, else a fixed phrase.
pub fn doing_text(agent: &RelayAgent, sorted: &[&RelayEvent], at_ms: f64) -> String {
    if let Some(doing) = agent
        .doing
        .as_deref()
        .filter(|text| !text.trim().is_empty())
    {
        return doing.to_string();
    }
    sorted
        .iter()
        .rev()
        .find(|event| event.agent == agent.id && sanitize_ms(event.at) <= at_ms)
        .map(|event| event.text.clone())
        .unwrap_or_else(|| "Holds the task".to_string())
}

/// Playback steps that a tick crosses: handoffs and finishes with `from < at <= to`.
pub fn crossings(sorted: &[&RelayEvent], from_ms: f64, to_ms: f64) -> Vec<RelayCrossing> {
    let mut out = Vec::new();
    for event in sorted.iter().copied() {
        let at = sanitize_ms(event.at);
        if at <= from_ms || at > to_ms {
            continue;
        }
        if let Some(to) = &event.to {
            out.push(RelayCrossing::Handoff {
                from: event.agent.clone(),
                to: to.clone(),
            });
        }
        if event.end.is_some() {
            out.push(RelayCrossing::Finish);
        }
    }
    out
}

/// The clock after one tick at `pace`, never past `length`.
pub fn advance(now_ms: f64, pace: f64, length: f64) -> f64 {
    (now_ms + f64::from(TICK_MS) * pace).min(length)
}

/// Index after an arrow or Home/End press over `len` tiles. Arrows stop at the ends.
pub fn tile_step(len: usize, current: usize, key: TileKey) -> Option<usize> {
    if len == 0 {
        return None;
    }
    Some(match key {
        TileKey::Home => 0,
        TileKey::End => len - 1,
        TileKey::Left => current.saturating_sub(1),
        TileKey::Right => (current + 1).min(len - 1),
    })
}

/// `m:ss` for a run time in milliseconds.
pub fn clock_text(ms: f64) -> String {
    format_mm_ss(sanitize_ms(ms) as u64)
}

/// Dollar amount to two places; a positive amount under one cent reads as "<$0.01".
pub fn default_cost(amount: f64) -> String {
    if amount > 0.0 && amount < 0.01 {
        "<$0.01".to_string()
    } else if amount < 0.0 {
        format!("-${:.2}", -amount)
    } else {
        format!("${amount:.2}")
    }
}

/// The agent's accent, or the identity slot for its position in the chain.
pub fn accent_for(agent: &RelayAgent, position: usize) -> String {
    match agent.color.as_deref() {
        Some(color) if !color.trim().is_empty() => color.to_string(),
        _ => format!("var(--kit-id-{})", position % 6 + 1),
    }
}

/// Identity mark shape, 0 to 3, derived from the agent id so it is stable across renders.
pub fn mark_shape(id: &str) -> usize {
    let hash = id.bytes().fold(5381_u64, |h, b| {
        h.wrapping_mul(33).wrapping_add(u64::from(b))
    });
    (hash % 4) as usize
}

struct TileView {
    index: usize,
    dom_id: String,
    name: String,
    role: Option<String>,
    model: Option<String>,
    initial: String,
    shape: usize,
    accent: String,
    state: TileState,
    label: String,
}

struct LogRow {
    key: String,
    time: String,
    text: String,
    route: Option<String>,
    note: Option<String>,
    cost: Option<String>,
    /// Outcome kind attribute and label, for a finishing step.
    outcome: Option<(&'static str, String)>,
    logo: Option<Element>,
    logo_fill: bool,
    initial: String,
    shape: usize,
    accent: String,
}

struct StepRow {
    key: String,
    time: String,
    text: String,
    cost: Option<String>,
}

struct CardView {
    index: usize,
    name: String,
    role: Option<String>,
    model: Option<String>,
    steps: Vec<StepRow>,
    cost: String,
    jump_at: Option<f64>,
    jump_time: String,
    tile_id: String,
}

/// A horizontal lane of agents in chain order, a log of the run, and a footer with the holder.
#[component]
pub fn TaskRelayPlayback(
    agents: Vec<RelayAgent>,
    events: Vec<RelayEvent>,
    #[props(default)] task: Option<String>,
    #[props(default = "Task Relay Playback".to_string(), into)] title: String,
    /// Run time in milliseconds, from the host. Given, the component shows no controls.
    #[props(default)]
    time: Option<f64>,
    #[props(default = true)] auto_play: bool,
    #[props(default = 1.0)] speed: f64,
    #[props(default)] format_cost: Option<fn(f64) -> String>,
    #[props(default)] on_handoff: Option<EventHandler<(String, String)>>,
    #[props(default)] on_finish: Option<EventHandler<()>>,
    #[props(default, into)] class_name: String,
) -> Element {
    let base = use_hook(|| format!("kit-relay-{}", next_id()));
    let host_driven = time.is_some();
    let pace = effective_speed(speed);
    let log_id = format!("{base}-log");
    let close_id = format!("{base}-close");
    let jump_id = format!("{base}-jump");
    let card_dom_id = format!("{base}-card");
    let card_name_id = format!("{base}-card-name");
    use_pin_to_end(log_id.clone());

    let mut clock = use_signal(|| 0.0_f64);
    let mut playing = use_signal(|| auto_play && !host_driven);
    let mut run = use_signal(|| 0_u64);
    let mut finish_sent = use_signal(|| false);
    let mut open_card = use_signal(|| None::<usize>);
    let mut focus_tile = use_signal(|| 0_usize);
    let mut card_focus = use_signal(|| 0_usize);

    let is_playing = playing();
    let loop_events = events.clone();
    use_effect(use_reactive(
        (&is_playing, &pace, &loop_events),
        move |(running, rate, evs)| {
            // Every change to playback retires the loop it started: a loop stops when its token is stale.
            let token = *run.peek() + 1;
            run.set(token);
            if !running || host_driven || !cfg!(target_arch = "wasm32") {
                return;
            }
            spawn(async move {
                loop {
                    sleep(TICK_MS).await;
                    if *run.peek() != token || !*playing.peek() {
                        break;
                    }
                    let before = *clock.peek();
                    let length = run_length(&evs);
                    let after = advance(before, rate, length);
                    clock.set(after);
                    let mut stop = after >= length;
                    let sorted_now = sorted_events(&evs);
                    for crossing in crossings(&sorted_now, before, after) {
                        match crossing {
                            RelayCrossing::Handoff { from, to } => {
                                if let Some(handler) = on_handoff {
                                    handler.call((from, to));
                                }
                            }
                            RelayCrossing::Finish => {
                                stop = true;
                                if !*finish_sent.peek() {
                                    finish_sent.set(true);
                                    if let Some(handler) = on_finish {
                                        handler.call(());
                                    }
                                }
                            }
                        }
                    }
                    if stop {
                        playing.set(false);
                        break;
                    }
                }
            });
        },
    ));

    let now = match time {
        Some(ms) => sanitize_ms(ms),
        None => clock(),
    };
    let sorted = sorted_events(&events);
    let outcome = outcome_at(&sorted, now);
    let ended = outcome.is_some();
    let started = now > 0.0;
    let paused = !host_driven && started && !is_playing && !ended;
    let fmt_cost: fn(f64) -> String = format_cost.unwrap_or(default_cost);
    // At rest no step is passed yet, so a step sitting at 0 ms (and its cost) does not count.
    let total_text = fmt_cost(if started {
        total_cost(&events, now)
    } else {
        0.0
    });
    let elapsed_text = clock_text(now);
    let phase = if host_driven {
        "host"
    } else if ended {
        "ended"
    } else if is_playing {
        "playing"
    } else if started {
        "paused"
    } else {
        "ready"
    };
    let paused_attr = if paused { "true" } else { "false" };

    let agent_count = agents.len();
    let holder = holder_index(&agents, &sorted, now);
    let states = tile_states(&agents, &sorted, now, ended);
    let links = link_states(&agents, &sorted, now);
    let accents: Vec<String> = agents
        .iter()
        .enumerate()
        .map(|(index, agent)| accent_for(agent, index))
        .collect();
    let tile_ids: Vec<String> = (0..agent_count)
        .map(|index| format!("{base}-tile-{index}"))
        .collect();
    let tiles: Vec<TileView> = agents
        .iter()
        .enumerate()
        .map(|(index, agent)| {
            let state = states[index];
            let mut label_parts = vec![agent.name.clone()];
            label_parts.extend(agent.role.clone());
            label_parts.extend(agent.model.clone());
            label_parts.push(state.word().to_string());
            TileView {
                index,
                dom_id: tile_ids[index].clone(),
                name: agent.name.clone(),
                role: agent.role.clone(),
                model: agent.model.clone(),
                initial: initial_of(&agent.name),
                shape: mark_shape(&agent.id),
                accent: accents[index].clone(),
                state,
                label: label_parts.join(", "),
            }
        })
        .collect();

    let card_index = open_card().filter(|index| *index < agent_count);
    let card = card_index.map(|index| {
        let agent = &agents[index];
        let steps = agent_steps(&sorted, &agent.id);
        let cost = steps_cost(&steps);
        let jump_at = if host_driven {
            None
        } else {
            receive_at(&agents, &events, &agent.id)
        };
        CardView {
            index,
            name: agent.name.clone(),
            role: agent.role.clone(),
            model: agent.model.clone(),
            steps: steps
                .iter()
                .enumerate()
                .map(|(n, event)| StepRow {
                    key: format!("{base}-step-{n}"),
                    time: clock_text(event.at),
                    text: event.text.clone(),
                    cost: event.cost.filter(|cost| cost.is_finite()).map(fmt_cost),
                })
                .collect(),
            cost: fmt_cost(cost),
            jump_at,
            jump_time: jump_at.map(clock_text).unwrap_or_default(),
            tile_id: tile_ids[index].clone(),
        }
    });
    let card_controls = if card.as_ref().is_some_and(|c| c.jump_at.is_some()) {
        2
    } else {
        1
    };

    let rows: Vec<LogRow> = sorted
        .iter()
        .copied()
        .filter(|event| sanitize_ms(event.at) <= now)
        .enumerate()
        .map(|(n, event)| {
            let sender = agent_index(&agents, &event.agent);
            LogRow {
                key: format!("{base}-line-{n}"),
                time: clock_text(event.at),
                text: event.text.clone(),
                route: event.to.as_ref().map(|to| {
                    format!(
                        "From {} to {}",
                        agent_name(&agents, &event.agent),
                        agent_name(&agents, to)
                    )
                }),
                note: event.note.clone(),
                cost: event.cost.filter(|cost| cost.is_finite()).map(fmt_cost),
                outcome: event
                    .end
                    .map(|kind| (kind.as_str(), format!("{} {}", kind.symbol(), kind.word()))),
                logo: event.logo.clone(),
                logo_fill: event.logo_fill,
                initial: sender
                    .map(|i| initial_of(&agents[i].name))
                    .unwrap_or_else(|| "?".to_string()),
                shape: mark_shape(&event.agent),
                accent: sender
                    .and_then(|i| accents.get(i).cloned())
                    .unwrap_or_else(|| "var(--kit-id-6)".to_string()),
            }
        })
        .collect();

    let (holder_name, holder_doing) = agents
        .get(holder)
        .map(|agent| (agent.name.clone(), doing_text(agent, &sorted, now)))
        .unwrap_or_else(|| (String::new(), "No agents in this run".to_string()));
    let result = outcome.as_ref().map(|(kind, text)| {
        (
            kind.as_str(),
            format!("{} {}: {}", kind.symbol(), kind.word(), text),
        )
    });
    let announce = match (&outcome, holder_name.is_empty()) {
        (Some((kind, text)), _) => format!("{}: {text}", kind.word()),
        (None, false) => format!("{holder_name} holds the task"),
        (None, true) => String::new(),
    };
    let cost_announce = if ended || paused {
        format!("Run cost {total_text}")
    } else {
        String::new()
    };
    let toggle = if is_playing { "Pause" } else { "Resume" };
    let root_class = class_list("kit-relay", &class_name);
    let title_text = title.clone();
    let task_text = task.clone();

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class: root_class,
            "data-phase": phase,
            "data-paused": paused_attr,
            if card_index.is_some() {
                div { class: "kit-relay__scrim", "aria-hidden": "true", onclick: move |_| open_card.set(None) }
            }
            header { class: "kit-relay__head",
                div { class: "kit-relay__titles",
                    h2 { class: "kit-relay__title", "{title_text}" }
                    if let Some(task_line) = task_text {
                        p { class: "kit-relay__task", "{task_line}" }
                    }
                }
                div { class: "kit-relay__meta",
                    span { class: "kit-relay__total", "Cost {total_text}" }
                    span { class: "kit-relay__clock", "Elapsed {elapsed_text}" }
                }
            }
            if agent_count > 0 {
                div { class: "kit-relay__lane-wrap",
                    div { class: "kit-relay__lane", role: "group", "aria-label": "Agents in the order the task travels",
                        for tile in tiles {
                            {
                                let index = tile.index;
                                let dom_id = tile.dom_id.clone();
                                let shape = tile.shape;
                                let initial = tile.initial.clone();
                                let accent = tile.accent.clone();
                                let name = tile.name.clone();
                                let role_text = tile.role.clone();
                                let model_text = tile.model.clone();
                                let state_attr = tile.state.as_str();
                                let state_text = format!("{} {}", tile.state.symbol(), tile.state.word());
                                let aria = tile.label.clone();
                                let tab = if focus_tile() == index { "0" } else { "-1" };
                                let expanded = if card_index == Some(index) { "true" } else { "false" };
                                let link = if index > 0 { links.get(index - 1).copied() } else { None };
                                let delay = format!("{:.1}", index as f64 * PULSE_STAGGER_S);
                                let close_for_click = close_id.clone();
                                let ids_for_keys = tile_ids.clone();
                                rsx! {
                                    span { key: "{dom_id}", class: "kit-relay__slot",
                                        if let Some(link_state) = link {
                                            span { class: "kit-relay__link", "data-state": link_state.as_str(), "aria-hidden": "true",
                                                if link_state == LinkState::Filled {
                                                    span { class: "kit-relay__pulse", style: "--relay-delay: {delay}s;" }
                                                }
                                            }
                                        }
                                        button {
                                            id: "{dom_id}",
                                            r#type: "button",
                                            class: "kit-relay__tile",
                                            style: "--relay-accent: {accent};",
                                            "data-state": state_attr,
                                            "aria-label": "{aria}",
                                            "aria-haspopup": "dialog",
                                            "aria-expanded": expanded,
                                            tabindex: tab,
                                            onfocus: move |_| focus_tile.set(index),
                                            onclick: move |_| {
                                                if open_card() == Some(index) {
                                                    open_card.set(None);
                                                } else {
                                                    open_card.set(Some(index));
                                                    focus_after_frame(&close_for_click);
                                                }
                                            },
                                            onkeydown: move |event: KeyboardEvent| {
                                                let key = match event.key() {
                                                    Key::ArrowLeft => TileKey::Left,
                                                    Key::ArrowRight => TileKey::Right,
                                                    Key::Home => TileKey::Home,
                                                    Key::End => TileKey::End,
                                                    _ => return,
                                                };
                                                event.prevent_default();
                                                if let Some(next) = tile_step(ids_for_keys.len(), index, key) {
                                                    focus_tile.set(next);
                                                    focus_id(&ids_for_keys[next]);
                                                }
                                            },
                                            span { class: "kit-relay__mark is-shape-{shape}", "aria-hidden": "true", "{initial}" }
                                            span { class: "kit-relay__who",
                                                span { class: "kit-relay__name", "{name}" }
                                                if let Some(role_line) = role_text {
                                                    span { class: "kit-relay__role", "{role_line}" }
                                                }
                                            }
                                            span { class: "kit-relay__state", "{state_text}" }
                                            if let Some(model_line) = model_text {
                                                span { class: "kit-relay__model", "{model_line}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if let Some(view) = card {
                        {
                            let CardView { index, name, role, model, steps, cost, jump_at, jump_time, tile_id } = view;
                            let back_for_keys = tile_id.clone();
                            let back_for_close = tile_id.clone();
                            let back_for_jump = tile_id.clone();
                            let keys_ids = match jump_at {
                                Some(_) => vec![jump_id.clone(), close_id.clone()],
                                None => vec![close_id.clone()],
                            };
                            let jump_dom = jump_id.clone();
                            let close_dom = close_id.clone();
                            let steps_label = format!("Steps by {name}");
                            let name_for_head = name.clone();
                            rsx! {
                                div {
                                    id: "{card_dom_id}",
                                    class: "kit-relay__card",
                                    role: "dialog",
                                    "aria-modal": "true",
                                    "aria-labelledby": "{card_name_id}",
                                    style: "--relay-index: {index}; --relay-count: {agent_count};",
                                    onkeydown: move |event: KeyboardEvent| {
                                        match event.key() {
                                            Key::Escape => {
                                                event.prevent_default();
                                                open_card.set(None);
                                                focus_id(&back_for_keys);
                                            }
                                            Key::Tab => {
                                                if let Some(next) = tab_wrap(card_controls, Some(card_focus()), event.modifiers().shift()) {
                                                    event.prevent_default();
                                                    focus_id(&keys_ids[next]);
                                                }
                                            }
                                            _ => {}
                                        }
                                    },
                                    header { class: "kit-relay__card-head",
                                        h3 { id: "{card_name_id}", class: "kit-relay__card-name", "{name_for_head}" }
                                        if let Some(role_line) = role {
                                            p { class: "kit-relay__card-role", "{role_line}" }
                                        }
                                        if let Some(model_line) = model {
                                            span { class: "kit-relay__model", "{model_line}" }
                                        }
                                    }
                                    if steps.is_empty() {
                                        p { class: "kit-relay__card-empty", "No steps in this run." }
                                    }
                                    ol { class: "kit-relay__steps", "aria-label": "{steps_label}",
                                        for step in steps {
                                            {
                                                let StepRow { key, time, text, cost: step_cost } = step;
                                                rsx! {
                                                    li { key: "{key}", class: "kit-relay__step",
                                                        time { class: "kit-relay__time", "{time}" }
                                                        span { class: "kit-relay__step-text", "{text}" }
                                                        if let Some(cost_line) = step_cost {
                                                            span { class: "kit-relay__cost", "{cost_line}" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    p { class: "kit-relay__card-cost", "Cost in this run {cost}" }
                                    div { class: "kit-relay__card-foot",
                                        if let Some(at) = jump_at {
                                            button {
                                                id: "{jump_dom}",
                                                r#type: "button",
                                                class: "kit-relay__btn",
                                                onfocus: move |_| card_focus.set(0),
                                                onclick: move |_| {
                                                    clock.set(at);
                                                    playing.set(false);
                                                    open_card.set(None);
                                                    focus_after_frame(&back_for_jump);
                                                },
                                                "Jump to"
                                                span { class: "kit-relay__time", "{jump_time}" }
                                            }
                                        }
                                        button {
                                            id: "{close_dom}",
                                            r#type: "button",
                                            class: "kit-relay__btn",
                                            onfocus: move |_| card_focus.set(card_controls - 1),
                                            onclick: move |_| {
                                                open_card.set(None);
                                                focus_after_frame(&back_for_close);
                                            },
                                            "Close"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { id: "{log_id}", class: "kit-relay__log", tabindex: "0", role: "region", "aria-label": "Run log",
                ol { class: "kit-relay__lines",
                    for row in rows {
                        {
                            let LogRow { key, time, text, route, note, cost, outcome: row_outcome, logo, logo_fill, initial, shape, accent } = row;
                            let logo_missing = logo.is_none();
                            let fill = if logo_fill { "true" } else { "false" };
                            rsx! {
                                li { key: "{key}", class: "kit-relay__line",
                                    time { class: "kit-relay__time", "{time}" }
                                    span { class: "kit-relay__line-mark",
                                        if let Some(logo_node) = logo {
                                            span { class: "kit-relay__logo", "data-fill": fill, {logo_node} }
                                        }
                                        if logo_missing {
                                            span { class: "kit-relay__mark is-shape-{shape}", style: "--relay-accent: {accent};", "aria-hidden": "true", "{initial}" }
                                        }
                                    }
                                    span { class: "kit-relay__line-body",
                                        span { class: "kit-relay__text", "{text}" }
                                        if let Some(route_line) = route {
                                            span { class: "kit-relay__route", "{route_line}" }
                                        }
                                        if let Some(note_line) = note {
                                            span { class: "kit-relay__note", "{note_line}" }
                                        }
                                    }
                                    if let Some(cost_line) = cost {
                                        span { class: "kit-relay__cost", "{cost_line}" }
                                    }
                                    if let Some((kind, label)) = row_outcome {
                                        span { class: "kit-relay__outcome", "data-outcome": kind, "{label}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p { class: "kit-relay__foot",
                span { class: "kit-relay__foot-name", "{holder_name}" }
                span { class: "kit-relay__foot-sep", "aria-hidden": "true", "·" }
                span { class: "kit-relay__foot-doing", "{holder_doing}" }
                if let Some((kind, line)) = result {
                    span { class: "kit-relay__foot-result", "data-outcome": kind, "{line}" }
                }
            }
            if !host_driven {
                div { class: "kit-relay__controls",
                    button {
                        r#type: "button",
                        class: "kit-relay__btn",
                        onclick: move |_| {
                            playing.set(false);
                            clock.set(0.0);
                            finish_sent.set(false);
                            open_card.set(None);
                        },
                        "Restart"
                    }
                    if ended {
                        button {
                            r#type: "button",
                            class: "kit-relay__btn is-primary",
                            onclick: move |_| {
                                clock.set(0.0);
                                finish_sent.set(false);
                                open_card.set(None);
                                playing.set(true);
                            },
                            "Replay"
                        }
                    } else {
                        button {
                            r#type: "button",
                            class: "kit-relay__btn is-primary",
                            onclick: move |_| playing.set(!is_playing),
                            "{toggle}"
                        }
                    }
                }
            }
            div { class: "kit-relay__sr", role: "status", "aria-live": "polite", "{announce}" }
            div { class: "kit-relay__sr", role: "status", "aria-live": "polite", "{cost_announce}" }
        }
    }
}
