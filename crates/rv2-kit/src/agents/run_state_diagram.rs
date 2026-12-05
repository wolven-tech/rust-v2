//! Run state diagram: one agent's run as a state diagram. Each state is a card, each
//! allowed move is a line, and each line carries a count control with the number of
//! times the run took that move. A move back to an earlier state reads as a retry. The
//! state the agent is in is marked, and a waiting state's card holds approve and reject.
//!
//! Design choice: the component is controlled. It never advances `current` or the
//! counts. A change of `current` along a move plays one highlight and shows that move's
//! count one higher at once, unless the host raised the count in the same update.
//! Design choice: a state without `col` and `row` takes the column of its shortest path
//! from the first state, and the next free row in that column. Forward moves run left to
//! right. A move between two cards in one column curves down the gutter on its right. A
//! backward move runs over the top of the canvas when no card stands above either end,
//! otherwise under the bottom.
//! Design choice: the canvas is laid out in stage px and scaled as one unit with CSS
//! `zoom`, so it never scrolls sideways. Spare width widens the column gaps first.
//! Design choice: an expanded card opens below its control, or above it when the control
//! sits in the lower half of the stage. The stage, not the viewport, is the reference.
//! Browser checks: cards settle and lines draw on first view; a move runs one highlight
//! and a count bump; the current card and the agent mark pulse; a waiting card breathes;
//! hovering a state fades unrelated lines and cards; Tab visits cards, then counts, then
//! the open card; Esc closes a card and returns focus; reduced motion stops all of it.
//! Not implemented: arrow-key movement between cards; closing on an outside click; the
//! expanded card does not check the viewport edge.

mod layout;
mod model;

use dioxus::prelude::*;
use rv2_affect::badge::group_thousands;

use crate::agents::single_run_status_card::initial_of;
use crate::internal::{KIT_CSS, class_list, focus_after_frame, next_id, use_element_width};

use self::layout::{
    CARD_H, CARD_ROOM, CARD_W, Open, POP_GAP, POP_W, UNMEASURED_W, anchor, lay_out,
};
pub use self::model::{
    Agent, Selection, State, StateKind, Tool, Transition, abbreviate, default_duration, grid_cells,
    move_name, state_name, usable,
};
use self::model::{
    adjacent, counts_of, edges_of, index_of, label_of, safe_colour, times, visits_text,
};

const CSS: Asset = asset!("/assets/run-state-diagram.css");
const TILE_LIMIT: usize = 3;
const TILES_SHOWN: usize = 2;

/// A move that ran on screen before the host's count caught up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bump {
    index: usize,
    base: u64,
    extra: u64,
    generation: u32,
}

/// Shared handles for the event handlers of one diagram.
#[derive(Clone)]
struct Ctl {
    root: String,
    open: Signal<Option<Open>>,
    opener: Signal<String>,
    keyboard: Signal<bool>,
    hover: Signal<Option<usize>>,
    states: Vec<State>,
    moves: Vec<Transition>,
    on_select: Option<EventHandler<Option<Selection>>>,
    on_approve: Option<EventHandler<State>>,
    on_reject: Option<EventHandler<State>>,
}

impl Ctl {
    fn card_id(&self) -> String {
        format!("{}-card", self.root)
    }

    fn approve_id(&self) -> String {
        format!("{}-approve", self.root)
    }

    fn selection(&self, open: Option<Open>) -> Option<Selection> {
        match open? {
            Open::State(i) => self.states.get(i).cloned().map(Selection::State),
            Open::Move(i) => self.moves.get(i).cloned().map(Selection::Transition),
        }
    }

    /// Opens `target`, or closes it when it is already open. A keyboard opening moves
    /// focus to `focus` once the card has rendered.
    fn toggle(&self, target: Open, opener: String, focus: String) {
        let mut open = self.open;
        let previous = *open.peek();
        let next = if previous == Some(target) {
            None
        } else {
            Some(target)
        };
        let mut keyboard = self.keyboard;
        let from_keys = *keyboard.peek();
        keyboard.set(false);
        let mut opener_signal = self.opener;
        opener_signal.set(opener);
        open.set(next);
        if previous != next {
            if let Some(h) = &self.on_select {
                h.call(self.selection(next));
            }
        }
        if from_keys && next.is_some() {
            focus_after_frame(&focus);
        }
    }

    /// Closes the open card, if any, and returns focus to the control that opened it.
    fn close(&self) {
        let mut open = self.open;
        if open.peek().is_none() {
            return;
        }
        open.set(None);
        if let Some(h) = &self.on_select {
            h.call(None);
        }
        let opener = self.opener.peek().clone();
        focus_after_frame(&opener);
    }

    fn decide(&self, state: State, approve: bool) {
        let handler = if approve {
            &self.on_approve
        } else {
            &self.on_reject
        };
        if let Some(h) = handler {
            h.call(state);
        }
        self.close();
    }

    fn hover_at(&self, index: Option<usize>) {
        let mut hover = self.hover;
        hover.set(index);
    }

    fn note_key(&self, event: &KeyboardEvent) {
        if event.key() == Key::Enter || event.key() == Key::Character(" ".to_string()) {
            let mut keyboard = self.keyboard;
            keyboard.set(true);
        }
    }
}

struct TileView {
    name: String,
    logo: Option<String>,
    initial: String,
}

struct NodeView {
    index: usize,
    key: String,
    dom_id: String,
    label: String,
    kind: StateKind,
    kind_word: &'static str,
    description: Option<String>,
    visits: String,
    time: Option<String>,
    tiles: Vec<TileView>,
    more: usize,
    aria: String,
    x: f64,
    y: f64,
    accent: String,
    current: bool,
    reached: bool,
    expanded: bool,
    related: bool,
    dim: bool,
    start: bool,
    focus: String,
}

struct EdgeView {
    index: usize,
    d: String,
    arrow: String,
    taken: bool,
    error: bool,
    related: bool,
    dim: bool,
    pulse: Option<u32>,
}

struct MoveView {
    index: usize,
    key: String,
    dom_id: String,
    label: String,
    name: String,
    text: String,
    x: f64,
    y: f64,
    taken: bool,
    expanded: bool,
    related: bool,
    dim: bool,
    generation: u32,
    bumped: bool,
}

fn state_pop(ctl: &Ctl, index: usize, current: bool) -> Element {
    let state = ctl.states[index].clone();
    let kicker = if state.kind == StateKind::Normal {
        "State"
    } else {
        state.kind.word()
    };
    let outgoing: Vec<String> = ctl
        .moves
        .iter()
        .filter(|t| t.from == state.id)
        .map(|t| {
            format!(
                "{} to {}, {}",
                t.label,
                label_of(&ctl.states, &t.to),
                times(t.count.unwrap_or(0))
            )
        })
        .collect();
    let tools: Vec<String> = state.tools.iter().map(|t| t.name.clone()).collect();
    let waiting = current && state.kind == StateKind::Waiting;
    let show_approve = waiting && ctl.on_approve.is_some();
    let show_reject = waiting && ctl.on_reject.is_some();
    let approve_state = state.clone();
    let reject_state = state.clone();
    let approve_ctl = ctl.clone();
    let reject_ctl = ctl.clone();
    let card_id = ctl.card_id();
    let approve_id = ctl.approve_id();
    let title = state.label.clone();
    rsx! {
        div {
            id: "{card_id}",
            class: "kit-rsd__pop",
            tabindex: "-1",
            role: "group",
            "aria-label": "{title}",
            p { class: "kit-rsd__pop-kicker", "{kicker}" }
            h4 { class: "kit-rsd__pop-title", dir: "auto", "{title}" }
            if let Some(text) = state.description.clone() {
                p { class: "kit-rsd__pop-text", dir: "auto", "{text}" }
            }
            if !tools.is_empty() {
                h5 { class: "kit-rsd__pop-h", "Tools" }
                ul { class: "kit-rsd__pop-list",
                    for name in tools {
                        li { "{name}" }
                    }
                }
            }
            h5 { class: "kit-rsd__pop-h", "Moves out" }
            if outgoing.is_empty() {
                p { class: "kit-rsd__pop-text", "Ends the run" }
            } else {
                ul { class: "kit-rsd__pop-list",
                    for line in outgoing {
                        li { "{line}" }
                    }
                }
            }
            if show_approve || show_reject {
                div { class: "kit-rsd__decide", role: "group", "aria-label": "Decision",
                    if show_approve {
                        button {
                            id: "{approve_id}",
                            r#type: "button",
                            class: "kit-rsd__approve",
                            onclick: move |_| approve_ctl.decide(approve_state.clone(), true),
                            "Approve"
                        }
                    }
                    if show_reject {
                        button {
                            r#type: "button",
                            class: "kit-rsd__reject",
                            onclick: move |_| reject_ctl.decide(reject_state.clone(), false),
                            "Reject"
                        }
                    }
                }
            }
        }
    }
}

fn move_pop(ctl: &Ctl, index: usize) -> Element {
    let t = ctl.moves[index].clone();
    let route = format!(
        "{} to {}",
        label_of(&ctl.states, &t.from),
        label_of(&ctl.states, &t.to)
    );
    let n = t.count.unwrap_or(0);
    let taken = if n == 0 {
        "Not taken yet".to_string()
    } else {
        format!("Taken {}", times(n))
    };
    let card_id = ctl.card_id();
    let title = t.label.clone();
    rsx! {
        div {
            id: "{card_id}",
            class: "kit-rsd__pop",
            tabindex: "-1",
            role: "group",
            "aria-label": "{title}",
            p { class: "kit-rsd__pop-kicker", "Move" }
            h4 { class: "kit-rsd__pop-title", dir: "auto", "{title}" }
            p { class: "kit-rsd__pop-text", dir: "auto", "{route}" }
            p { class: "kit-rsd__pop-text", "{taken}" }
            if let Some(detail) = t.detail.clone() {
                p { class: "kit-rsd__pop-text", dir: "auto", "{detail}" }
            }
        }
    }
}

fn is_valid(target: Open, states: usize, moves: usize) -> bool {
    match target {
        Open::State(i) => i < states,
        Open::Move(i) => i < moves,
    }
}

/// One agent's run as a left-to-right state diagram with back-loops. Each state is a
/// card and each move a line with its count; a waiting card offers approve and reject
/// while the agent is in it.
#[component]
pub fn RunStateDiagram(
    states: Vec<State>,
    transitions: Vec<Transition>,
    #[props(default)] current: Option<String>,
    agent: Agent,
    #[props(default, into)] title: Option<String>,
    #[props(default)] format_duration: Option<Callback<f64, String>>,
    #[props(default)] on_approve: Option<EventHandler<State>>,
    #[props(default)] on_reject: Option<EventHandler<State>>,
    #[props(default)] on_select: Option<EventHandler<Option<Selection>>>,
    #[props(default)] class_name: String,
) -> Element {
    let root = use_hook(|| format!("kit-rsd-{}", next_id()));
    let (states, moves) = usable(&states, &transitions);
    let edges = edges_of(&states, &moves);
    let grid = grid_cells(&states, &moves);
    let counts = counts_of(&moves);
    let current_index = current.as_deref().and_then(|id| index_of(&states, id));
    let width = use_element_width(format!("{root}-canvas")).unwrap_or(UNMEASURED_W);

    let open = use_signal(|| None::<Open>);
    let opener = use_signal(String::new);
    let keyboard = use_signal(|| false);
    let hover = use_signal(|| None::<usize>);
    let pulse = use_signal(|| None::<(usize, u32)>);
    let bump = use_signal(|| None::<Bump>);
    let announce = use_signal(String::new);
    let seen_current = use_signal(|| current.clone());
    let seen_counts = use_signal(|| counts.clone());
    let generation = use_signal(|| 0_u32);

    use_effect(use_reactive(
        (&current, &states, &moves),
        move |(now, states, moves): (Option<String>, Vec<State>, Vec<Transition>)| {
            let mut seen = seen_current;
            let mut seen_count = seen_counts;
            let mut gen_signal = generation;
            let mut pulse_signal = pulse;
            let mut bump_signal = bump;
            let mut announce_signal = announce;
            let counts_now = counts_of(&moves);
            let counts_before = seen_count.peek().clone();
            seen_count.set(counts_now.clone());
            let before = seen.peek().clone();
            if before == now {
                return;
            }
            seen.set(now.clone());
            let label = now
                .as_deref()
                .and_then(|id| states.iter().find(|s| s.id == id))
                .map(|s| s.label.clone())
                .unwrap_or_default();
            announce_signal.set(label);
            let (Some(from), Some(to)) = (before, now) else {
                return;
            };
            let Some(index) = moves.iter().position(|t| t.from == from && t.to == to) else {
                return;
            };
            let next_gen = *gen_signal.peek() + 1;
            gen_signal.set(next_gen);
            pulse_signal.set(Some((index, next_gen)));
            if counts_now[index] > counts_before.get(index).copied().unwrap_or(0) {
                return;
            }
            let base = counts_now[index];
            let extra = match *bump_signal.peek() {
                Some(b) if b.index == index && b.base == base => b.extra + 1,
                _ => 1,
            };
            bump_signal.set(Some(Bump {
                index,
                base,
                extra,
                generation: next_gen,
            }));
        },
    ));

    let ctl = Ctl {
        root: root.clone(),
        open,
        opener,
        keyboard,
        hover,
        states: states.clone(),
        moves: moves.clone(),
        on_select,
        on_approve,
        on_reject,
    };

    let base = lay_out(&edges, &grid, width, 0.0, 0.0);
    let open_now = open().filter(|o| is_valid(*o, states.len(), moves.len()));
    let above = open_now.is_some_and(|o| anchor(o, &base).1 > base.stage_h / 2.0);
    let (top_extra, bottom_extra) = match open_now {
        None => (0.0, 0.0),
        Some(_) if above => (CARD_ROOM, 0.0),
        Some(_) => (0.0, CARD_ROOM),
    };
    let lay = lay_out(&edges, &grid, width, top_extra, bottom_extra);

    let pop = open_now.map(|target| {
        let (x, y) = match target {
            Open::State(i) => {
                let (cx, cy) = lay.cells[i];
                (cx + CARD_W / 2.0, if above { cy } else { cy + CARD_H })
            }
            Open::Move(i) => lay.routes[i].mid,
        };
        let left = (x - POP_W / 2.0).min(lay.stage_w - POP_W).max(0.0);
        let place = if above {
            format!("bottom: {}px", lay.stage_h - y + POP_GAP)
        } else {
            format!("top: {}px", y + POP_GAP)
        };
        let style = format!("left: {left}px; width: {POP_W}px; {place}");
        let card = match target {
            Open::State(i) => state_pop(&ctl, i, current_index == Some(i)),
            Open::Move(i) => move_pop(&ctl, i),
        };
        (style, card)
    });

    let hovered = hover();
    let fmt_time = |ms: f64| {
        format_duration
            .as_ref()
            .map_or_else(|| default_duration(ms), |f| f.call(ms))
    };
    let card_id = ctl.card_id();

    let nodes: Vec<NodeView> = states
        .iter()
        .enumerate()
        .map(|(i, state)| {
            let is_current = current_index == Some(i);
            let visits = state.visits.unwrap_or(0);
            let reached = is_current || visits > 0;
            let time = state
                .time_ms
                .filter(|ms| reached && ms.is_finite() && *ms >= 0.0)
                .map(|ms| fmt_time(ms));
            let tools = state.tools.len();
            let (shown, more) = if tools > TILE_LIMIT {
                (TILES_SHOWN, tools - TILES_SHOWN)
            } else {
                (tools, 0)
            };
            let related = hovered.is_some_and(|h| h == i || adjacent(&edges, h, i));
            let focus =
                if is_current && state.kind == StateKind::Waiting && ctl.on_approve.is_some() {
                    ctl.approve_id()
                } else {
                    card_id.clone()
                };
            let (x, y) = lay.cells[i];
            NodeView {
                index: i,
                key: state.id.clone(),
                dom_id: format!("{root}-state-{i}"),
                label: state.label.clone(),
                kind: state.kind,
                kind_word: state.kind.word(),
                description: state.description.clone(),
                visits: visits_text(visits),
                time,
                tiles: state
                    .tools
                    .iter()
                    .take(shown)
                    .map(|t| TileView {
                        name: t.name.clone(),
                        logo: t.logo.clone(),
                        initial: initial_of(&t.name),
                    })
                    .collect(),
                more,
                aria: state_name(state, is_current),
                x,
                y,
                accent: state
                    .color
                    .as_deref()
                    .and_then(safe_colour)
                    .map(|c| format!(" --rsd-accent: {c};"))
                    .unwrap_or_default(),
                current: is_current,
                reached,
                expanded: open_now == Some(Open::State(i)),
                related,
                dim: hovered.is_some() && !related,
                start: i == 0,
                focus,
            }
        })
        .collect();

    let edge_views: Vec<EdgeView> = (0..moves.len())
        .map(|i| {
            let (a, b) = edges[i];
            let related = hovered.is_some_and(|h| h == a || h == b);
            EdgeView {
                index: i,
                d: lay.routes[i].d.clone(),
                arrow: lay.routes[i].arrow.clone(),
                taken: counts[i] > 0,
                error: states[b].kind == StateKind::Error,
                related,
                dim: hovered.is_some() && !related,
                pulse: pulse().filter(|(p, _)| *p == i).map(|(_, g)| g),
            }
        })
        .collect();

    let move_views: Vec<MoveView> = moves
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let (a, b) = edges[i];
            let base_count = counts[i];
            let (shown, gen_id) = match bump() {
                Some(bumped) if bumped.index == i && bumped.base == base_count => {
                    (base_count + bumped.extra, bumped.generation)
                }
                _ => (base_count, 0),
            };
            let related = hovered.is_some_and(|h| h == a || h == b);
            let (x, y) = lay.routes[i].mid;
            MoveView {
                index: i,
                key: format!("m{i}"),
                dom_id: format!("{root}-move-{i}"),
                label: t.label.clone(),
                name: move_name(t, &states[a].label, &states[b].label, shown),
                text: group_thousands(shown as i64),
                x,
                y,
                taken: shown > 0,
                expanded: open_now == Some(Open::Move(i)),
                related,
                dim: hovered.is_some() && !related,
                generation: gen_id,
                bumped: gen_id > 0,
            }
        })
        .collect();

    let total: u64 = counts.iter().sum();
    let moves_text = if total == 1 {
        "1 move taken".to_string()
    } else {
        format!("{} moves taken", group_thousands(total as i64))
    };
    let subline = match current_index {
        Some(i) => format!(
            "{moves_text}, {}, {}",
            states[i].label,
            states[i].kind.status()
        ),
        None => moves_text,
    };
    let heading = title.unwrap_or_else(|| agent.name.clone());
    let mark = agent
        .mark
        .clone()
        .unwrap_or_else(|| initial_of(&agent.name));
    let class = class_list("kit-rsd", &class_name);
    let stage_style = format!(
        "width: {}px; height: {}px; zoom: {};",
        lay.stage_w, lay.stage_h, lay.scale
    );
    let live_mark = current_index.is_some();
    let announced = announce();
    let hovering = hovered.is_some();

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            id: "{root}",
            class: "{class}",
            "aria-labelledby": "{root}-title",
            "data-hovering": hovering.then_some("true"),
            onkeydown: {
                let ctl = ctl.clone();
                move |event: KeyboardEvent| {
                    if event.key() == Key::Escape {
                        ctl.close();
                    }
                }
            },
            header { class: "kit-rsd__head",
                span {
                    class: "kit-rsd__mark",
                    "aria-hidden": "true",
                    "data-live": live_mark.then_some("true"),
                    "{mark}"
                }
                div { class: "kit-rsd__who",
                    h3 { id: "{root}-title", class: "kit-rsd__title", dir: "auto", "{heading}" }
                    if let Some(model) = agent.model.clone() {
                        p { class: "kit-rsd__model",
                            if let Some(logo) = agent.logo.clone() {
                                img { class: "kit-rsd__logo", src: "{logo}", alt: "" }
                            }
                            span { dir: "auto", "{model}" }
                        }
                    }
                }
                p { class: "kit-rsd__subline", "{subline}" }
            }
            if !states.is_empty() {
                div { id: "{root}-canvas", class: "kit-rsd__canvas",
                    div { class: "kit-rsd__stage", style: "{stage_style}",
                        svg {
                            class: "kit-rsd__lines",
                            "viewBox": "0 0 {lay.stage_w} {lay.stage_h}",
                            "aria-hidden": "true",
                            for edge in edge_views {
                                path {
                                    key: "e{edge.index}-line",
                                    class: "kit-rsd__edge",
                                    "pathLength": "1",
                                    d: "{edge.d}",
                                    style: "--rsd-i: {edge.index};",
                                    "data-taken": edge.taken.then_some("true"),
                                    "data-error": edge.error.then_some("true"),
                                    "data-related": edge.related.then_some("true"),
                                    "data-dim": edge.dim.then_some("true"),
                                }
                                path {
                                    class: "kit-rsd__arrow",
                                    d: "{edge.arrow}",
                                    style: "--rsd-i: {edge.index};",
                                    "data-taken": edge.taken.then_some("true"),
                                    "data-error": edge.error.then_some("true"),
                                    "data-dim": edge.dim.then_some("true"),
                                }
                                if let Some(pulse_gen) = edge.pulse {
                                    path {
                                        key: "e{edge.index}-pulse-{pulse_gen}",
                                        class: "kit-rsd__pulse",
                                        "pathLength": "1",
                                        d: "{edge.d}",
                                    }
                                }
                            }
                        }
                        ol {
                            class: "kit-rsd__states",
                            "aria-label": "States",
                            for node in nodes {
                                li {
                                    key: "{node.key}",
                                    class: "kit-rsd__node",
                                    style: "left: {node.x}px; top: {node.y}px; --rsd-i: {node.index};{node.accent}",
                                    "data-kind": node.kind.as_str(),
                                    "data-current": node.current.then_some("true"),
                                    "data-reached": node.reached.then_some("true"),
                                    "data-related": node.related.then_some("true"),
                                    "data-dim": node.dim.then_some("true"),
                                    if node.start {
                                        span { class: "kit-rsd__start", "aria-hidden": "true" }
                                    }
                                    button {
                                        id: "{node.dom_id}",
                                        class: "kit-rsd__card",
                                        r#type: "button",
                                        "aria-expanded": if node.expanded { "true" } else { "false" },
                                        "aria-controls": node.expanded.then_some(card_id.clone()),
                                        "aria-label": "{node.aria}",
                                        onmouseenter: {
                                            let ctl = ctl.clone();
                                            let index = node.index;
                                            move |_| ctl.hover_at(Some(index))
                                        },
                                        onmouseleave: {
                                            let ctl = ctl.clone();
                                            move |_| ctl.hover_at(None)
                                        },
                                        onkeydown: {
                                            let ctl = ctl.clone();
                                            move |event: KeyboardEvent| ctl.note_key(&event)
                                        },
                                        onclick: {
                                            let ctl = ctl.clone();
                                            let index = node.index;
                                            let opener_id = node.dom_id.clone();
                                            let focus = node.focus.clone();
                                            move |_| {
                                                ctl.toggle(
                                                    Open::State(index),
                                                    opener_id.clone(),
                                                    focus.clone(),
                                                )
                                            }
                                        },
                                        span { class: "kit-rsd__top",
                                            span { class: "kit-rsd__icon", "aria-hidden": "true" }
                                            span { class: "kit-rsd__label", dir: "auto", "{node.label}" }
                                        }
                                        if !node.kind_word.is_empty() {
                                            span { class: "kit-rsd__kind", "{node.kind_word}" }
                                        }
                                        span { class: "kit-rsd__stats",
                                            span { class: "kit-rsd__visits", "{node.visits}" }
                                            if let Some(time) = node.time.clone() {
                                                span { class: "kit-rsd__time", "{time}" }
                                            }
                                        }
                                        if let Some(text) = node.description.clone() {
                                            p { class: "kit-rsd__desc", dir: "auto", "{text}" }
                                        }
                                        if !node.tiles.is_empty() {
                                            span { class: "kit-rsd__tiles", "aria-hidden": "true",
                                                for tile in node.tiles {
                                                    span { class: "kit-rsd__tile", title: "{tile.name}",
                                                        if let Some(logo) = tile.logo {
                                                            img { src: "{logo}", alt: "" }
                                                        } else {
                                                            span { "{tile.initial}" }
                                                        }
                                                    }
                                                }
                                                if node.more > 0 {
                                                    span { class: "kit-rsd__tile is-more", "+{node.more}" }
                                                }
                                            }
                                        }
                                        if node.kind == StateKind::Final {
                                            span { class: "kit-rsd__end", "aria-hidden": "true" }
                                        }
                                    }
                                }
                            }
                        }
                        ul {
                            class: "kit-rsd__moves",
                            "aria-label": "Moves",
                            for m in move_views {
                                li {
                                    key: "{m.key}",
                                    class: "kit-rsd__move",
                                    style: "left: {m.x}px; top: {m.y}px;",
                                    "data-taken": m.taken.then_some("true"),
                                    "data-related": m.related.then_some("true"),
                                    "data-dim": m.dim.then_some("true"),
                                    button {
                                        id: "{m.dom_id}",
                                        class: "kit-rsd__count",
                                        r#type: "button",
                                        "aria-expanded": if m.expanded { "true" } else { "false" },
                                        "aria-controls": m.expanded.then_some(card_id.clone()),
                                        "aria-label": "{m.name}",
                                        onclick: {
                                            let ctl = ctl.clone();
                                            let index = m.index;
                                            let dom = m.dom_id.clone();
                                            let focus = card_id.clone();
                                            move |_| {
                                                ctl.toggle(Open::Move(index), dom.clone(), focus.clone())
                                            }
                                        },
                                        onkeydown: {
                                            let ctl = ctl.clone();
                                            move |event: KeyboardEvent| ctl.note_key(&event)
                                        },
                                        span {
                                            key: "{m.generation}",
                                            class: if m.bumped { "kit-rsd__num is-bumped" } else { "kit-rsd__num" },
                                            "{m.text}"
                                        }
                                    }
                                    span { class: "kit-rsd__trigger", "aria-hidden": "true", dir: "auto", "{m.label}" }
                                }
                            }
                        }
                        if let Some((style, card)) = pop {
                            div { class: "kit-rsd__pop-layer", style: "{style}", {card} }
                        }
                        span { class: "kit-rsd__live", role: "status", "aria-live": "polite", "{announced}" }
                    }
                }
            }
        }
    }
}
