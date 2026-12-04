//! Data flow risk map: one agent and every party and store it exchanges data with, each flow classed and marked, and
//! each risky flow explained in place with a fix and a way to record that the fix is done.
//!
//! Design choice: the map is laid out on a grid in natural px and scaled with a transform to the viewport width. Below
//! `MIN_SCALE` the viewport scrolls, and any scroll closes an open card so it never floats over the wrong node.
//! Design choice: tracing advances a tick once per `pace` ms and holds while a card is open. The tick picks the flow and
//! alternates each light's animation name, so every step restarts its run without remounting an element.
//! Design choice: the fixed set lives in the component, so a fixed risk recolours its square and recounts the footers at
//! once. The host still owns the change through `on_resolve`.
//! Design choice: flows between the same two nodes are offset into lanes, so each keeps its own connector and square.
//! A flow with a risk shows the warning mark even when it is also encrypted; its card states the encryption.
//! Design choice: `initial_flow` opens a flow card at mount, for SSR snapshots and deep links.
//! Not implemented: a flow whose sender and receiver are the same node is not drawn.
//! Not implemented: `pace` is read at mount; a later change to the prop does not reach the running timer.
//! Not implemented: the scroll edge fade is CSS background attachment, not a measured scroll state.
//! Browser checks: trace hand-off and hold while a card is open, light and fill direction for a sender right of its
//! receiver, the square tooltip, scale-to-fit and horizontal scroll at the minimum scale, focus on open and Esc return,
//! Mark fixed keeping focus, outside-pointer and scroll close, and the reduced-motion path.

use dioxus::prelude::*;

use crate::internal::*;

mod geometry;
mod rules;
#[cfg(target_arch = "wasm32")]
mod web;

pub use geometry::*;
pub use rules::*;

const CSS: Asset = asset!("/assets/data-flow-risk-map.css");

pub const CARD_W: f64 = 212.0;
pub const CARD_H: f64 = 112.0;
/// The smallest scale the map shrinks to before it scrolls inside its viewport.
pub const MIN_SCALE: f64 = 0.75;
pub const PACE_DEFAULT_MS: u32 = 1400;
pub const PACE_MIN_MS: u32 = 600;
pub const PACE_MAX_MS: u32 = 4000;

const CELL_X: f64 = 280.0;
const CELL_Y: f64 = 168.0;
const PAD: f64 = 24.0;
const LANE_GAP: f64 = 14.0;
const REGION_PAD: f64 = 16.0;
const CARD_TEXT_W: f64 = 300.0;
const CARD_ROOM: f64 = 240.0;
const ARROW_LEN: f64 = 9.0;
const ARROW_HALF: f64 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Person,
    Agent,
    Service,
    Store,
}

impl NodeKind {
    pub fn word(self) -> &'static str {
        match self {
            Self::Person => "Person",
            Self::Agent => "Agent",
            Self::Service => "Service",
            Self::Store => "Store",
        }
    }
}

/// A node's logo: an image address, or a short text mark.
#[derive(Clone, PartialEq, Debug)]
pub enum Logo {
    Url(String),
    Mark(String),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Node {
    pub id: String,
    pub name: String,
    pub detail: Option<String>,
    pub kind: NodeKind,
    pub col: f64,
    pub row: f64,
    pub photo: Option<String>,
    pub logo: Option<Logo>,
    /// Accent for the mark, as any CSS colour the host supplies.
    pub color: Option<String>,
    /// Up to three short facts; later entries are not drawn.
    pub tags: Vec<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Boundary {
    pub id: String,
    pub label: String,
    pub nodes: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DataClass {
    Pii,
    Secret,
    #[default]
    Internal,
    Public,
}

impl DataClass {
    pub fn word(self) -> &'static str {
        match self {
            Self::Pii => "Personal data",
            Self::Secret => "Secret",
            Self::Internal => "Internal",
            Self::Public => "Public",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Pii => "pii",
            Self::Secret => "secret",
            Self::Internal => "internal",
            Self::Public => "public",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiskLevel {
    High,
    Medium,
}

impl RiskLevel {
    pub fn word(self) -> &'static str {
        match self {
            Self::High => "High",
            Self::Medium => "Medium",
        }
    }

    /// The tone name the stylesheet keys on.
    pub fn tone(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Risk {
    pub level: RiskLevel,
    pub title: String,
    pub fix: Option<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Flow {
    pub id: String,
    pub from: String,
    pub to: String,
    pub label: String,
    pub data: DataClass,
    pub encrypted: bool,
    pub redacted: bool,
    pub risk: Option<Risk>,
}

#[derive(Clone, PartialEq, Debug)]
enum Card {
    Node(String),
    Flow(String),
}

/// The open card and the element focus returns to when it closes.
#[derive(Clone, PartialEq, Debug)]
struct OpenCard {
    card: Card,
    origin: String,
}

#[derive(Clone, PartialEq, Debug)]
struct RowView {
    flow_id: String,
    dir: String,
    label: String,
    tone: &'static str,
    risky: bool,
}

fn node_dom(base: &str, index: usize) -> String {
    format!("{base}-node-{index}")
}

fn square_dom(base: &str, index: usize) -> String {
    format!("{base}-flow-{index}")
}

fn initial_card(base: &str, flows: &[Flow], flow: Option<&str>) -> Option<OpenCard> {
    let id = flow?;
    let index = flows.iter().position(|f| f.id == id)?;
    Some(OpenCard {
        card: Card::Flow(id.to_string()),
        origin: square_dom(base, index),
    })
}

/// Opens `card`, or closes it when it is already open. Returns whether it is now open.
fn toggle(mut open: Signal<Option<OpenCard>>, card: Card, origin: String) -> bool {
    let closing = open.peek().as_ref().is_some_and(|o| o.card == card);
    if closing {
        open.set(None);
        false
    } else {
        open.set(Some(OpenCard { card, origin }));
        true
    }
}

/// Closes the open card and returns focus to the element that opened it.
fn close_and_focus(mut open: Signal<Option<OpenCard>>) {
    let current = open.peek().clone();
    if let Some(current) = current {
        open.set(None);
        focus_after_frame(&current.origin);
    }
}

fn kind_key(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Person => "person",
        NodeKind::Agent => "agent",
        NodeKind::Service => "service",
        NodeKind::Store => "store",
    }
}

fn kind_glyph(kind: NodeKind) -> Element {
    match kind {
        NodeKind::Person => rsx! {
            svg { class: "kit-dfrm__glyph", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", "aria-hidden": "true",
                path { d: "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8z" }
                path { d: "M4.5 20a7.5 7.5 0 0 1 15 0" }
            }
        },
        NodeKind::Agent => rsx! {
            svg { class: "kit-dfrm__glyph", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", "aria-hidden": "true",
                path { d: "M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z" }
            }
        },
        NodeKind::Service => rsx! {
            svg { class: "kit-dfrm__glyph", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", "aria-hidden": "true",
                path { d: "M7 18h10a4 4 0 0 0 0-8 6 6 0 0 0-11.6 1.6A3.4 3.4 0 0 0 7 18z" }
            }
        },
        NodeKind::Store => rsx! {
            svg { class: "kit-dfrm__glyph", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.8", "aria-hidden": "true",
                path { d: "M5 6c0-1.7 3.1-3 7-3s7 1.3 7 3-3.1 3-7 3-7-1.3-7-3z" }
                path { d: "M5 6v12c0 1.7 3.1 3 7 3s7-1.3 7-3V6" }
            }
        },
    }
}

/// The tile at a node's leading edge: its photo, its logo or mark, a person's initial, or the kind's glyph.
fn tile_face(node: &Node) -> Element {
    if let Some(photo) = node.photo.clone() {
        return rsx! { img { class: "kit-dfrm__photo", src: "{photo}", alt: "" } };
    }
    match (&node.logo, node.kind) {
        (Some(Logo::Url(src)), _) => {
            rsx! { img { class: "kit-dfrm__logo", src: "{src}", alt: "" } }
        }
        (Some(Logo::Mark(text)), _) => {
            rsx! { span { class: "kit-dfrm__mark", dir: "auto", "{text}" } }
        }
        (None, NodeKind::Person) => {
            let initial = node
                .name
                .chars()
                .next()
                .map(String::from)
                .unwrap_or_default();
            rsx! { span { class: "kit-dfrm__initial", dir: "auto", "{initial}" } }
        }
        (None, kind) => kind_glyph(kind),
    }
}

/// The mark on a flow's square: the warning mark for any risk, else a lock when encrypted, else a plain mark.
fn square_glyph(flow: &Flow) -> Element {
    if flow.risk.is_some() {
        rsx! {
            svg { class: "kit-dfrm__glyph", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", "aria-hidden": "true",
                path { d: "M12 4l9 16H3z" }
                path { d: "M12 10v4" }
                path { d: "M12 17v.5" }
            }
        }
    } else if flow.encrypted {
        rsx! {
            svg { class: "kit-dfrm__glyph", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", "aria-hidden": "true",
                path { d: "M7 11V8a5 5 0 0 1 10 0v3" }
                path { d: "M6 11h12v9H6z" }
            }
        }
    } else {
        rsx! {
            svg { class: "kit-dfrm__glyph", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", "aria-hidden": "true",
                path { d: "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z" }
            }
        }
    }
}

/// Advances the trace one flow per `pace` ms, in the browser only, and only when the viewer has not asked for reduced
/// motion. The tick does not advance while a card is open.
fn use_tracer(
    pace_ms: u32,
    open: Signal<Option<OpenCard>>,
    mut tick: Signal<u64>,
    mut motion: Signal<bool>,
) {
    use_hook(move || {
        if !cfg!(target_arch = "wasm32") {
            return;
        }
        spawn(async move {
            if !motion_allowed() {
                return;
            }
            motion.set(true);
            loop {
                sleep(pace_ms).await;
                if open.peek().is_none() {
                    let next = tick.peek().wrapping_add(1);
                    tick.set(next);
                }
            }
        });
    });
}

#[cfg(target_arch = "wasm32")]
fn motion_allowed() -> bool {
    web::motion_allowed()
}

#[cfg(not(target_arch = "wasm32"))]
fn motion_allowed() -> bool {
    false
}

/// Calls `on_close` when the pointer goes down outside the component or the page scrolls.
#[cfg(target_arch = "wasm32")]
fn use_close_outside(root: String, on_close: impl FnMut() + 'static) {
    web::use_close_outside(root, on_close);
}

#[cfg(not(target_arch = "wasm32"))]
fn use_close_outside(root: String, mut on_close: impl FnMut() + 'static) {
    let _ = (root, &mut on_close);
}

/// A data flow map of one agent: parties and stores on a grid, trust boundaries behind them, and classed flows between
/// them, traced in order and explained in place when risky.
#[component]
pub fn DataFlowRiskMap(
    #[props(into)] name: String,
    nodes: Vec<Node>,
    #[props(default)] boundaries: Vec<Boundary>,
    flows: Vec<Flow>,
    #[props(default)] trace: Vec<String>,
    #[props(default = PACE_DEFAULT_MS)] pace: u32,
    #[props(default)] on_resolve: Option<Callback<String>>,
    #[props(default)] initial_flow: Option<String>,
    #[props(default)] class_name: String,
) -> Element {
    let base = use_hook(|| format!("kit-dfrm-{}", next_id()));
    let mut open = use_signal(|| initial_card(&base, &flows, initial_flow.as_deref()));
    let mut resolved = use_signal(Vec::<String>::new);
    let tick = use_signal(|| 0u64);
    let motion = use_signal(|| false);
    let available = use_element_width(format!("{base}-view"));
    use_tracer(clamp_pace(pace), open, tick, motion);
    use_close_outside(format!("{base}-root"), move || {
        if open.peek().is_some() {
            open.set(None);
        }
    });

    let class = class_list("kit-dfrm", &class_name);
    let root_dom = format!("{base}-root");
    let view_dom = format!("{base}-view");
    let card_id = format!("{base}-card");
    let card_title = format!("{base}-card-title");
    let current = open();
    let held = current.is_some();
    let resolved_now = resolved();
    let order = trace_order(&flows, &trace);
    let traced = if motion() {
        trace_slot(tick(), order.len()).map(|slot| order[slot])
    } else {
        None
    };
    let run = if tick() % 2 == 0 { "a" } else { "b" };
    let paths = flow_paths(&nodes, &flows);
    let placed: Vec<(usize, FlowPath)> = paths
        .iter()
        .enumerate()
        .filter_map(|(j, path)| path.map(|p| (j, p)))
        .collect();
    let (natural_w, natural_h) = canvas_size(&nodes);
    let scale = fit_scale(available, natural_w);
    let traced_tone = traced.map_or("neutral", |j| flow_tone(&flows[j], &resolved_now));
    let traced_light = traced.and_then(|j| paths[j]);
    let arrival_id = traced.map(|j| flows[j].to.clone());
    let pulse_id = traced
        .filter(|&j| open_risk(&flows[j], &resolved_now).is_some())
        .map(|j| flows[j].from.clone());
    let fill = traced.and_then(|j| {
        let flow = &flows[j];
        let from = nodes.iter().find(|n| n.id == flow.from)?;
        let to = nodes.iter().find(|n| n.id == flow.to)?;
        Some(approach(node_rect(from), node_rect(to)))
    });
    let live = traced.map_or(String::new(), |j| {
        let flow = &flows[j];
        trace_announcement(
            flow,
            name_of(&nodes, &flow.from),
            name_of(&nodes, &flow.to),
            &resolved_now,
            held,
        )
    });
    let regions: Vec<(String, Rect)> = boundaries
        .iter()
        .filter_map(|b| region_rect(b, &nodes).map(|r| (b.label.clone(), r)))
        .collect();
    let light_style = traced_light.map(|path| {
        format!(
            "--kit-dfrm-x0: {:.1}px; --kit-dfrm-y0: {:.1}px; --kit-dfrm-x1: {:.1}px; --kit-dfrm-y1: {:.1}px; --kit-dfrm-angle: {:.2}deg;",
            path.p1.x, path.p1.y, path.p2.x, path.p2.y, path.angle
        )
    });
    let canvas_style = format!(
        "width: {natural_w:.1}px; height: {natural_h:.1}px; transform: scale({scale:.4}); --kit-dfrm-pace: {}ms;",
        clamp_pace(pace)
    );
    let scaler_style = format!(
        "width: {:.1}px; height: {:.1}px;",
        natural_w * scale,
        natural_h * scale
    );

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        figure {
            id: "{root_dom}", class: "{class}", "aria-label": "{name}", "data-held": held.then_some("true"),
            onkeydown: move |event| {
                if event.key() == Key::Escape {
                    close_and_focus(open);
                }
            },
            onclick: move |_| {
                if open.peek().is_some() {
                    open.set(None);
                }
            },
            div { id: "{view_dom}", class: "kit-dfrm__viewport",
                onscroll: move |_| {
                    if open.peek().is_some() {
                        open.set(None);
                    }
                },
                div { class: "kit-dfrm__scaler", style: "{scaler_style}",
                    div { class: "kit-dfrm__canvas", style: "{canvas_style}",
                        for (index, (label, rect)) in regions.iter().enumerate() {
                            {
                                let region_style = format!(
                                    "left: {:.1}px; top: {:.1}px; width: {:.1}px; height: {:.1}px;",
                                    rect.x, rect.y, rect.w, rect.h
                                );
                                rsx! {
                                    div { key: "{index}", class: "kit-dfrm__boundary", style: "{region_style}",
                                        span { class: "kit-dfrm__boundary-tag", dir: "auto", "{label}" }
                                    }
                                }
                            }
                        }
                        svg { class: "kit-dfrm__wires", width: "{natural_w:.1}", height: "{natural_h:.1}", "aria-hidden": "true",
                            for (j, path) in placed.iter().copied() {
                                {
                                    let tone = flow_tone(&flows[j], &resolved_now);
                                    let is_traced = traced == Some(j);
                                    rsx! {
                                        line { key: "{j}", class: "kit-dfrm__wire", "data-tone": "{tone}", "data-traced": is_traced.then_some("true"),
                                            x1: "{path.p1.x:.1}", y1: "{path.p1.y:.1}", x2: "{path.p2.x:.1}", y2: "{path.p2.y:.1}" }
                                        circle { class: "kit-dfrm__port", "data-tone": "{tone}", "data-traced": is_traced.then_some("true"),
                                            cx: "{path.p1.x:.1}", cy: "{path.p1.y:.1}", r: "4" }
                                        polygon { class: "kit-dfrm__arrow", "data-tone": "{tone}", "data-traced": is_traced.then_some("true"),
                                            points: "{arrow_points(path.p1, path.p2)}" }
                                    }
                                }
                            }
                        }
                        if let Some(style) = light_style {
                            span { class: "kit-dfrm__light", "data-tone": "{traced_tone}", "data-run": "{run}", "aria-hidden": "true", style: "{style}" }
                        }
                        for (index, node) in nodes.iter().enumerate() {
                            {
                                let rect = node_rect(node);
                                let stats = node_stats(&node.id, &flows, &resolved_now);
                                let dom = node_dom(&base, index);
                                let is_open = matches!(&current, Some(OpenCard { card: Card::Node(id), .. }) if *id == node.id);
                                let label = node_label(node, &stats);
                                let chip = risk_chip(&stats);
                                let chip_tone = stats.top_risk.map_or("neutral", RiskLevel::tone);
                                let count = count_text(stats.flows, "flow", "flows");
                                let node_style = format!("left: {:.1}px; top: {:.1}px;", rect.x, rect.y);
                                let tile_style = node.color.as_deref().map_or(String::new(), |c| format!("--kit-dfrm-mark: {c};"));
                                let pulses = pulse_id.as_deref() == Some(node.id.as_str());
                                let fill_here = if arrival_id.as_deref() == Some(node.id.as_str()) { fill } else { None };
                                let controls = is_open.then(|| card_id.clone());
                                let open_node = node.id.clone();
                                let node_origin = dom.clone();
                                let card_style = format!(
                                    "left: {:.1}px; top: {:.1}px;",
                                    card_left(rect.x, natural_w),
                                    rect.y + CARD_H + 10.0
                                );
                                let boundary_text = node_boundary_line(&node.id, &boundaries);
                                let kind_word = node.kind.word();
                                let rows: Vec<RowView> = if is_open {
                                    flows
                                        .iter()
                                        .filter(|f| touches(f, &node.id))
                                        .map(|f| {
                                            let incoming = f.to == node.id;
                                            let other = if incoming { &f.from } else { &f.to };
                                            RowView {
                                                flow_id: f.id.clone(),
                                                dir: format!(
                                                    "{} {}",
                                                    if incoming { "From" } else { "To" },
                                                    name_of(&nodes, other)
                                                ),
                                                label: f.label.clone(),
                                                tone: flow_tone(f, &resolved_now),
                                                risky: open_risk(f, &resolved_now).is_some(),
                                            }
                                        })
                                        .collect()
                                } else {
                                    Vec::new()
                                };
                                let rows_label = format!("Flows touching {}", node.name);
                                rsx! {
                                    button {
                                        key: "{index}", id: "{dom}", r#type: "button", class: "kit-dfrm__node",
                                        "data-kind": "{kind_key(node.kind)}", style: "{node_style}", "aria-label": "{label}",
                                        "aria-expanded": "{is_open}", "aria-controls": controls,
                                        onclick: move |event| {
                                            event.stop_propagation();
                                            toggle(open, Card::Node(open_node.clone()), node_origin.clone());
                                        },
                                        span { class: "kit-dfrm__tile", "aria-hidden": "true", style: "{tile_style}",
                                            {tile_face(node)}
                                            if pulses {
                                                span { class: "kit-dfrm__pulse", "data-run": "{run}", "data-tone": "{traced_tone}" }
                                            }
                                        }
                                        span { class: "kit-dfrm__text",
                                            span { class: "kit-dfrm__name", dir: "auto", "{node.name}" }
                                            if let Some(detail) = node.detail.clone() {
                                                span { class: "kit-dfrm__detail", dir: "auto", "{detail}" }
                                            }
                                        }
                                        span { class: "kit-dfrm__foot",
                                            if !node.tags.is_empty() {
                                                span { class: "kit-dfrm__tags",
                                                    for (t, tag) in node.tags.iter().take(3).enumerate() {
                                                        span { key: "{t}", class: "kit-dfrm__tag", dir: "auto", "{tag}" }
                                                    }
                                                }
                                            }
                                            if stats.personal_data {
                                                span { class: "kit-dfrm__pii", "Personal data" }
                                            }
                                            if let Some(chip) = chip {
                                                span { class: "kit-dfrm__risk-chip", "data-tone": "{chip_tone}", "{chip}" }
                                            } else {
                                                span { class: "kit-dfrm__count", "{count}" }
                                            }
                                        }
                                        if let Some((sx, sy)) = fill_here {
                                            span { class: "kit-dfrm__fill", "data-run": "{run}", "data-tone": "{traced_tone}",
                                                "data-axis": if sx != 0.0 { "x" } else { "y" },
                                                style: "--kit-dfrm-sx: {sx}; --kit-dfrm-sy: {sy};" }
                                        }
                                    }
                                    if is_open {
                                        section { id: "{card_id}", class: "kit-dfrm__card kit-dfrm__card--node", role: "dialog", tabindex: "-1",
                                            "aria-labelledby": "{card_title}", style: "{card_style}",
                                            onclick: move |event| event.stop_propagation(),
                                            header { class: "kit-dfrm__card-head",
                                                h3 { id: "{card_title}", class: "kit-dfrm__card-title", dir: "auto", "{node.name}" }
                                                span { class: "kit-dfrm__kind", "{kind_word}" }
                                            }
                                            p { class: "kit-dfrm__line", "{boundary_text}" }
                                            if stats.personal_data {
                                                p { class: "kit-dfrm__line kit-dfrm__line--pii", "Carries personal data" }
                                            }
                                            if !node.tags.is_empty() {
                                                ul { class: "kit-dfrm__facts", "aria-label": "Facts",
                                                    for (t, tag) in node.tags.iter().take(3).enumerate() {
                                                        li { key: "{t}", dir: "auto", "{tag}" }
                                                    }
                                                }
                                            }
                                            h4 { class: "kit-dfrm__label", "Flows" }
                                            if rows.is_empty() {
                                                p { class: "kit-dfrm__empty", "No flows touch this node." }
                                            } else {
                                                ul { class: "kit-dfrm__rows", "aria-label": "{rows_label}",
                                                    for (r, row) in rows.iter().enumerate() {
                                                        {
                                                            let fid = row.flow_id.clone();
                                                            let origin = dom.clone();
                                                            let target = card_id.clone();
                                                            rsx! {
                                                                li { key: "{r}",
                                                                    button { r#type: "button", class: "kit-dfrm__row", "data-tone": "{row.tone}",
                                                                        onclick: move |event| {
                                                                            event.stop_propagation();
                                                                            open.set(Some(OpenCard { card: Card::Flow(fid.clone()), origin: origin.clone() }));
                                                                            focus_after_frame(&target);
                                                                        },
                                                                        span { class: "kit-dfrm__row-dir", dir: "auto", "{row.dir}" }
                                                                        span { class: "kit-dfrm__row-label", dir: "auto", "{row.label}" }
                                                                        if row.risky {
                                                                            span { class: "kit-dfrm__row-risk", "Risk" }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        for (j, path) in placed.iter().copied() {
                            {
                                let flow = &flows[j];
                                let square = square_dom(&base, j);
                                let tip = format!("{base}-tip-{j}");
                                let tone = flow_tone(flow, &resolved_now);
                                let is_traced = traced == Some(j);
                                let is_open = matches!(&current, Some(OpenCard { card: Card::Flow(id), .. }) if *id == flow.id);
                                let from_name = name_of(&nodes, &flow.from).to_string();
                                let to_name = name_of(&nodes, &flow.to).to_string();
                                let label = square_label(flow, &from_name, &to_name, &resolved_now);
                                let at = format!("left: {:.1}px; top: {:.1}px;", path.mid.x, path.mid.y);
                                let route_card_style = format!(
                                    "left: {:.1}px; top: {:.1}px;",
                                    card_left(path.mid.x - CARD_TEXT_W / 2.0, natural_w),
                                    path.mid.y + 18.0
                                );
                                let controls = is_open.then(|| card_id.clone());
                                let open_flow = flow.id.clone();
                                let square_origin = square.clone();
                                let open_card = card_id.clone();
                                let risk = flow.risk.clone();
                                let fixed = risk.is_some() && open_risk(flow, &resolved_now).is_none();
                                let fix_text = if fixed { "Fixed" } else { "Mark fixed" };
                                let fix_aria = format!("Mark fixed: {}", risk.as_ref().map_or("", |r| r.title.as_str()));
                                let fix_line = risk.as_ref().and_then(|r| r.fix.clone()).map(|fix| format!("Fix: {fix}"));
                                let risk_tone = risk.as_ref().map_or("neutral", |r| r.level.tone());
                                let risk_level = risk.as_ref().map_or(String::new(), |r| format!("{} risk", r.level.word()));
                                let risk_title = risk.as_ref().map_or(String::new(), |r| r.title.clone());
                                let fix_id = flow.id.clone();
                                let boundary_text = flow_boundary_line(flow, &boundaries);
                                let transit_text = if flow.encrypted { "Encrypted in transit" } else { "Not encrypted in transit" };
                                let personal_text = personal_line(flow);
                                let data_key = flow.data.key();
                                let data_word = flow.data.word();
                                let show_badge = flow.data != DataClass::Internal;
                                rsx! {
                                    button {
                                        key: "{j}", id: "{square}", r#type: "button", class: "kit-dfrm__square", "data-tone": "{tone}",
                                        "data-traced": is_traced.then_some("true"), style: "{at}", "aria-label": "{label}",
                                        "aria-expanded": "{is_open}", "aria-describedby": "{tip}", "aria-controls": controls,
                                        onclick: move |event| {
                                            event.stop_propagation();
                                            if toggle(open, Card::Flow(open_flow.clone()), square_origin.clone()) {
                                                focus_after_frame(&open_card);
                                            }
                                        },
                                        {square_glyph(flow)}
                                    }
                                    span { id: "{tip}", class: "kit-dfrm__tip", role: "tooltip", style: "{at}", "{flow.label}" }
                                    if is_open {
                                        section { id: "{card_id}", class: "kit-dfrm__card kit-dfrm__card--flow", role: "dialog", tabindex: "-1",
                                            "aria-labelledby": "{card_title}", style: "{route_card_style}",
                                            onclick: move |event| event.stop_propagation(),
                                            header { class: "kit-dfrm__card-head",
                                                h3 { id: "{card_title}", class: "kit-dfrm__card-title", dir: "auto", "{flow.label}" }
                                                if show_badge {
                                                    span { class: "kit-dfrm__badge", "data-data": "{data_key}", "{data_word}" }
                                                }
                                            }
                                            p { class: "kit-dfrm__route", dir: "ltr",
                                                span { class: "kit-sr", "From " }
                                                span { class: "kit-dfrm__end", dir: "auto", "{from_name}" }
                                                span { class: "kit-dfrm__arrow-glyph", "aria-hidden": "true", "→" }
                                                span { class: "kit-sr", " to " }
                                                span { class: "kit-dfrm__end", dir: "auto", "{to_name}" }
                                            }
                                            p { class: "kit-dfrm__line", "{boundary_text}" }
                                            p { class: "kit-dfrm__line", "{transit_text}" }
                                            p { class: "kit-dfrm__line", "{personal_text}" }
                                            if risk.is_some() {
                                                section { class: "kit-dfrm__risk", "data-tone": "{risk_tone}", "data-fixed": fixed.then_some("true"), "aria-label": "Risk",
                                                    p { class: "kit-dfrm__risk-level", "{risk_level}" }
                                                    p { class: "kit-dfrm__risk-title", dir: "auto", "{risk_title}" }
                                                    if let Some(fix) = fix_line {
                                                        p { class: "kit-dfrm__fix-line", dir: "auto", "{fix}" }
                                                    }
                                                    button { r#type: "button", class: "kit-dfrm__fix", "aria-disabled": "{fixed}", "data-fixed": fixed.then_some("true"),
                                                        "aria-label": "{fix_aria}",
                                                        onclick: move |event| {
                                                            event.stop_propagation();
                                                            if resolved.peek().contains(&fix_id) {
                                                                return;
                                                            }
                                                            resolved.write().push(fix_id.clone());
                                                            if let Some(callback) = on_resolve {
                                                                callback.call(fix_id.clone());
                                                            }
                                                        },
                                                        "{fix_text}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "kit-sr", "aria-live": "polite", "{live}" }
        }
    }
}
