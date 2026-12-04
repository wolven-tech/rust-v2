//! Data and layout for a run call flame graph: the node tree with its times
//! resolved and totals summed, the blocks laid out for a zoom and metric, and the
//! search, focus and number rules. Pure, so each rule is testable without a renderer.

use dioxus::prelude::Element;

use crate::agents::single_run_status_card::format_mm_ss;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlameKind {
    Agent,
    Llm,
    Tool,
}

impl FlameKind {
    /// As a reader says it: "agent", "model call" or "tool call".
    pub fn word(self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::Llm => "model call",
            Self::Tool => "tool call",
        }
    }

    pub(super) fn attr(self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::Llm => "llm",
            Self::Tool => "tool",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FlameStatus {
    #[default]
    Ok,
    Running,
    Failed,
}

impl FlameStatus {
    pub fn word(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Running => "running",
            Self::Failed => "failed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Metric {
    #[default]
    Time,
    Tokens,
    Cost,
}

impl Metric {
    pub fn key(self) -> &'static str {
        match self {
            Self::Time => "time",
            Self::Tokens => "tokens",
            Self::Cost => "cost",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "time" => Some(Self::Time),
            "tokens" => Some(Self::Tokens),
            "cost" => Some(Self::Cost),
            _ => None,
        }
    }
}

/// One node of the run. Times are ms from the start of the run.
#[derive(Clone, PartialEq)]
pub struct FlameNode {
    pub id: String,
    pub name: String,
    pub kind: FlameKind,
    pub start: f64,
    /// Omit while the block is still running.
    pub end: Option<f64>,
    /// Defaults to `Ok`.
    pub status: Option<FlameStatus>,
    /// The block's own tokens.
    pub tokens: Option<f64>,
    /// The block's own cost.
    pub cost: Option<f64>,
    pub model: Option<String>,
    pub tool: Option<String>,
    pub detail: Option<String>,
    pub error: Option<String>,
    pub icon: Option<Element>,
    pub children: Vec<FlameNode>,
}

impl FlameNode {
    pub fn new(id: &str, name: &str, kind: FlameKind, start: f64) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
            start,
            end: None,
            status: None,
            tokens: None,
            cost: None,
            model: None,
            tool: None,
            detail: None,
            error: None,
            icon: None,
            children: Vec::new(),
        }
    }

    pub fn ends_at(mut self, end: f64) -> Self {
        self.end = Some(end);
        self
    }

    pub fn status(mut self, status: FlameStatus) -> Self {
        self.status = Some(status);
        self
    }

    pub fn spend(mut self, tokens: f64, cost: f64) -> Self {
        self.tokens = Some(tokens);
        self.cost = Some(cost);
        self
    }

    pub fn model(mut self, model: &str) -> Self {
        self.model = Some(model.into());
        self
    }

    pub fn tool(mut self, tool: &str) -> Self {
        self.tool = Some(tool.into());
        self
    }

    pub fn detail(mut self, text: &str) -> Self {
        self.detail = Some(text.into());
        self
    }

    pub fn error(mut self, text: &str) -> Self {
        self.error = Some(text.into());
        self
    }

    pub fn with_children(mut self, children: Vec<FlameNode>) -> Self {
        self.children = children;
        self
    }
}

/// Negative, NaN and infinite numbers count as zero.
pub fn sane(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

/// A node with its times resolved and its totals summed. Built by [`flatten`].
pub struct Flat<'a> {
    pub node: &'a FlameNode,
    pub parent: Option<usize>,
    /// Child indices, in start order.
    pub children: Vec<usize>,
    pub depth: usize,
    pub start: f64,
    pub end: f64,
    /// No `end` was given, so the block is drawn to the clock.
    pub open: bool,
    pub own_tokens: f64,
    pub own_cost: f64,
    pub total_tokens: f64,
    pub total_cost: f64,
}

impl Flat<'_> {
    /// No end, or status `running`.
    pub fn running(&self) -> bool {
        self.open || self.node.status == Some(FlameStatus::Running)
    }

    pub fn status(&self) -> FlameStatus {
        match self.node.status {
            Some(FlameStatus::Failed) => FlameStatus::Failed,
            _ if self.running() => FlameStatus::Running,
            _ => FlameStatus::Ok,
        }
    }

    pub fn value(&self, metric: Metric) -> f64 {
        match metric {
            Metric::Time => self.end - self.start,
            Metric::Tokens => self.total_tokens,
            Metric::Cost => self.total_cost,
        }
    }
}

fn collect<'a>(
    node: &'a FlameNode,
    parent: Option<usize>,
    depth: usize,
    out: &mut Vec<Flat<'a>>,
) -> usize {
    let index = out.len();
    let start = sane(node.start);
    out.push(Flat {
        node,
        parent,
        children: Vec::new(),
        depth,
        start,
        end: node.end.map_or(start, sane),
        open: node.end.is_none(),
        own_tokens: sane(node.tokens.unwrap_or(0.0)),
        own_cost: sane(node.cost.unwrap_or(0.0)),
        total_tokens: 0.0,
        total_cost: 0.0,
    });
    let mut children: Vec<usize> = node
        .children
        .iter()
        .map(|child| collect(child, Some(index), depth + 1, out))
        .collect();
    children.sort_by(|a, b| out[*a].start.total_cmp(&out[*b].start));
    out[index].children = children;
    index
}

/// Every node in pre-order, with open ends resolved to `clock` (or the latest time
/// the tree records) and totals summed from the leaves up.
pub fn flatten(root: &FlameNode, clock: Option<f64>) -> Vec<Flat<'_>> {
    let mut out = Vec::new();
    collect(root, None, 0, &mut out);
    let latest = out
        .iter()
        .map(|f| if f.open { f.start } else { f.start.max(f.end) })
        .fold(0.0, f64::max);
    // Children have larger indices than their parent, so the reverse walk sums them first.
    for index in (0..out.len()).rev() {
        let flat = &out[index];
        let mut tokens = flat.own_tokens;
        let mut cost = flat.own_cost;
        for &child in &flat.children {
            tokens += out[child].total_tokens;
            cost += out[child].total_cost;
        }
        let flat = &mut out[index];
        let resolved = if flat.open {
            clock.unwrap_or(latest)
        } else {
            flat.end
        };
        flat.end = resolved.max(flat.start);
        flat.total_tokens = tokens;
        flat.total_cost = cost;
    }
    out
}

/// One block as laid out: position in percent of the graph, lane within its row.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub id: String,
    pub name: String,
    pub kind: FlameKind,
    pub status: FlameStatus,
    pub start: f64,
    pub end: f64,
    pub own_tokens: f64,
    pub own_cost: f64,
    pub total_tokens: f64,
    pub total_cost: f64,
    /// Depth below the zoomed block; 0 is the top row.
    pub row: usize,
    pub left: f64,
    pub width: f64,
    pub lane: usize,
    pub lanes: usize,
    /// The block's value in the active metric.
    pub value: f64,
    pub matched: bool,
    pub parent_id: Option<String>,
    pub first_child_id: Option<String>,
}

fn path_to<'a>(node: &'a FlameNode, id: &str, path: &mut Vec<&'a FlameNode>) -> bool {
    path.push(node);
    if node.id == id {
        return true;
    }
    for child in &node.children {
        if path_to(child, id, path) {
            return true;
        }
    }
    path.pop();
    false
}

/// The nodes from the root down to the zoomed block. An absent or unknown `zoom`
/// is the whole run, which is the root alone.
pub fn zoom_chain<'a>(root: &'a FlameNode, zoom: Option<&str>) -> Vec<&'a FlameNode> {
    let mut path = Vec::new();
    if let Some(id) = zoom
        && path_to(root, id, &mut path)
    {
        return path;
    }
    vec![root]
}

/// The zoom a click on block `id` selects: `None` (the whole run) for the root.
pub fn zoom_into(root_id: &str, id: &str) -> Option<String> {
    (id != root_id).then(|| id.to_string())
}

/// The zoom one level out; `None` once the level above is the whole run.
pub fn zoom_out(root: &FlameNode, zoom: Option<&str>) -> Option<String> {
    let chain = zoom_chain(root, zoom);
    (chain.len() > 2).then(|| chain[chain.len() - 2].id.clone())
}

/// Lays out the subtree under the zoomed block. `query` lights matching nodes.
pub fn layout_blocks(
    root: &FlameNode,
    zoom: Option<&str>,
    metric: Metric,
    clock: Option<f64>,
    query: &str,
) -> Vec<Block> {
    let flats = flatten(root, clock);
    let chain = zoom_chain(root, zoom);
    let target = chain[chain.len() - 1];
    let Some(top) = flats.iter().position(|f| std::ptr::eq(f.node, target)) else {
        return Vec::new();
    };

    let mut order = Vec::new();
    let mut stack = vec![top];
    while let Some(i) = stack.pop() {
        order.push(i);
        stack.extend(flats[i].children.iter().rev().copied());
    }
    let mut in_view = vec![false; flats.len()];
    for &i in &order {
        in_view[i] = true;
    }

    // Per flat index: (left %, width %, lane, lanes).
    let mut place = vec![(0.0_f64, 0.0_f64, 0_usize, 1_usize); flats.len()];
    let base = flats[top].depth;
    match metric {
        Metric::Time => {
            let from = flats[top].start;
            let span = (flats[top].end - from).max(1.0);
            for &i in &order {
                let f = &flats[i];
                let left = ((f.start - from) / span * 100.0).clamp(0.0, 100.0);
                let right = ((f.end - from) / span * 100.0).clamp(0.0, 100.0);
                place[i].0 = left;
                place[i].1 = (right - left).max(0.0);
            }
            let depths = order
                .iter()
                .map(|&i| flats[i].depth - base)
                .max()
                .unwrap_or(0);
            for row in 0..=depths {
                let mut members: Vec<usize> = order
                    .iter()
                    .copied()
                    .filter(|&i| flats[i].depth - base == row)
                    .collect();
                members.sort_by(|a, b| flats[*a].start.total_cmp(&flats[*b].start));
                let mut ends: Vec<f64> = Vec::new();
                let mut assigned = Vec::with_capacity(members.len());
                for &i in &members {
                    let lane = match ends.iter().position(|end| *end <= flats[i].start) {
                        Some(lane) => {
                            ends[lane] = flats[i].end;
                            lane
                        }
                        None => {
                            ends.push(flats[i].end);
                            ends.len() - 1
                        }
                    };
                    assigned.push((i, lane));
                }
                let lanes = ends.len().max(1);
                for (i, lane) in assigned {
                    place[i].2 = lane;
                    place[i].3 = lanes;
                }
            }
        }
        Metric::Tokens | Metric::Cost => {
            let total = flats[top].value(metric);
            let mut stack = vec![(top, 0.0_f64)];
            while let Some((i, x)) = stack.pop() {
                if total > 0.0 {
                    place[i].0 = x / total * 100.0;
                    place[i].1 = flats[i].value(metric) / total * 100.0;
                }
                let mut at = x;
                for &child in &flats[i].children {
                    stack.push((child, at));
                    at += flats[child].value(metric);
                }
            }
        }
    }

    order
        .iter()
        .map(|&i| {
            let f = &flats[i];
            let (left, width, lane, lanes) = place[i];
            Block {
                id: f.node.id.clone(),
                name: f.node.name.clone(),
                kind: f.node.kind,
                status: f.status(),
                start: f.start,
                end: f.end,
                own_tokens: f.own_tokens,
                own_cost: f.own_cost,
                total_tokens: f.total_tokens,
                total_cost: f.total_cost,
                row: f.depth - base,
                left,
                width,
                lane,
                lanes,
                value: f.value(metric),
                matched: node_matches(f.node, query),
                parent_id: f
                    .parent
                    .filter(|p| in_view[*p])
                    .map(|p| flats[p].node.id.clone()),
                first_child_id: f
                    .children
                    .iter()
                    .find(|c| in_view[**c])
                    .map(|c| flats[*c].node.id.clone()),
            }
        })
        .collect()
}

/// The block that a key moves focus to: left and right along the row, up to the
/// parent, down to the first child, Home to the zoomed block (the first in `blocks`).
pub fn next_focus(blocks: &[Block], from: &str, key: &str) -> Option<String> {
    let at = blocks.iter().find(|b| b.id == from)?;
    match key {
        "ArrowLeft" | "ArrowRight" => {
            let mut row: Vec<&Block> = blocks.iter().filter(|b| b.row == at.row).collect();
            row.sort_by(|a, b| a.left.total_cmp(&b.left).then(a.lane.cmp(&b.lane)));
            let p = row.iter().position(|b| b.id == from)?;
            let next = if key == "ArrowLeft" {
                p.checked_sub(1)?
            } else {
                p + 1
            };
            row.get(next).map(|b| b.id.clone())
        }
        "ArrowUp" => at.parent_id.clone(),
        "ArrowDown" => at.first_child_id.clone(),
        "Home" => blocks.first().map(|b| b.id.clone()),
        _ => None,
    }
}

/// Whether `query` lights `node`. Agents match on their name alone; calls also match
/// their model, tool and detail. An empty query lights nothing.
pub fn node_matches(node: &FlameNode, query: &str) -> bool {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return false;
    }
    let hit = |text: &str| text.to_lowercase().contains(&needle);
    hit(&node.name)
        || (node.kind != FlameKind::Agent
            && [
                node.model.as_deref(),
                node.tool.as_deref(),
                node.detail.as_deref(),
            ]
            .into_iter()
            .flatten()
            .any(hit))
}

/// Matches over the whole run, whatever the zoom.
pub fn match_count(root: &FlameNode, query: &str) -> usize {
    usize::from(node_matches(root, query))
        + root
            .children
            .iter()
            .map(|child| match_count(child, query))
            .sum::<usize>()
}

/// A 1, 2 or 5 times power-of-ten step that leaves at most eight ticks.
pub fn nice_step(span: f64) -> f64 {
    let span = if span.is_finite() && span > 0.0 {
        span
    } else {
        1.0
    };
    let magnitude = 10f64.powf((span / 8.0).log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * magnitude)
        .find(|step| span / step <= 8.0)
        .unwrap_or(magnitude * 10.0)
}

/// Tick values in `from..=to` at a nice step; none when the span is empty.
pub fn axis_ticks(from: f64, to: f64) -> Vec<f64> {
    let span = to - from;
    if !(span.is_finite() && span > 0.0) {
        return Vec::new();
    }
    let step = nice_step(span);
    let mut at = (from / step).ceil() * step;
    let mut out = Vec::new();
    while at <= to + step * 1e-9 && out.len() < 16 {
        out.push(at);
        at += step;
    }
    out
}

fn group_digits(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Ms as `412ms`, `4.2s`, or `m:ss` from a minute.
pub fn format_duration(ms: f64) -> String {
    let ms = sane(ms);
    if ms < 1000.0 {
        format!("{}ms", ms.round() as u64)
    } else if ms < 60_000.0 {
        format!("{:.1}s", ms / 1000.0)
    } else {
        format_mm_ss(ms.round() as u64)
    }
}

/// Tokens with thousands separators, such as `12,408`.
pub fn format_tokens(value: f64) -> String {
    group_digits(sane(value).round() as u64)
}

/// Dollars: two decimals, or four below one cent.
pub fn format_dollars(amount: f64) -> String {
    let amount = sane(amount);
    if amount > 0.0 && amount < 0.01 {
        format!("${amount:.4}")
    } else {
        format!("${amount:.2}")
    }
}

/// Accessible name of a block: name, kind, status, start, duration, tokens and cost.
pub fn describe_block(block: &Block, cost_text: &str) -> String {
    format!(
        "{}, {}, {}, from {} for {:.1} s, {} tokens, {}",
        block.name,
        block.kind.word(),
        block.status.word(),
        format_mm_ss(block.start as u64),
        (block.end - block.start) / 1000.0,
        format_tokens(block.total_tokens),
        cost_text
    )
}

pub fn initial(name: &str) -> String {
    name.chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_else(|| "?".to_string())
}

/// The node with `id`, searched depth first.
pub fn find_node<'a>(root: &'a FlameNode, id: &str) -> Option<&'a FlameNode> {
    if root.id == id {
        return Some(root);
    }
    root.children.iter().find_map(|child| find_node(child, id))
}
