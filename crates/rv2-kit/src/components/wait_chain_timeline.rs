//! Wait-chain timeline: one agent run as bars on a shared timeline, one lane per
//! agent. The steps that set the run's end are drawn at full emphasis, so a
//! person sees what the run waited on. Any bar can be lengthened or shortened to
//! test a what-if; nothing outside the component changes until the host acts on
//! `on_change`.
//!
//! Design choice: starts come from one forward pass. A step starts at the latest
//! of its floor, the ends of its dependencies and the end of the step before it
//! in its lane. Slack is the matching backward pass from the run's end; a step
//! with zero slack is critical, so two equal routes light up together.
//! Design choice: a dependency that closes a cycle, or names an unknown id, is
//! dropped on its own and the run still renders without that connector.
//! Design choice: a step's floor is its supplied `start`, or the start it had
//! when moved to another lane, so a move keeps the start it had.
//! Design choice: edits snap to `step`; the shortest duration is
//! `MIN_DURATION_MS`, equal to the default step, so a bar never vanishes.
//! Design choice: lane accents and step tints are identity registers
//! (`IdentityTone`, step kind to `--kit-id-*`), and a mark is a short glyph
//! string, so `Lane` and `Span` stay plain `PartialEq` data.
//! Design choice: the step card opens under its lane, anchored to the bar's
//! leading side, or its trailing side when the bar sits in the right half. At
//! phone width it spans the lane.
//! Not implemented: a press outside the board does not close the card; that
//! needs a document listener. Presses on the head, the lanes and the labels do.
//! Not implemented: pointer capture. A drag that leaves the lanes ends there.
//! Not implemented: the drag label sits at the bar's trailing end, not under the pointer.
//! Not implemented: connectors and end lines follow the bars on the next paint,
//! not in a per-frame loop.
//! Browser checks: intro growth in start order; dependents sliding one after
//! another after an edit; drag lag along a chain; emphasis moving to a new chain
//! after a what-if; card side at the right edge; a tap against a handle drag on a
//! coarse pointer; reduced-motion jumps; phone width with no sideways scroll.

use std::collections::BTreeMap;

use dioxus::prelude::*;

use crate::internal::{
    KIT_CSS, class_list, focus_after_frame, focus_id, next_id, use_element_width,
};

const CSS: Asset = asset!("/assets/wait-chain-timeline.css");

/// Amount one keyboard nudge, and one snapped drag step, changes a duration by.
pub const DEFAULT_STEP_MS: u64 = 500;
/// Shortest duration a step can reach. Equal to the default step.
pub const MIN_DURATION_MS: u64 = 500;
/// Height of one lane row in CSS px; connector geometry depends on it.
const ROW_PX: f64 = 48.0;
/// A bar shows its name when it is at least this many px per character, plus padding.
const NAME_PX_PER_CHAR: f64 = 7.0;
const NAME_PX_PAD: f64 = 16.0;
/// A bar shows its logo when it is at least this wide.
const LOGO_PX: f64 = 20.0;
/// Pointer travel before a handle press counts as a drag, not a click.
const DRAG_THRESHOLD_PX: f64 = 3.0;
const DEFAULT_HINT: &str = "Drag a bar's trailing handle, or focus a step and press Shift with an arrow key, to test a what-if.";

/// Identity register a lane takes its accent from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IdentityTone {
    #[default]
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
}

impl IdentityTone {
    fn token(self) -> &'static str {
        match self {
            Self::One => "var(--kit-id-1)",
            Self::Two => "var(--kit-id-2)",
            Self::Three => "var(--kit-id-3)",
            Self::Four => "var(--kit-id-4)",
            Self::Five => "var(--kit-id-5)",
            Self::Six => "var(--kit-id-6)",
        }
    }

    fn for_index(index: usize) -> Self {
        match index % 6 {
            0 => Self::One,
            1 => Self::Two,
            2 => Self::Three,
            3 => Self::Four,
            4 => Self::Five,
            _ => Self::Six,
        }
    }
}

/// Whether a lane is an agent, a person, or a named person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum PersonTag {
    #[default]
    Agent,
    Person,
    Named(String),
}

/// One agent's row. Lanes are drawn top to bottom in the order given.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lane {
    pub id: String,
    pub name: String,
    pub model: Option<String>,
    /// Short glyph at the lane's trailing side.
    pub logo: Option<String>,
    pub color: Option<IdentityTone>,
    pub person: PersonTag,
}

/// Kind of step. Sets the bar's tint and the card's kind label.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpanKind {
    #[default]
    Llm,
    Tool,
    Agent,
}

impl SpanKind {
    fn key(self) -> &'static str {
        match self {
            Self::Llm => "llm",
            Self::Tool => "tool",
            Self::Agent => "agent",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Llm => "Model step",
            Self::Tool => "Tool step",
            Self::Agent => "Agent step",
        }
    }
}

/// One step of the run. Times are milliseconds from the start of the run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Span {
    pub id: String,
    pub name: String,
    pub lane: String,
    pub kind: SpanKind,
    pub duration: u64,
    /// The step really started here; a wait after this point is kept in every what-if.
    pub start: Option<u64>,
    /// Ids of the steps this one waits for.
    pub deps: Vec<String>,
    pub logo: Option<String>,
    /// Files, references or inputs the step touched.
    pub detail: Vec<String>,
    pub failed: bool,
}

/// The state a what-if reports. Passed to `on_change` after every edit and reset.
#[derive(Clone, Debug, PartialEq)]
pub struct WhatIf {
    pub durations: BTreeMap<String, u64>,
    /// Lane id to its span ids in order.
    pub lanes: BTreeMap<String, Vec<String>>,
    pub end: u64,
    pub base_end: u64,
    /// Ids of the spans on the critical path, earliest first.
    pub critical: Vec<String>,
}

mod logic;

pub use logic::*;

/// A bar drag in progress. The axis is frozen at the press, so the scale does not move under the pointer.
#[derive(Clone, Debug, PartialEq)]
struct Drag {
    span: String,
    start_x: f64,
    base_ms: u64,
    ms_per_px: f64,
    moved: bool,
}

/// Everything an event handler needs. Signals are `Copy`, so each handler takes a clone.
#[derive(Clone)]
struct Ctx {
    spans: Vec<Span>,
    lane_ids: Vec<String>,
    base_id: String,
    step: u64,
    base: RunState,
    base_end: u64,
    axis: f64,
    track_px: Option<f64>,
    format: fn(u64) -> String,
    on_change: Option<EventHandler<WhatIf>>,
    state: Signal<RunState>,
    toast: Signal<String>,
    last_edit: Signal<Option<String>>,
    focus: Signal<String>,
    open: Signal<Option<String>>,
    drag: Signal<Option<Drag>>,
    suppress: Signal<Option<String>>,
}

impl Ctx {
    fn dom(&self, id: &str) -> Option<String> {
        index_of(&self.spans, id).map(|i| dom_id(&self.base_id, i))
    }

    fn focus_on(&self, id: &str) {
        let mut focus = self.focus;
        focus.set(id.to_string());
    }

    fn commit(&self, next: RunState, change: Change) {
        let before = schedule(&self.spans, &(self.state)());
        let after = schedule(&self.spans, &next);
        let message = change_message(&self.spans, &before, &after, &change, self.format);
        let mut state = self.state;
        state.set(next.clone());
        let mut toast = self.toast;
        toast.set(message);
        let mut last_edit = self.last_edit;
        last_edit.set(match &change {
            Change::Edit(id) | Change::Move(id) => Some(id.clone()),
            Change::Reset => None,
        });
        if let Some(handler) = &self.on_change {
            handler.call(what_if(&self.spans, &next, &after, self.base_end));
        }
    }

    fn set_duration(&self, id: &str, ms: u64) -> bool {
        let ms = ms.max(MIN_DURATION_MS);
        let mut next = (self.state)();
        if next.durations.get(id) == Some(&ms) {
            return false;
        }
        next.durations.insert(id.to_string(), ms);
        self.commit(next, Change::Edit(id.to_string()));
        true
    }

    fn nudge(&self, id: &str, delta: i64) {
        let current = (self.state)()
            .durations
            .get(id)
            .copied()
            .unwrap_or(MIN_DURATION_MS);
        let target = (current as i64 + delta).max(MIN_DURATION_MS as i64) as u64;
        self.set_duration(id, target);
    }

    fn move_lane(&self, id: &str, down: bool) {
        let st = (self.state)();
        let sched = schedule(&self.spans, &st);
        if let Some(next) = move_to_lane(&self.spans, &st, &sched, &self.lane_ids, id, down) {
            self.commit(next, Change::Move(id.to_string()));
            if let Some(dom) = self.dom(id) {
                focus_after_frame(&dom);
            }
        }
    }

    fn reset(&self) {
        if (self.state)() != self.base {
            self.commit(self.base.clone(), Change::Reset);
        }
    }

    fn drag_begin(&self, id: &str, x: f64) {
        let Some(track) = self.track_px.filter(|px| *px > 0.0) else {
            return;
        };
        let base_ms = (self.state)()
            .durations
            .get(id)
            .copied()
            .unwrap_or(MIN_DURATION_MS);
        let mut drag = self.drag;
        drag.set(Some(Drag {
            span: id.to_string(),
            start_x: x,
            base_ms,
            ms_per_px: self.axis / track,
            moved: false,
        }));
    }

    fn drag_move(&self, x: f64) {
        let Some(drag) = (self.drag)() else {
            return;
        };
        let dx = x - drag.start_x;
        if !drag.moved {
            if dx.abs() < DRAG_THRESHOLD_PX {
                return;
            }
            let mut signal = self.drag;
            signal.set(Some(Drag {
                moved: true,
                ..drag.clone()
            }));
        }
        let steps = ((drag.base_ms as f64 + dx * drag.ms_per_px) / self.step as f64)
            .round()
            .max(0.0);
        self.set_duration(&drag.span, steps as u64 * self.step);
    }

    fn drag_end(&self) {
        let Some(drag) = (self.drag)() else {
            return;
        };
        let mut signal = self.drag;
        signal.set(None);
        if drag.moved {
            let mut suppress = self.suppress;
            suppress.set(Some(drag.span));
        }
    }

    fn bar_click(&self, id: &str) {
        let mut suppress = self.suppress;
        if (self.suppress)().as_deref() == Some(id) {
            suppress.set(None);
            return;
        }
        let next = if (self.open)().as_deref() == Some(id) {
            None
        } else {
            Some(id.to_string())
        };
        let mut open = self.open;
        open.set(next);
        self.focus_on(id);
    }

    fn focus_to(&self, event: &KeyboardEvent, next: Option<String>) {
        event.prevent_default();
        if let Some(id) = next {
            self.focus_on(&id);
            if let Some(dom) = self.dom(&id) {
                focus_id(&dom);
            }
        }
    }

    fn on_key(&self, event: KeyboardEvent) {
        let st = (self.state)();
        let focused = (self.focus)();
        let sched = schedule(&self.spans, &st);
        let shift = event.modifiers().shift();
        let alt = event.modifiers().alt();
        let step = self.step as i64;
        match event.key() {
            Key::Escape => {
                if (self.open)().is_some() {
                    event.prevent_default();
                    let mut open = self.open;
                    open.set(None);
                }
            }
            Key::ArrowLeft if shift => {
                event.prevent_default();
                self.nudge(&focused, -step);
            }
            Key::ArrowRight if shift => {
                event.prevent_default();
                self.nudge(&focused, step);
            }
            Key::ArrowUp if alt => {
                event.prevent_default();
                self.move_lane(&focused, false);
            }
            Key::ArrowDown if alt => {
                event.prevent_default();
                self.move_lane(&focused, true);
            }
            Key::ArrowLeft => {
                let next = lane_neighbour(&st, &self.lane_ids, &focused, false);
                self.focus_to(&event, next);
            }
            Key::ArrowRight => {
                let next = lane_neighbour(&st, &self.lane_ids, &focused, true);
                self.focus_to(&event, next);
            }
            Key::ArrowUp => {
                let next = lane_step(&self.spans, &st, &sched, &self.lane_ids, &focused, false);
                self.focus_to(&event, next);
            }
            Key::ArrowDown => {
                let next = lane_step(&self.spans, &st, &sched, &self.lane_ids, &focused, true);
                self.focus_to(&event, next);
            }
            Key::Home => {
                let next = lane_edge(&st, &self.lane_ids, &focused, false);
                self.focus_to(&event, next);
            }
            Key::End => {
                let next = lane_edge(&st, &self.lane_ids, &focused, true);
                self.focus_to(&event, next);
            }
            Key::Character(c) if c.eq_ignore_ascii_case("r") => {
                if st != self.base {
                    event.prevent_default();
                    self.reset();
                }
            }
            _ => {}
        }
        let mut suppress = self.suppress;
        suppress.set(None);
    }
}

/// Per-render geometry and text for one bar and its card.
#[derive(Clone, Debug, PartialEq)]
struct SpanView {
    dom: String,
    id: String,
    name: String,
    kind_key: &'static str,
    kind_label: &'static str,
    agent_text: String,
    logo: Option<String>,
    style: String,
    show_name: bool,
    critical: bool,
    failed: bool,
    tab: &'static str,
    open: bool,
    aria: String,
    detail: Vec<String>,
    duration_text: String,
    slack_text: String,
    after_text: String,
    unblocks_text: String,
    card_style: String,
    side: &'static str,
}

/// Shared inputs for building every `SpanView`.
struct Frame<'a> {
    spans: &'a [Span],
    lanes: &'a [Lane],
    state: &'a RunState,
    base: &'a RunState,
    sched: &'a Schedule,
    base_id: &'a str,
    focus: &'a str,
    open: Option<&'a str>,
    lag: &'a [u64],
    rank: &'a [usize],
    axis: f64,
    track_px: Option<f64>,
    format: fn(u64) -> String,
}

impl Frame<'_> {
    fn pct(&self, ms: u64) -> f64 {
        (ms as f64 / self.axis * 100.0).clamp(0.0, 100.0)
    }

    fn view(&self, i: usize) -> SpanView {
        let span = &self.spans[i];
        let lane = self.lanes.iter().find(|lane| lane.id == span.lane);
        let lane_name = lane.map(|lane| lane.name.clone()).unwrap_or_default();
        let agent_text = match lane.and_then(|lane| lane.model.as_deref()) {
            Some(model) => format!("{lane_name}, {model}"),
            None => lane_name.clone(),
        };
        let left = self.pct(self.sched.starts[i]);
        let width = (self.pct(self.sched.ends[i]) - left).max(0.0);
        let bar_px = self.track_px.map_or(f64::MAX, |px| px * width / 100.0);
        let critical = self.sched.is_critical(i);
        let slack = self.sched.slack[i];
        let duration = self
            .state
            .durations
            .get(&span.id)
            .copied()
            .unwrap_or(span.duration);
        let was = self
            .base
            .durations
            .get(&span.id)
            .copied()
            .unwrap_or(span.duration);
        let duration_text = (self.format)(duration);
        let was_text = (self.format)(was);
        let (slack_text, slack_aria) = if critical {
            ("None".to_string(), "on the critical path".to_string())
        } else {
            let text = format!("{} slack", (self.format)(slack));
            (text.clone(), text)
        };
        let right_side = left > 55.0;
        let card_style = if right_side {
            format!("right: {:.3}%", 100.0 - left - width)
        } else {
            format!("left: {left:.3}%")
        };
        let failed = if span.failed { ", failed" } else { "" };
        SpanView {
            dom: dom_id(self.base_id, i),
            id: span.id.clone(),
            name: span.name.clone(),
            kind_key: span.kind.key(),
            kind_label: span.kind.label(),
            agent_text,
            logo: span.logo.clone().filter(|_| bar_px >= LOGO_PX),
            style: format!(
                "left: {left:.3}%; width: {width:.3}%; --tl-lag: {}; --tl-rank: {}",
                self.lag[i], self.rank[i]
            ),
            show_name: bar_px >= span.name.chars().count() as f64 * NAME_PX_PER_CHAR + NAME_PX_PAD,
            critical,
            failed: span.failed,
            tab: if self.focus == span.id { "0" } else { "-1" },
            open: self.open == Some(span.id.as_str()),
            aria: format!(
                "{}, {lane_name}, {duration_text}, was {was_text}, {slack_aria}{failed}",
                span.name
            ),
            detail: span.detail.clone(),
            duration_text,
            slack_text,
            after_text: join_or_nothing(&relation_names(self.spans, self.sched, i, false)),
            unblocks_text: join_or_nothing(&relation_names(self.spans, self.sched, i, true)),
            card_style,
            side: if right_side { "end" } else { "start" },
        }
    }
}

fn lane_node(lane: &Lane, index: usize, bars: Vec<Element>) -> Element {
    let name = lane.name.clone();
    let id = lane.id.clone();
    let model = lane.model.clone();
    let logo = lane.logo.clone();
    let has_logo = logo.is_some();
    let person = match &lane.person {
        PersonTag::Agent => None,
        PersonTag::Person => Some("Person".to_string()),
        PersonTag::Named(named) => Some(named.clone()),
    };
    let initial = name
        .chars()
        .next()
        .map(|c| c.to_uppercase().collect::<String>())
        .unwrap_or_default();
    let tone = lane.color.unwrap_or_else(|| IdentityTone::for_index(index));
    let style = format!("--tl-lane: {}", tone.token());
    rsx! {
        div {
            class: "kit-wct__row",
            "data-lane": "{id}",
            role: "group",
            "aria-label": "{name}",
            style: "{style}",
            div { class: "kit-wct__label",
                span { class: "kit-wct__name", "{name}" }
                if let Some(model) = model {
                    span { class: "kit-wct__model", "{model}" }
                }
                if let Some(person) = person {
                    span { class: "kit-wct__person", "{person}" }
                }
                if let Some(logo) = logo {
                    span { class: "kit-wct__logo", "aria-hidden": "true", "{logo}" }
                }
                if !has_logo {
                    span { class: "kit-wct__initial", "aria-hidden": "true", "{initial}" }
                }
            }
            div { class: "kit-wct__track", {bars.into_iter()} }
        }
    }
}

fn span_nodes(ctx: &Ctx, v: SpanView) -> Vec<Element> {
    let card = v.open.then(|| card_node(&v));
    let dragging = (ctx.drag)().is_some_and(|d| d.moved && d.span == v.id);
    let drag_text = v.duration_text.clone();
    let SpanView {
        dom,
        id,
        name,
        kind_key,
        logo,
        style,
        show_name,
        critical,
        failed,
        tab,
        open,
        aria,
        ..
    } = v;
    let click = ctx.clone();
    let click_id = id.clone();
    let focus_ctx = ctx.clone();
    let focus_target = id.clone();
    let press = ctx.clone();
    let handle = ctx.clone();
    let handle_id = id.clone();
    let mut nodes = vec![rsx! {
        button {
            key: "{dom}",
            r#type: "button",
            id: "{dom}",
            class: "kit-wct__bar",
            "data-kind": kind_key,
            "data-critical": critical.then_some("true"),
            "data-failed": failed.then_some("true"),
            "data-selected": open.then_some("true"),
            style: "{style}",
            tabindex: tab,
            "aria-label": "{aria}",
            "aria-haspopup": "dialog",
            "aria-expanded": if open { "true" } else { "false" },
            onfocus: move |_| focus_ctx.focus_on(&focus_target),
            onpointerdown: move |e: PointerEvent| {
                e.stop_propagation();
                let mut suppress = press.suppress;
                suppress.set(None);
            },
            onclick: move |_| click.bar_click(&click_id),
            if let Some(mark) = logo {
                span { class: "kit-wct__bar-logo", "aria-hidden": "true", "{mark}" }
            }
            if show_name {
                span { class: "kit-wct__bar-name", "{name}" }
            }
            span {
                class: "kit-wct__handle",
                "aria-hidden": "true",
                onpointerdown: move |e: PointerEvent| {
                    e.stop_propagation();
                    e.prevent_default();
                    handle.drag_begin(&handle_id, e.client_coordinates().x);
                },
            }
            if dragging {
                span { class: "kit-wct__drag-label", "aria-hidden": "true", "{drag_text}" }
            }
        }
    }];
    if let Some(card) = card {
        nodes.push(card);
    }
    nodes
}

fn card_node(v: &SpanView) -> Element {
    let key = format!("{}-card", v.dom);
    let name = v.name.clone();
    let kind = v.kind_label;
    let agent = v.agent_text.clone();
    let detail = v.detail.clone();
    let duration = v.duration_text.clone();
    let slack = v.slack_text.clone();
    let after = v.after_text.clone();
    let unblocks = v.unblocks_text.clone();
    let style = v.card_style.clone();
    let side = v.side;
    let critical = v.critical;
    let failed = v.failed;
    rsx! {
        div {
            key: "{key}",
            class: "kit-wct__card",
            role: "dialog",
            "aria-label": "{name}",
            "data-side": side,
            style: "{style}",
            onpointerdown: move |e: PointerEvent| e.stop_propagation(),
            h3 { class: "kit-wct__card-title", "{name}" }
            p { class: "kit-wct__card-kind", "{kind}" }
            if failed {
                p { class: "kit-wct__card-failed", "This step failed." }
            }
            dl { class: "kit-wct__facts",
                div {
                    dt { "Agent" }
                    dd { "{agent}" }
                }
                if !detail.is_empty() {
                    div {
                        dt { "Touched" }
                        dd {
                            ul { class: "kit-wct__detail",
                                for item in detail {
                                    li { "{item}" }
                                }
                            }
                        }
                    }
                }
                div {
                    dt { "Duration" }
                    dd { "{duration}" }
                }
                div {
                    dt { "Slack" }
                    dd {
                        "{slack}"
                        if critical {
                            p { class: "kit-wct__card-note", "On the critical path: shortening this step shortens the run." }
                        }
                    }
                }
                div {
                    dt { "After" }
                    dd { "{after}" }
                }
                div {
                    dt { "Unblocks" }
                    dd { "{unblocks}" }
                }
            }
        }
    }
}

/// A timeline of one agent run with what-if edits to each step's duration.
#[component]
pub fn WaitChainTimeline(
    lanes: Vec<Lane>,
    spans: Vec<Span>,
    #[props(default = "Agent run".to_string(), into)] title: String,
    #[props(default = DEFAULT_STEP_MS)] step: u64,
    /// `None` hides the hint line.
    #[props(default = Some(DEFAULT_HINT.to_string()))]
    hint: Option<String>,
    #[props(default = format_default_duration as fn(u64) -> String)] format_duration: fn(
        u64,
    )
        -> String,
    #[props(default)] on_change: Option<EventHandler<WhatIf>>,
    #[props(default, into)] class_name: String,
) -> Element {
    let base_id = use_hook(|| format!("kit-wct-{}", next_id()));
    let spans = normalize(&spans, &lanes);
    let lane_ids: Vec<String> = lanes.iter().map(|lane| lane.id.clone()).collect();
    let base = RunState::supplied(&spans, &lanes);
    let base_end = schedule(&spans, &base).run_end;
    let first = first_span(&lane_ids, &base).unwrap_or_default();

    let mut state = use_signal(|| base.clone());
    // The host owns the run: new or changed spans replace the what-if edits made on the old one.
    let mut seen_base = use_signal(|| base.clone());
    if *seen_base.peek() != base {
        seen_base.set(base.clone());
        state.set(base.clone());
    }
    let toast = use_signal(String::new);
    let last_edit = use_signal(|| None::<String>);
    let focus = use_signal(|| first);
    let open = use_signal(|| None::<String>);
    let drag = use_signal(|| None::<Drag>);
    let suppress = use_signal(|| None::<String>);

    let st = state();
    let sched = schedule(&spans, &st);
    let edited = st != base;
    let axis = sched.run_end.max(base_end).max(1) as f64;
    let scale_id = format!("{base_id}-scale");
    let track_px = use_element_width(scale_id.clone());
    let focused = focus();
    let open_id = open();
    let mover = drag().map(|d| d.span).or_else(|| last_edit());

    let count = spans.len();
    let mut lag = vec![0u64; count];
    if let Some(i) = mover.as_deref().and_then(|id| index_of(&spans, id)) {
        for (hop, j) in follow_ups(&sched, i).into_iter().enumerate() {
            lag[j] = hop as u64;
        }
    }
    let mut by_start: Vec<usize> = (0..count).collect();
    by_start.sort_by_key(|&i| (sched.starts[i], i));
    let mut rank = vec![0usize; count];
    for (position, &i) in by_start.iter().enumerate() {
        rank[i] = position;
    }

    let ctx = Ctx {
        spans: spans.clone(),
        lane_ids: lane_ids.clone(),
        base_id: base_id.clone(),
        step: step.max(1),
        base: base.clone(),
        base_end,
        axis,
        track_px,
        format: format_duration,
        on_change,
        state,
        toast,
        last_edit,
        focus,
        open,
        drag,
        suppress,
    };

    let frame = Frame {
        spans: spans.as_slice(),
        lanes: lanes.as_slice(),
        state: &st,
        base: &base,
        sched: &sched,
        base_id: base_id.as_str(),
        focus: focused.as_str(),
        open: open_id.as_deref(),
        lag: lag.as_slice(),
        rank: rank.as_slice(),
        axis,
        track_px,
        format: format_duration,
    };

    let mut lane_nodes: Vec<Element> = Vec::new();
    for (li, lane) in lanes.iter().enumerate() {
        let order = st.lanes.get(&lane.id).cloned().unwrap_or_default();
        let mut bars: Vec<Element> = Vec::new();
        for id in &order {
            if let Some(i) = index_of(&spans, id) {
                bars.extend(span_nodes(&ctx, frame.view(i)));
            }
        }
        lane_nodes.push(lane_node(lane, li, bars));
    }

    let row_of: Vec<usize> = spans
        .iter()
        .map(|span| lane_ids.iter().position(|id| *id == span.lane).unwrap_or(0))
        .collect();
    let centre = |i: usize| row_of[i] as f64 * ROW_PX + ROW_PX / 2.0;
    let mut links: Vec<(String, bool)> = Vec::new();
    for &(from, to) in &sched.edges {
        let (x1, y1) = (frame.pct(sched.ends[from]), centre(from));
        let (x2, y2) = (frame.pct(sched.starts[to]), centre(to));
        let mid = (x1 + x2) / 2.0;
        let on_path = sched.is_critical(from)
            && sched.is_critical(to)
            && sched.ends[from] == sched.starts[to];
        let d = format!("M {x1:.3} {y1:.1} C {mid:.3} {y1:.1} {mid:.3} {y2:.1} {x2:.3} {y2:.1}");
        links.push((d, on_path));
    }
    let view_box = format!("0 0 100 {:.1}", lanes.len() as f64 * ROW_PX);

    let tick_step_ms = tick_step((axis as u64) / 5);
    let mut ticks: Vec<(String, String)> = Vec::new();
    if count > 0 {
        let mut at: u64 = 0;
        while (at as f64) <= axis {
            ticks.push((format!("left: {:.3}%", frame.pct(at)), tick_label(at)));
            at += tick_step_ms;
        }
    }

    let format = format_duration;
    let count_text = if count == 1 {
        "1 span".to_string()
    } else {
        format!("{count} spans")
    };
    let summary = if edited {
        format!(
            "{count_text} · run ends at {} · as supplied: {}",
            format(sched.run_end),
            format(base_end)
        )
    } else {
        format!("{count_text} · run ends at {}", format(sched.run_end))
    };
    let end_style = format!("left: {:.3}%", frame.pct(sched.run_end));
    let base_style = format!("left: {:.3}%", frame.pct(base_end));
    let show_hint = hint.is_some() && !edited && count > 0;
    let hint_text = hint.unwrap_or_default();
    let toast_text = toast();
    let class = class_list("kit-wct", &class_name);
    let scale_label = format!("{title} lanes");
    let focus_dom = dom_id(&base_id, index_of(&spans, &focused).unwrap_or(0));

    let key_ctx = ctx.clone();
    let move_ctx = ctx.clone();
    let up_ctx = ctx.clone();
    let leave_ctx = ctx.clone();
    let reset_ctx = ctx.clone();
    let dismiss = open;

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class: class,
            "aria-label": "{title}",
            "data-edited": edited.then_some("true"),
            onpointerdown: move |_| {
                let mut open = dismiss;
                open.set(None);
            },
            header { class: "kit-wct__head",
                div { class: "kit-wct__titles",
                    h2 { class: "kit-wct__title", "{title}" }
                    p { class: "kit-wct__summary", "{summary}" }
                }
                button {
                    r#type: "button",
                    class: "kit-wct__reset",
                    disabled: !edited,
                    onclick: move |_| {
                        reset_ctx.reset();
                        focus_after_frame(&focus_dom);
                    },
                    "Reset what-if"
                }
            }
            div { class: "kit-wct__plot",
                div { class: "kit-wct__scale",
                    span { class: "kit-wct__scale-label", "Agent" }
                    div {
                        id: "{scale_id}",
                        class: "kit-wct__scale-track",
                        "aria-hidden": "true",
                        for (n, (style, label)) in ticks.into_iter().enumerate() {
                            span { key: "{n}", class: "kit-wct__tick", style: style, "{label}" }
                        }
                    }
                }
                div {
                    class: "kit-wct__lanes",
                    role: "group",
                    "aria-label": "{scale_label}",
                    onkeydown: move |e: KeyboardEvent| key_ctx.on_key(e),
                    onpointermove: move |e: PointerEvent| move_ctx.drag_move(e.client_coordinates().x),
                    onpointerup: move |_| up_ctx.drag_end(),
                    onpointerleave: move |_| leave_ctx.drag_end(),
                    {lane_nodes.into_iter()}
                    div { class: "kit-wct__overlay", "aria-hidden": "true",
                        svg {
                            class: "kit-wct__links",
                            view_box: "{view_box}",
                            preserve_aspect_ratio: "none",
                            for (n, (d, on_path)) in links.into_iter().enumerate() {
                                path {
                                    key: "{n}",
                                    class: "kit-wct__link",
                                    d: "{d}",
                                    "data-critical": on_path.then_some("true"),
                                }
                            }
                        }
                        if count > 0 {
                            div { class: "kit-wct__end", style: "{end_style}" }
                        }
                        if edited {
                            div { class: "kit-wct__baseline", style: "{base_style}" }
                        }
                    }
                }
                if show_hint {
                    p { class: "kit-wct__hint", "{hint_text}" }
                }
            }
            p {
                class: "kit-wct__toast",
                role: "status",
                "aria-live": "polite",
                "data-shown": (!toast_text.is_empty()).then_some("true"),
                "{toast_text}"
            }
        }
    }
}
