//! The automation canvas model: steps, links and the view transform, as pure functions the
//! component and the tests share.

use std::collections::BTreeMap;

use crate::components::automation_flow_editor::StepIcon;
use crate::internal::text::plural;

/// Pixels a nudge moves a step, and the larger step Alt+Shift uses.
pub const NUDGE: f64 = 8.0;
pub const NUDGE_FAR: f64 = 40.0;

/// Delay per step during a test run, in milliseconds.
pub const STEP_MS: u32 = 400;

/// Card width in board units. The stylesheet sizes the card to match.
pub const NODE_W: f64 = 170.0;
/// Card height in board units for an ordinary step; triggers and tools are taller, see `node_height`.
pub const NODE_H: f64 = 88.0;

/// Card height in board units for a kind. Triggers are the tallest card, tools a little taller than
/// the rest; the fit and the port positions both read it.
pub fn node_height(kind: NodeKind) -> f64 {
    match kind {
        NodeKind::Trigger => 110.0,
        NodeKind::Tool => 92.0,
        _ => NODE_H,
    }
}

pub const MIN_ZOOM: f64 = 0.5;
pub const MAX_ZOOM: f64 = 1.5;
pub(super) const ZOOM_FACTOR: f64 = 1.25;
/// A fitted flow spans this share of the board width and height, and its top edge sits this far down.
pub(super) const FIT_WIDTH: f64 = 0.77;
pub(super) const FIT_HEIGHT: f64 = 0.86;
pub(super) const FIT_TOP: f64 = 0.03;
pub(super) const PAN_STEP: f64 = 40.0;
pub(super) const DRAG_SLOP: f64 = 4.0;

pub const RUN_MIN: f64 = 120.0;
pub const RUN_MAX: f64 = 480.0;
pub(super) const RUN_DEFAULT: f64 = 120.0;
pub(super) const RUN_STEP: f64 = 20.0;

pub(super) const TABS: [(&str, &str); 5] = [
    ("payload", "Payload"),
    ("triggers", "Triggers"),
    ("errors", "Errors"),
    ("timeline", "Timeline"),
    ("runs", "Runs"),
];

/// Palette items in group order: group name, the kind the step takes, and the item's label.
pub(super) const PALETTE: [(&str, NodeKind, &str); 18] = [
    ("Triggers", NodeKind::Trigger, "Webhook"),
    ("Triggers", NodeKind::Trigger, "Schedule"),
    ("Triggers", NodeKind::Trigger, "Form submitted"),
    ("Triggers", NodeKind::Trigger, "Email received"),
    ("Tools", NodeKind::Tool, "HTTP request"),
    ("Tools", NodeKind::Tool, "Sheet row"),
    ("Tools", NodeKind::Tool, "Database query"),
    ("Tools", NodeKind::Tool, "Web search"),
    ("Tools", NodeKind::Agent, "Assistant step"),
    ("Logic", NodeKind::Logic, "Branch"),
    ("Logic", NodeKind::Logic, "Wait"),
    ("Logic", NodeKind::Logic, "Loop"),
    ("Logic", NodeKind::Logic, "Merge"),
    ("Actions", NodeKind::Action, "Send message"),
    ("Actions", NodeKind::Action, "Send email"),
    ("Actions", NodeKind::Action, "Create record"),
    ("Actions", NodeKind::Action, "Post to channel"),
    ("Actions", NodeKind::Action, "Update record"),
];

pub(super) const GROUP_NAMES: [&str; 4] = ["Triggers", "Tools", "Logic", "Actions"];

pub(super) const NAV: [&str; 9] = [
    "Workflows",
    "Runs",
    "Templates",
    "Integrations",
    "Variables",
    "Data tables",
    "Workspace",
    "Knowledge",
    "Settings",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Trigger,
    Tool,
    Agent,
    Logic,
    Action,
}

impl NodeKind {
    pub fn word(self) -> &'static str {
        match self {
            Self::Trigger => "Trigger",
            Self::Tool => "Tool",
            Self::Agent => "Agent",
            Self::Logic => "Logic",
            Self::Action => "Action",
        }
    }

    /// The icon glyph this kind's palette item shows, taken from the shared step icons.
    pub fn glyph(self) -> &'static str {
        match self {
            Self::Trigger => StepIcon::Webhook.glyph(),
            Self::Tool => StepIcon::Http.glyph(),
            Self::Agent => StepIcon::Message.glyph(),
            Self::Logic => StepIcon::Branch.glyph(),
            Self::Action => StepIcon::Task.glyph(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NodeStatus {
    #[default]
    Unset,
    Ready,
    Running,
    Done,
    Failed,
}

impl NodeStatus {
    pub fn word(self) -> &'static str {
        match self {
            Self::Unset => "Not configured",
            Self::Ready => "Ready",
            Self::Running => "Running",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Port {
    #[default]
    Out,
    Yes,
    No,
}

impl Port {
    pub fn word(self) -> &'static str {
        match self {
            Self::Out => "output",
            Self::Yes => "yes",
            Self::No => "no",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CanvasNode {
    pub id: String,
    pub node_type: NodeKind,
    pub node_title: String,
    pub subtitle: Option<String>,
    pub pos_x: f64,
    pub pos_y: f64,
    pub node_status: NodeStatus,
    /// The header chip of an agent, tool or logic card ("3 tools", "GET", "2 paths"). Triggers and
    /// actions show their status word there instead.
    pub chip: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CanvasEdge {
    pub id: String,
    pub source_node: String,
    pub source_port: Port,
    pub target_node: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CanvasComment {
    pub id: String,
    pub pos_x: f64,
    pub pos_y: f64,
    pub comment_text: String,
    pub author_name: Option<String>,
    pub resolved: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StepResult {
    pub duration: Option<f64>,
    pub credit_cost: Option<f64>,
    pub error_message: Option<&'static str>,
}

/// Pan offset in screen pixels and zoom factor of the board.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub pan_x: f64,
    pub pan_y: f64,
    pub zoom: f64,
}

impl Default for View {
    fn default() -> Self {
        Self {
            pan_x: 24.0,
            pan_y: 24.0,
            zoom: 1.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct RunStep {
    pub(super) status: NodeStatus,
    pub(super) secs: Option<f64>,
    pub(super) error: Option<String>,
}

/// Steps reachable from the trigger, in the order links lead to them, each once.
pub fn run_order(nodes: &[CanvasNode], edges: &[CanvasEdge]) -> Vec<String> {
    let Some(start) = nodes
        .iter()
        .find(|n| n.node_type == NodeKind::Trigger)
        .or_else(|| nodes.first())
    else {
        return Vec::new();
    };
    let mut order = vec![start.id.clone()];
    let mut cursor = 0;
    while cursor < order.len() {
        let current = order[cursor].clone();
        for edge in edges.iter().filter(|e| e.source_node == current) {
            if !order.contains(&edge.target_node) {
                order.push(edge.target_node.clone());
            }
        }
        cursor += 1;
    }
    order
}

/// The step a test run stops at: the first whose result carries an error message.
pub fn failing_step(order: &[String], results: &BTreeMap<String, StepResult>) -> Option<String> {
    order
        .iter()
        .find(|id| results.get(*id).is_some_and(|r| r.error_message.is_some()))
        .cloned()
}

/// Spoken duration: minutes and seconds, or seconds alone under a minute.
pub fn spoken_duration(seconds: f64) -> String {
    let total = seconds.max(0.0).round() as u64;
    let (m, s) = (total / 60, total % 60);
    let seconds = plural(s as usize, "second", "seconds");
    if m == 0 {
        seconds
    } else {
        format!("{} {seconds}", plural(m as usize, "minute", "minutes"))
    }
}

/// The node an arrow key reaches from `current`: Down follows the first outgoing link, Up the first incoming one,
/// Left and Right the nearest node in the same row. None when no step lies that way.
pub fn arrow_target(
    nodes: &[CanvasNode],
    edges: &[CanvasEdge],
    current: &str,
    key: &str,
) -> Option<String> {
    let here = nodes.iter().find(|n| n.id == current)?;
    match key {
        "down" => edges
            .iter()
            .find(|e| e.source_node == current)
            .map(|e| e.target_node.clone()),
        "up" => edges
            .iter()
            .find(|e| e.target_node == current)
            .map(|e| e.source_node.clone()),
        "left" | "right" => nodes
            .iter()
            .filter(|n| n.id != current && (n.pos_y - here.pos_y).abs() < 40.0)
            .filter(|n| {
                if key == "right" {
                    n.pos_x > here.pos_x
                } else {
                    n.pos_x < here.pos_x
                }
            })
            .min_by(|a, b| {
                (a.pos_x - here.pos_x)
                    .abs()
                    .total_cmp(&(b.pos_x - here.pos_x).abs())
            })
            .map(|n| n.id.clone()),
        _ => None,
    }
}

/// Reading order: by row, then by column, as the board reads.
pub fn reading_order(nodes: &[CanvasNode]) -> Vec<String> {
    let mut sorted: Vec<&CanvasNode> = nodes.iter().collect();
    sorted.sort_by(|a, b| {
        (a.pos_y as i64 / 40)
            .cmp(&(b.pos_y as i64 / 40))
            .then(a.pos_x.total_cmp(&b.pos_x))
    });
    sorted.into_iter().map(|n| n.id.clone()).collect()
}

/// The output ports a kind exposes: a branch has yes and no, every other kind one output.
pub fn ports_of(kind: NodeKind) -> &'static [Port] {
    match kind {
        NodeKind::Logic => &[Port::Yes, Port::No],
        _ => &[Port::Out],
    }
}

/// Label of the settings control that links a port.
pub fn port_caption(port: Port) -> &'static str {
    match port {
        Port::Out => "Connect to…",
        Port::Yes => "Connect yes to…",
        Port::No => "Connect no to…",
    }
}

/// Where a port sits in board units: outputs on the bottom edge; a branch's yes and no at 29% and 71% of the width.
pub fn port_point(node: &CanvasNode, port: Port) -> (f64, f64) {
    let y = node.pos_y + node_height(node.node_type);
    match port {
        Port::Out => (node.pos_x + NODE_W / 2.0, y),
        Port::Yes => (node.pos_x + NODE_W * 0.29, y),
        Port::No => (node.pos_x + NODE_W * 0.71, y),
    }
}

/// The input port of a card: the middle of its top edge.
pub fn input_point(node: &CanvasNode) -> (f64, f64) {
    (node.pos_x + NODE_W / 2.0, node.pos_y)
}

/// A straight line when the ends share a column, otherwise a vertical S-curve; the flow reads top to bottom.
pub fn edge_path(from: (f64, f64), to: (f64, f64)) -> String {
    let (x1, y1) = from;
    let (x2, y2) = to;
    if (x1 - x2).abs() < 0.5 {
        return format!("M {x1:.1} {y1:.1} L {x2:.1} {y2:.1}");
    }
    let reach = ((y2 - y1).abs() / 2.0).max(40.0);
    let c1 = y1 + reach;
    let c2 = y2 - reach;
    format!("M {x1:.1} {y1:.1} C {x1:.1} {c1:.1}, {x2:.1} {c2:.1}, {x2:.1} {y2:.1}")
}

/// The midpoint of a link's curve, where its add control sits. None when an end is missing.
pub fn link_midpoint(nodes: &[CanvasNode], edge: &CanvasEdge) -> Option<(f64, f64)> {
    let source = nodes.iter().find(|n| n.id == edge.source_node)?;
    let target = nodes.iter().find(|n| n.id == edge.target_node)?;
    let (x1, y1) = port_point(source, edge.source_port);
    let (x2, y2) = input_point(target);
    Some(((x1 + x2) / 2.0, (y1 + y2) / 2.0))
}

/// The flow with `step` placed on the link `edge_id`: the link is replaced by source to step and step to target.
/// None when the link does not exist.
pub fn insert_between(
    nodes: &[CanvasNode],
    edges: &[CanvasEdge],
    edge_id: &str,
    step: CanvasNode,
) -> Option<(Vec<CanvasNode>, Vec<CanvasEdge>)> {
    let link = edges.iter().find(|e| e.id == edge_id)?.clone();
    let id = step.id.clone();
    let mut next_nodes = nodes.to_vec();
    next_nodes.push(step);
    let kept: Vec<CanvasEdge> = edges.iter().filter(|e| e.id != edge_id).cloned().collect();
    let into = connect(&kept, &link.source_node, link.source_port, &id)?;
    let next_edges = connect(&into, &id, Port::Out, &link.target_node)?;
    Some((next_nodes, next_edges))
}

/// The first output of a node with no outgoing link, or the first output when every one is linked.
pub fn first_free_port(node: &CanvasNode, edges: &[CanvasEdge]) -> Port {
    let ports = ports_of(node.node_type);
    ports
        .iter()
        .copied()
        .find(|p| {
            !edges
                .iter()
                .any(|e| e.source_node == node.id && e.source_port == *p)
        })
        .unwrap_or(ports[0])
}

/// An id no node uses yet.
pub fn next_step_id(nodes: &[CanvasNode]) -> String {
    (nodes.len() + 1..)
        .map(|n| format!("step-{n}"))
        .find(|id| nodes.iter().all(|node| node.id != *id))
        .unwrap_or_default()
}

/// Why `connect` refused a link from `source` to `target`.
pub fn link_refusal(source: &str, target: &str) -> &'static str {
    if source == target {
        "A step cannot link to itself"
    } else {
        "Those steps are already linked"
    }
}

/// The edge list with a new link, or None when the link would loop onto its own step or already exists.
pub fn connect(
    edges: &[CanvasEdge],
    source: &str,
    port: Port,
    target: &str,
) -> Option<Vec<CanvasEdge>> {
    if source == target
        || edges
            .iter()
            .any(|e| e.source_node == source && e.source_port == port && e.target_node == target)
    {
        return None;
    }
    let base = format!("{source}-{}-{target}", port.word());
    let mut id = base.clone();
    let mut suffix = 2;
    while edges.iter().any(|e| e.id == id) {
        id = format!("{base}-{suffix}");
        suffix += 1;
    }
    let mut next = edges.to_vec();
    next.push(CanvasEdge {
        id,
        source_node: source.to_string(),
        source_port: port,
        target_node: target.to_string(),
    });
    Some(next)
}

/// A client point converted to board units, given the board's client origin and the current view.
pub fn board_point(client: (f64, f64), board_origin: (f64, f64), view: View) -> (f64, f64) {
    (
        (client.0 - board_origin.0 - view.pan_x) / view.zoom,
        (client.1 - board_origin.1 - view.pan_y) / view.zoom,
    )
}

/// The view after a two-pointer gesture moved from (`mid0`, `dist0`) to (`mid`, `dist`): the board point under the
/// starting midpoint stays under the current midpoint, and the zoom follows the change in spread.
pub fn pinch_view(
    origin: View,
    mid0: (f64, f64),
    dist0: f64,
    mid: (f64, f64),
    dist: f64,
    board_origin: (f64, f64),
) -> View {
    pinch_view_floored(origin, mid0, dist0, mid, dist, board_origin, MIN_ZOOM)
}

/// `pinch_view` with `floor` in place of `MIN_ZOOM`.
pub fn pinch_view_floored(
    origin: View,
    mid0: (f64, f64),
    dist0: f64,
    mid: (f64, f64),
    dist: f64,
    board_origin: (f64, f64),
    floor: f64,
) -> View {
    let zoom = (origin.zoom * dist / dist0.max(1.0)).clamp(zoom_floor(floor), MAX_ZOOM);
    let (bx, by) = board_point(mid0, board_origin, origin);
    View {
        pan_x: mid.0 - board_origin.0 - bx * zoom,
        pan_y: mid.1 - board_origin.1 - by * zoom,
        zoom,
    }
}

/// The view that shows every step in a board of `width` by `height` px: the flow spans `FIT_WIDTH` of the width
/// and `FIT_HEIGHT` of the height, centred across and set `FIT_TOP` down. Never enlarges past actual size, and
/// never zooms below the legibility floor.
pub fn fit_view(nodes: &[CanvasNode], width: f64, height: f64) -> View {
    fit_view_floored(nodes, width, height, MIN_ZOOM)
}

/// `fit_view` with `floor` in place of `MIN_ZOOM`. When the floor holds the zoom above what
/// the fit needs, the flow is wider or taller than the board can show, so the view starts at
/// the flow's top-left corner instead of its centre: the head of a wide flow is in view.
pub fn fit_view_floored(nodes: &[CanvasNode], width: f64, height: f64, floor: f64) -> View {
    if nodes.is_empty() || width <= 0.0 || height <= 0.0 {
        return View::default();
    }
    let Bounds {
        min_x,
        min_y,
        max_x,
        max_y,
    } = bounds(nodes);
    let span_x = (max_x - min_x).max(1.0);
    let span_y = (max_y - min_y).max(1.0);
    let wanted = (FIT_WIDTH * width / span_x)
        .min(FIT_HEIGHT * height / span_y)
        .min(1.0);
    let zoom = wanted.clamp(zoom_floor(floor), MAX_ZOOM);
    let pan_x = if wanted < zoom {
        (1.0 - FIT_WIDTH) / 2.0 * width - min_x * zoom
    } else {
        width / 2.0 - (min_x + max_x) / 2.0 * zoom
    };
    View {
        pan_x,
        pan_y: FIT_TOP * height - min_y * zoom,
        zoom,
    }
}

/// A host's zoom floor, kept inside `(0, MAX_ZOOM]`.
pub fn zoom_floor(floor: f64) -> f64 {
    if floor.is_finite() && floor > 0.0 {
        floor.min(MAX_ZOOM)
    } else {
        MIN_ZOOM
    }
}

/// `view` with its zoom held inside `[floor, MAX_ZOOM]`.
pub fn clamp_view(view: View, floor: f64) -> View {
    View {
        zoom: view.zoom.clamp(zoom_floor(floor), MAX_ZOOM),
        ..view
    }
}

/// The box around every step, in board units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

pub fn bounds(nodes: &[CanvasNode]) -> Bounds {
    Bounds {
        min_x: nodes.iter().map(|n| n.pos_x).fold(f64::INFINITY, f64::min),
        min_y: nodes.iter().map(|n| n.pos_y).fold(f64::INFINITY, f64::min),
        max_x: nodes
            .iter()
            .map(|n| n.pos_x + NODE_W)
            .fold(f64::NEG_INFINITY, f64::max),
        max_y: nodes
            .iter()
            .map(|n| n.pos_y + node_height(n.node_type))
            .fold(f64::NEG_INFINITY, f64::max),
    }
}

/// Minimap size in CSS pixels; the stylesheet sizes `.kit-ac__minimap` to match.
pub const MINIMAP_W: f64 = 168.0;
pub const MINIMAP_H: f64 = 112.0;

/// How the flow's bounds map into the minimap: board point `p` draws at
/// `(off_x + (p.x - min_x) * scale, off_y + (p.y - min_y) * scale)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MiniFrame {
    pub scale: f64,
    pub off_x: f64,
    pub off_y: f64,
    pub min_x: f64,
    pub min_y: f64,
}

impl MiniFrame {
    /// The frame that fits every step into the minimap, centred, or `None` for an empty flow.
    pub fn of(nodes: &[CanvasNode]) -> Option<Self> {
        if nodes.is_empty() {
            return None;
        }
        let b = bounds(nodes);
        let span_x = (b.max_x - b.min_x).max(1.0);
        let span_y = (b.max_y - b.min_y).max(1.0);
        let scale = (MINIMAP_W / span_x).min(MINIMAP_H / span_y);
        Some(Self {
            scale,
            off_x: (MINIMAP_W - span_x * scale) / 2.0,
            off_y: (MINIMAP_H - span_y * scale) / 2.0,
            min_x: b.min_x,
            min_y: b.min_y,
        })
    }

    pub fn to_mini(self, x: f64, y: f64) -> (f64, f64) {
        (
            self.off_x + (x - self.min_x) * self.scale,
            self.off_y + (y - self.min_y) * self.scale,
        )
    }

    pub fn to_board(self, x: f64, y: f64) -> (f64, f64) {
        (
            self.min_x + (x - self.off_x) / self.scale,
            self.min_y + (y - self.off_y) / self.scale,
        )
    }

    /// The view that centres the board point under minimap point (`x`, `y`) in a board of
    /// `width` by `height`, at `zoom`.
    pub fn centre_on(self, x: f64, y: f64, width: f64, height: f64, zoom: f64) -> View {
        let (bx, by) = self.to_board(x, y);
        View {
            pan_x: width / 2.0 - bx * zoom,
            pan_y: height / 2.0 - by * zoom,
            zoom,
        }
    }
}

/// The view after zooming to `zoom`, keeping the board point under (`cx`, `cy`) where it is.
pub fn zoom_about(view: View, zoom: f64, cx: f64, cy: f64) -> View {
    zoom_about_floored(view, zoom, cx, cy, MIN_ZOOM)
}

/// `zoom_about` with `floor` in place of `MIN_ZOOM`.
pub fn zoom_about_floored(view: View, zoom: f64, cx: f64, cy: f64, floor: f64) -> View {
    let z = zoom.clamp(zoom_floor(floor), MAX_ZOOM);
    let k = z / view.zoom;
    View {
        pan_x: cx - (cx - view.pan_x) * k,
        pan_y: cy - (cy - view.pan_y) * k,
        zoom: z,
    }
}

/// A status line for a card: the word, plus the elapsed time for a finished step.
pub fn status_line(status: NodeStatus, secs: Option<f64>) -> String {
    match (status, secs) {
        (NodeStatus::Done, Some(s)) => format!("Done · {s:.1} s"),
        _ => status.word().to_string(),
    }
}
