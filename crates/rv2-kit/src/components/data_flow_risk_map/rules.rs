//! The rules behind the map's labels, footers, trace and card lines. Pure functions, so each is unit-tested.

use super::*;

/// `count` with the singular or plural noun.
pub fn count_text(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// "A", "A and B", "A, B and C".
pub fn join_list(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => (*one).to_string(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

/// Indexes of the flows in trace order. An empty `trace` means every flow in declaration order; ids that name no flow
/// are skipped.
pub fn trace_order(flows: &[Flow], trace: &[String]) -> Vec<usize> {
    if trace.is_empty() {
        return (0..flows.len()).collect();
    }
    trace
        .iter()
        .filter_map(|id| flows.iter().position(|flow| &flow.id == id))
        .collect()
}

/// The trace step for `tick`, wrapping over `len` steps; `None` when there is nothing to trace.
pub fn trace_slot(tick: u64, len: usize) -> Option<usize> {
    (len > 0).then(|| (tick % len as u64) as usize)
}

pub fn clamp_pace(ms: u32) -> u32 {
    ms.clamp(PACE_MIN_MS, PACE_MAX_MS)
}

/// The risk of `flow` that still needs action. A fixed risk, or no risk, gives `None`.
pub fn open_risk<'a>(flow: &'a Flow, resolved: &[String]) -> Option<&'a Risk> {
    flow.risk.as_ref().filter(|_| !resolved.contains(&flow.id))
}

/// Tone of a flow's square, connector and light: its risk level while the risk is open, neutral otherwise.
pub fn flow_tone(flow: &Flow, resolved: &[String]) -> &'static str {
    open_risk(flow, resolved).map_or("neutral", |risk| risk.level.tone())
}

pub fn touches(flow: &Flow, node_id: &str) -> bool {
    flow.from == node_id || flow.to == node_id
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeStats {
    pub flows: usize,
    pub open_risks: usize,
    pub top_risk: Option<RiskLevel>,
    pub personal_data: bool,
}

/// What a node's footer and card count: the flows touching it, its open risks with the highest level, and whether any
/// of those flows carries personal data.
pub fn node_stats(node_id: &str, flows: &[Flow], resolved: &[String]) -> NodeStats {
    let mut stats = NodeStats {
        flows: 0,
        open_risks: 0,
        top_risk: None,
        personal_data: false,
    };
    for flow in flows.iter().filter(|flow| touches(flow, node_id)) {
        stats.flows += 1;
        stats.personal_data |= flow.data == DataClass::Pii;
        if let Some(risk) = open_risk(flow, resolved) {
            stats.open_risks += 1;
            let high = risk.level == RiskLevel::High || stats.top_risk == Some(RiskLevel::High);
            stats.top_risk = Some(if high {
                RiskLevel::High
            } else {
                RiskLevel::Medium
            });
        }
    }
    stats
}

/// The footer chip that replaces the flow count while a node has open risks, e.g. "2 high risks".
pub fn risk_chip(stats: &NodeStats) -> Option<String> {
    let level = stats.top_risk?;
    Some(format!(
        "{} {} {}",
        stats.open_risks,
        level.word().to_lowercase(),
        if stats.open_risks == 1 {
            "risk"
        } else {
            "risks"
        }
    ))
}

fn holds(boundary: &Boundary, node_id: &str) -> bool {
    boundary.nodes.iter().any(|id| id == node_id)
}

/// Boundaries a flow crosses: those that hold exactly one of its two ends.
pub fn crossed_boundaries<'a>(flow: &Flow, boundaries: &'a [Boundary]) -> Vec<&'a Boundary> {
    boundaries
        .iter()
        .filter(|boundary| holds(boundary, &flow.from) != holds(boundary, &flow.to))
        .collect()
}

/// The boundary line of a flow card.
pub fn flow_boundary_line(flow: &Flow, boundaries: &[Boundary]) -> String {
    let crossed = crossed_boundaries(flow, boundaries);
    if !crossed.is_empty() {
        let labels: Vec<&str> = crossed.iter().map(|b| b.label.as_str()).collect();
        return format!("Crosses {}", join_list(&labels));
    }
    match boundaries
        .iter()
        .find(|b| holds(b, &flow.from) && holds(b, &flow.to))
    {
        Some(boundary) => format!("Stays inside {}", boundary.label),
        None => "Outside every boundary".to_string(),
    }
}

/// The boundary line of a node card.
pub fn node_boundary_line(node_id: &str, boundaries: &[Boundary]) -> String {
    let labels: Vec<&str> = boundaries
        .iter()
        .filter(|b| holds(b, node_id))
        .map(|b| b.label.as_str())
        .collect();
    if labels.is_empty() {
        "Outside every boundary".to_string()
    } else {
        format!("Inside {}", join_list(&labels))
    }
}

/// The display name of a node id, or the id itself when no node has it.
pub fn name_of<'a>(nodes: &'a [Node], id: &'a str) -> &'a str {
    nodes
        .iter()
        .find(|n| n.id == id)
        .map_or(id, |n| n.name.as_str())
}

/// Accessible name of a node card: name, kind, flow count and open risk count.
pub fn node_label(node: &Node, stats: &NodeStats) -> String {
    format!(
        "{}, {}, {}, {}",
        node.name,
        node.kind.word(),
        count_text(stats.flows, "flow", "flows"),
        count_text(stats.open_risks, "open risk", "open risks")
    )
}

/// Accessible name of a flow square: what travels, the route, the encryption and the risk when there is one.
pub fn square_label(flow: &Flow, from: &str, to: &str, resolved: &[String]) -> String {
    let transit = if flow.encrypted {
        "encrypted"
    } else {
        "not encrypted"
    };
    let risk = flow
        .risk
        .as_ref()
        .map(|risk| {
            let state = if open_risk(flow, resolved).is_some() {
                ""
            } else {
                ", fixed"
            };
            format!(", {} risk, {}{state}", risk.level.word(), risk.title)
        })
        .unwrap_or_default();
    format!(
        "{}, {}, from {from} to {to}, {transit}{risk}",
        flow.label,
        flow.data.word()
    )
}

/// The polite live-region text for the traced flow. While a card holds the trace, it says so instead.
pub fn trace_announcement(
    flow: &Flow,
    from: &str,
    to: &str,
    resolved: &[String],
    held: bool,
) -> String {
    if held {
        return "Tracing paused while a card is open.".to_string();
    }
    let state = match (&flow.risk, open_risk(flow, resolved)) {
        (_, Some(risk)) => format!("{} risk: {}", risk.level.word(), risk.title),
        (Some(risk), None) => format!("Risk fixed: {}", risk.title),
        (None, None) => "No risk".to_string(),
    };
    format!("Tracing {}, from {from} to {to}. {state}.", flow.label)
}

/// What a flow card says about personal data.
pub fn personal_line(flow: &Flow) -> &'static str {
    match (flow.data == DataClass::Pii, flow.redacted) {
        (true, false) => "Personal data sent as is",
        (true, true) => "Personal data redacted before sending",
        (false, true) => "Redacted before sending",
        (false, false) => "No personal data in this flow",
    }
}
