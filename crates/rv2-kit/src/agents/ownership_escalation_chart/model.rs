//! Pure model for the ownership escalation chart: hierarchy, routing, counts,
//! labels and keyboard moves. No rendering happens here.

use std::collections::{HashMap, HashSet};

/// Width of one card in CSS px. The tree needs this much per leaf.
const CARD_WIDTH: f64 = 200.0;
/// Gap between sibling cards in CSS px. Must match the stylesheet.
const CARD_GAP: f64 = 16.0;
/// Canvas padding and border on both sides, in CSS px. Must match the stylesheet.
const CANVAS_CHROME: f64 = 34.0;
/// Tool marks shown before the rest collapse into `+N`.
const TOOL_TILE_LIMIT: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Person,
    Agent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentStatus {
    Working,
    Waiting,
    Idle,
}

impl AgentStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Working => "working",
            Self::Waiting => "waiting",
            Self::Idle => "idle",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Working => "Working",
            Self::Waiting => "Waiting",
            Self::Idle => "Idle",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelRef {
    pub name: String,
    pub maker_logo: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolRef {
    pub name: String,
    pub logo: Option<String>,
}

/// One card: a person or an agent. `id` is the stable identity that lines and
/// escalations refer to.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: String,
    pub kind: NodeKind,
    pub name: String,
    /// Whom this reports to: a manager, an owner, or the agent a sub-agent runs under.
    pub parent: Option<String>,
    /// Person only.
    pub role: Option<String>,
    /// Person only. Without it a generated pixel mark stands in.
    pub avatar: Option<String>,
    /// Agent only.
    pub model: Option<ModelRef>,
    /// Agent only.
    pub tools: Vec<ToolRef>,
    /// Agent only. Absent reads as idle.
    pub status: Option<AgentStatus>,
    /// Agent only.
    pub task: Option<String>,
    /// Optional accent. Applied only when it is a plain CSS colour value.
    pub color: Option<String>,
}

/// An open request raised by an agent. The host owns the set: removing an item
/// removes the request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Escalation {
    pub id: String,
    pub from: String,
    pub to: Option<String>,
    pub label: Option<String>,
}

/// The forest built from `nodes`, indexed by node position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hierarchy {
    /// Top-level nodes, in input order.
    pub roots: Vec<usize>,
    /// Effective parent after cycle breaking.
    pub parent: Vec<Option<usize>>,
    pub children: Vec<Vec<usize>>,
    pub depth: Vec<usize>,
    /// Index among siblings.
    pub position: Vec<usize>,
    /// Every placed node: parents before children, siblings in input order.
    pub order: Vec<usize>,
    /// Index of each node in `order`. Unplaced duplicates read as 0.
    pub rank: Vec<usize>,
    /// First node index per id.
    pub by_id: HashMap<String, usize>,
}

/// An escalation that is drawn: its node indices and the index of the source
/// escalation in the input list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route {
    pub escalation: usize,
    pub from: usize,
    pub to: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub people: usize,
    pub agents: usize,
    pub working: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavKey {
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
}

pub fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("{n} {one}")
    } else {
        format!("{n} {many}")
    }
}

pub fn hierarchy(nodes: &[Node]) -> Hierarchy {
    let n = nodes.len();
    let mut by_id = HashMap::with_capacity(n);
    for (i, node) in nodes.iter().enumerate() {
        by_id.entry(node.id.clone()).or_insert(i);
    }
    let active: Vec<bool> = nodes
        .iter()
        .enumerate()
        .map(|(i, node)| by_id.get(&node.id) == Some(&i))
        .collect();
    let mut parent: Vec<Option<usize>> = nodes
        .iter()
        .map(|node| node.parent.as_ref().and_then(|p| by_id.get(p).copied()))
        .collect();
    let mut children = vec![Vec::new(); n];
    for i in (0..n).filter(|&i| active[i]) {
        if let Some(p) = parent[i] {
            children[p].push(i);
        }
    }

    let mut reached = vec![false; n];
    for i in (0..n).filter(|&i| active[i] && parent[i].is_none()) {
        mark(i, &children, &mut reached);
    }
    for i in 0..n {
        if active[i] && !reached[i] {
            if let Some(p) = parent[i].take() {
                children[p].retain(|&c| c != i);
            }
            mark(i, &children, &mut reached);
        }
    }

    let roots: Vec<usize> = (0..n)
        .filter(|&i| active[i] && parent[i].is_none())
        .collect();
    let mut depth = vec![0; n];
    let mut position = vec![0; n];
    let mut order = Vec::with_capacity(n);
    for (pos, &root) in roots.iter().enumerate() {
        position[root] = pos;
        walk(root, 0, &children, &mut depth, &mut position, &mut order);
    }
    let mut rank = vec![0; n];
    for (k, &i) in order.iter().enumerate() {
        rank[i] = k;
    }
    Hierarchy {
        roots,
        parent,
        children,
        depth,
        position,
        order,
        rank,
        by_id,
    }
}

fn mark(i: usize, children: &[Vec<usize>], reached: &mut [bool]) {
    if std::mem::replace(&mut reached[i], true) {
        return;
    }
    for &c in &children[i] {
        mark(c, children, reached);
    }
}

fn walk(
    i: usize,
    level: usize,
    children: &[Vec<usize>],
    depth: &mut [usize],
    position: &mut [usize],
    order: &mut Vec<usize>,
) {
    depth[i] = level;
    order.push(i);
    for (pos, &c) in children[i].iter().enumerate() {
        position[c] = pos;
        walk(c, level + 1, children, depth, position, order);
    }
}

fn row_width(items: &[usize], h: &Hierarchy) -> f64 {
    if items.is_empty() {
        return 0.0;
    }
    let total: f64 = items.iter().map(|&i| branch_width(i, h)).sum();
    total + CARD_GAP * (items.len() - 1) as f64
}

fn branch_width(i: usize, h: &Hierarchy) -> f64 {
    if h.children[i].is_empty() {
        CARD_WIDTH
    } else {
        row_width(&h.children[i], h).max(CARD_WIDTH)
    }
}

/// The width the tree view needs for every top-level row, in CSS px.
pub fn tree_min_width(h: &Hierarchy) -> f64 {
    row_width(&h.roots, h)
}

/// Whether the tree view fits a canvas of `canvas_width` CSS px.
pub fn tree_fits(h: &Hierarchy, canvas_width: f64) -> bool {
    canvas_width - CANVAS_CHROME >= tree_min_width(h)
}

fn is_above(h: &Hierarchy, from: usize, to: usize) -> bool {
    let mut at = h.parent[from];
    while let Some(p) = at {
        if p == to {
            return true;
        }
        at = h.parent[p];
    }
    false
}

fn nearest_person(nodes: &[Node], h: &Hierarchy, from: usize) -> Option<usize> {
    let mut at = h.parent[from];
    while let Some(p) = at {
        if nodes[p].kind == NodeKind::Person {
            return Some(p);
        }
        at = h.parent[p];
    }
    None
}

/// The escalations that have a visible line. An unknown `from` or `to` is
/// skipped without error. The first of two escalations sharing an id decides.
pub fn resolve_routes(nodes: &[Node], h: &Hierarchy, escalations: &[Escalation]) -> Vec<Route> {
    let mut seen = HashSet::new();
    let mut routes = Vec::new();
    for (index, escalation) in escalations.iter().enumerate() {
        if !seen.insert(escalation.id.as_str()) {
            continue;
        }
        let Some(&from) = h.by_id.get(&escalation.from) else {
            continue;
        };
        let to = match &escalation.to {
            Some(id) => h
                .by_id
                .get(id)
                .copied()
                .filter(|&t| nodes[t].kind == NodeKind::Person && is_above(h, from, t)),
            None => nearest_person(nodes, h, from),
        };
        if let Some(to) = to {
            routes.push(Route {
                escalation: index,
                from,
                to,
            });
        }
    }
    routes
}

/// Open requests raised by each node, and open requests addressed to each node.
pub fn request_counts(len: usize, routes: &[Route]) -> (Vec<usize>, Vec<usize>) {
    let mut raised = vec![0; len];
    let mut incoming = vec![0; len];
    for route in routes {
        raised[route.from] += 1;
        incoming[route.to] += 1;
    }
    (raised, incoming)
}

/// Per node: true when its stem to the parent carries a request. Every stem
/// between a requesting agent and its addressed person is marked.
pub fn carrying(h: &Hierarchy, routes: &[Route]) -> Vec<bool> {
    let mut lit = vec![false; h.parent.len()];
    for route in routes {
        let mut at = route.from;
        while at != route.to {
            lit[at] = true;
            match h.parent[at] {
                Some(p) => at = p,
                None => break,
            }
        }
    }
    lit
}

/// A node's status for display: a node with an open request reads as waiting.
pub fn effective_status(node: &Node, raised: usize) -> AgentStatus {
    if raised > 0 {
        AgentStatus::Waiting
    } else {
        node.status.unwrap_or(AgentStatus::Idle)
    }
}

pub fn tally(nodes: &[Node], h: &Hierarchy, raised: &[usize]) -> Summary {
    let mut out = Summary::default();
    for &i in &h.order {
        match nodes[i].kind {
            NodeKind::Person => out.people += 1,
            NodeKind::Agent => {
                out.agents += 1;
                if effective_status(&nodes[i], raised[i]) == AgentStatus::Working {
                    out.working += 1;
                }
            }
        }
    }
    out
}

/// The two summary-bar counts: people, then agents working out of all agents.
pub fn summary_parts(s: Summary) -> (String, String) {
    (
        plural(s.people, "person", "people"),
        format!(
            "{} of {} working",
            s.working,
            plural(s.agents, "agent", "agents")
        ),
    )
}

/// Child counts for a node: (people directly below, agents directly below).
pub fn child_counts(nodes: &[Node], h: &Hierarchy, i: usize) -> (usize, usize) {
    h.children[i]
        .iter()
        .fold((0, 0), |(led, owned), &c| match nodes[c].kind {
            NodeKind::Person => (led + 1, owned),
            NodeKind::Agent => (led, owned + 1),
        })
}

pub fn tool_names(tools: &[ToolRef]) -> String {
    tools
        .iter()
        .map(|t| t.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The card's single accessible label.
pub fn card_label(
    node: &Node,
    status: AgentStatus,
    owned: usize,
    led: usize,
    waiting: usize,
) -> String {
    let mut parts = vec![node.name.clone()];
    match node.kind {
        NodeKind::Person => {
            if let Some(role) = node.role.as_deref().filter(|r| !r.is_empty()) {
                parts.push(role.to_string());
            }
            if led > 0 {
                parts.push(format!("Leads {}", plural(led, "person", "people")));
            }
            if owned > 0 {
                parts.push(format!("Owns {}", plural(owned, "agent", "agents")));
            }
        }
        NodeKind::Agent => {
            if let Some(model) = &node.model {
                parts.push(model.name.clone());
            }
            parts.push(status.word().to_string());
            if !node.tools.is_empty() {
                parts.push(format!("tools: {}", tool_names(&node.tools)));
            }
        }
    }
    if waiting > 0 {
        parts.push(plural(waiting, "waiting request", "waiting requests"));
    }
    parts.join(", ")
}

/// The polite line for a new request, for example "Refund agent is waiting for Mara: approve refunds."
pub fn announcement(from: &str, to: &str, label: Option<&str>) -> String {
    match label.filter(|l| !l.is_empty()) {
        Some(label) => format!("{from} is waiting for {to}: {label}."),
        None => format!("{from} is waiting for {to}."),
    }
}

/// Tiles shown and the count collapsed into `+N`.
pub fn tool_tiles(count: usize) -> (usize, usize) {
    if count <= TOOL_TILE_LIMIT {
        (count, 0)
    } else {
        (TOOL_TILE_LIMIT - 1, count - (TOOL_TILE_LIMIT - 1))
    }
}

/// The card that `key` moves to from `at`. Tree view: Up to the parent, Down
/// to the first child, Left and Right to the sibling beside. List view: Up and
/// Down step through the flattened order, Left to the parent, Right to the
/// first child. Home and End go to the first and last card in both views.
pub fn next_card(h: &Hierarchy, at: usize, key: NavKey, tree: bool) -> Option<usize> {
    let siblings: &[usize] = match h.parent[at] {
        Some(p) => &h.children[p],
        None => &h.roots,
    };
    let pos = h.position[at];
    let parent = h.parent[at];
    let first_child = h.children[at].first().copied();
    match (key, tree) {
        (NavKey::Home, _) => h.order.first().copied(),
        (NavKey::End, _) => h.order.last().copied(),
        (NavKey::Up, true) | (NavKey::Left, false) => parent,
        (NavKey::Down, true) | (NavKey::Right, false) => first_child,
        (NavKey::Left, true) => pos.checked_sub(1).and_then(|p| siblings.get(p).copied()),
        (NavKey::Right, true) => siblings.get(pos + 1).copied(),
        (NavKey::Up, false) => step_order(h, at, -1),
        (NavKey::Down, false) => step_order(h, at, 1),
    }
}

fn step_order(h: &Hierarchy, at: usize, delta: isize) -> Option<usize> {
    let next = h.rank[at] as isize + delta;
    usize::try_from(next)
        .ok()
        .and_then(|k| h.order.get(k).copied())
}

/// The card and its ancestors, nearest first.
pub fn chain_to_top(h: &Hierarchy, at: usize) -> Vec<usize> {
    let mut out = vec![at];
    let mut cur = h.parent[at];
    while let Some(p) = cur {
        out.push(p);
        cur = h.parent[p];
    }
    out
}

fn fnv(text: &str) -> u32 {
    text.bytes().fold(2_166_136_261u32, |hash, b| {
        (hash ^ u32::from(b)).wrapping_mul(16_777_619)
    })
}

/// Identity slot 1 to 6, picked by id so a card keeps its colour across renders.
pub fn identity_slot(id: &str) -> u8 {
    (fnv(id) % 6 + 1) as u8
}

/// A 4 by 4 mark, mirrored left to right, from the id.
pub fn pixel_cells(id: &str) -> [bool; 16] {
    let hash = fnv(id);
    let mut cells = [false; 16];
    for row in 0..4 {
        for col in 0..2 {
            let on = (hash >> (row * 2 + col)) & 1 == 1;
            cells[row * 4 + col] = on;
            cells[row * 4 + 3 - col] = on;
        }
    }
    cells
}

/// The host's colour when it is a plain CSS colour value, else `None`.
pub fn safe_color(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let plain = !trimmed.is_empty()
        && trimmed.len() <= 64
        && trimmed.chars().all(|c| {
            c.is_ascii_alphanumeric() || matches!(c, '#' | '(' | ')' | ',' | '.' | '%' | ' ' | '-')
        });
    plain.then(|| trimmed.to_string())
}

pub fn accent_value(node: &Node) -> String {
    node.color
        .as_deref()
        .and_then(safe_color)
        .unwrap_or_else(|| format!("var(--kit-id-{})", identity_slot(&node.id)))
}

pub(crate) fn item_dom_id(uid: usize, id: &str) -> String {
    let hex: String = id.bytes().map(|b| format!("{b:02x}")).collect();
    format!("kit-osc-{uid}-{hex}")
}

pub(crate) fn siblings_len(h: &Hierarchy, i: usize) -> usize {
    match h.parent[i] {
        Some(p) => h.children[p].len(),
        None => h.roots.len(),
    }
}
