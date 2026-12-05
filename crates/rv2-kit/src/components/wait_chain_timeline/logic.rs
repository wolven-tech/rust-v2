//! Pure logic for the wait-chain timeline: the what-if state, the schedule and its
//! critical path, lane navigation, and the formatting the axis and toast use.

use std::collections::{BTreeMap, BTreeSet};

use super::{Lane, MIN_DURATION_MS, Span, WhatIf};

/// The editable part of a run: durations, lane order and floors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunState {
    pub durations: BTreeMap<String, u64>,
    pub lanes: BTreeMap<String, Vec<String>>,
    pub floors: BTreeMap<String, u64>,
}

impl RunState {
    /// The run as supplied. `spans` should already be `normalize`d.
    pub fn supplied(spans: &[Span], lanes: &[Lane]) -> Self {
        let mut state = Self::default();
        for lane in lanes {
            let ids = spans
                .iter()
                .filter(|span| span.lane == lane.id)
                .map(|span| span.id.clone())
                .collect();
            state.lanes.insert(lane.id.clone(), ids);
        }
        for span in spans {
            state.durations.insert(span.id.clone(), span.duration);
            if let Some(start) = span.start {
                state.floors.insert(span.id.clone(), start);
            }
        }
        state
    }
}

/// Drops spans on unknown lanes and repeated ids, and raises durations to the minimum.
pub fn normalize(spans: &[Span], lanes: &[Lane]) -> Vec<Span> {
    let lane_ids: BTreeSet<&str> = lanes.iter().map(|lane| lane.id.as_str()).collect();
    let mut seen = BTreeSet::new();
    spans
        .iter()
        .filter(|span| lane_ids.contains(span.lane.as_str()) && seen.insert(span.id.as_str()))
        .map(|span| Span {
            duration: span.duration.max(MIN_DURATION_MS),
            ..span.clone()
        })
        .collect()
}

/// Forward and backward pass over the run. Indices match the normalized spans.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Schedule {
    pub starts: Vec<u64>,
    pub ends: Vec<u64>,
    pub slack: Vec<u64>,
    pub run_end: u64,
    /// Dependency edges that survived cycle breaking, as (from, to).
    pub edges: Vec<(usize, usize)>,
}

impl Schedule {
    pub fn is_critical(&self, index: usize) -> bool {
        self.slack.get(index) == Some(&0)
    }
}

/// Schedules the run. Cycles and unknown ids are dropped edge by edge.
pub fn schedule(spans: &[Span], state: &RunState) -> Schedule {
    let n = spans.len();
    let index: BTreeMap<&str, usize> = spans
        .iter()
        .enumerate()
        .map(|(i, span)| (span.id.as_str(), i))
        .collect();
    let dur: Vec<u64> = spans
        .iter()
        .map(|span| {
            state
                .durations
                .get(&span.id)
                .copied()
                .unwrap_or(span.duration)
        })
        .collect();

    // (predecessor, is_dependency). A lane predecessor is not drawn as a connector.
    let mut preds: Vec<Vec<(usize, bool)>> = vec![Vec::new(); n];
    for (i, span) in spans.iter().enumerate() {
        for dep in &span.deps {
            if let Some(&j) = index.get(dep.as_str())
                && j != i
                && !preds[i].iter().any(|&(p, _)| p == j)
            {
                preds[i].push((j, true));
            }
        }
    }
    for ids in state.lanes.values() {
        let mut prev: Option<usize> = None;
        for id in ids {
            let Some(&i) = index.get(id.as_str()) else {
                continue;
            };
            if let Some(p) = prev
                && p != i
                && !preds[i].iter().any(|&(q, _)| q == p)
            {
                preds[i].push((p, false));
            }
            prev = Some(i);
        }
    }

    let mut mark = vec![0u8; n];
    let mut order = Vec::with_capacity(n);
    let mut kept: Vec<Vec<(usize, bool)>> = vec![Vec::new(); n];
    for u in 0..n {
        if mark[u] == 0 {
            visit(u, &preds, &mut mark, &mut order, &mut kept);
        }
    }

    let mut starts = vec![0u64; n];
    let mut ends = vec![0u64; n];
    for &u in &order {
        let mut start = state.floors.get(&spans[u].id).copied().unwrap_or(0);
        for &(p, _) in &kept[u] {
            start = start.max(ends[p]);
        }
        starts[u] = start;
        ends[u] = start + dur[u];
    }
    let run_end = ends.iter().copied().max().unwrap_or(0);

    let mut succ: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (u, list) in kept.iter().enumerate() {
        for &(p, _) in list {
            succ[p].push(u);
        }
    }
    let mut latest_start = vec![0u64; n];
    let mut slack = vec![0u64; n];
    for &u in order.iter().rev() {
        let finish = succ[u]
            .iter()
            .map(|&s| latest_start[s])
            .min()
            .unwrap_or(run_end);
        latest_start[u] = finish.saturating_sub(dur[u]);
        slack[u] = latest_start[u].saturating_sub(starts[u]);
    }

    let mut edges = Vec::new();
    for (u, list) in kept.iter().enumerate() {
        for &(p, dependency) in list {
            if dependency {
                edges.push((p, u));
            }
        }
    }

    Schedule {
        starts,
        ends,
        slack,
        run_end,
        edges,
    }
}

fn visit(
    u: usize,
    preds: &[Vec<(usize, bool)>],
    mark: &mut [u8],
    order: &mut Vec<usize>,
    kept: &mut [Vec<(usize, bool)>],
) {
    mark[u] = 1;
    for &(p, dependency) in &preds[u] {
        match mark[p] {
            0 => {
                visit(p, preds, mark, order, kept);
                kept[u].push((p, dependency));
            }
            2 => kept[u].push((p, dependency)),
            _ => {}
        }
    }
    mark[u] = 2;
    order.push(u);
}

/// Indices of the critical spans, earliest first.
pub fn critical_chain(spans: &[Span], sched: &Schedule) -> Vec<usize> {
    let mut chain: Vec<usize> = (0..spans.len()).filter(|&i| sched.is_critical(i)).collect();
    chain.sort_by_key(|&i| (sched.starts[i], i));
    chain
}

/// The payload `on_change` receives.
pub fn what_if(spans: &[Span], state: &RunState, sched: &Schedule, base_end: u64) -> WhatIf {
    WhatIf {
        durations: state.durations.clone(),
        lanes: state.lanes.clone(),
        end: sched.run_end,
        base_end,
        critical: critical_chain(spans, sched)
            .into_iter()
            .map(|i| spans[i].id.clone())
            .collect(),
    }
}

/// `"20 seconds"`, `"22.5 seconds"`, `"1 min 5 s"`: seconds below one minute.
pub fn format_default_duration(ms: u64) -> String {
    if ms < 60_000 {
        let tenths = (ms + 50) / 100;
        return match (tenths / 10, tenths % 10) {
            (1, 0) => "1 second".to_string(),
            (s, 0) => format!("{s} seconds"),
            (s, t) => format!("{s}.{t} seconds"),
        };
    }
    let secs = (ms + 500) / 1_000;
    format!("{} min {} s", secs / 60, secs % 60)
}

/// The axis step: 1, 2, 5 or 10 times a power of ten, at least `raw`.
pub fn tick_step(raw: u64) -> u64 {
    let raw = raw.max(1);
    let mut magnitude = 1u64;
    while magnitude.saturating_mul(10) <= raw {
        magnitude *= 10;
    }
    [1, 2, 5, 10]
        .iter()
        .map(|factor| magnitude * factor)
        .find(|step| *step >= raw)
        .unwrap_or(raw)
}

pub(super) fn tick_label(ms: u64) -> String {
    if ms > 0 && ms.is_multiple_of(60_000) {
        format!("{} min", ms / 60_000)
    } else if ms.is_multiple_of(1_000) {
        format!("{}s", ms / 1_000)
    } else {
        format!("{:.1}s", ms as f64 / 1_000.0)
    }
}

pub(super) fn index_of(spans: &[Span], id: &str) -> Option<usize> {
    spans.iter().position(|span| span.id == id)
}

pub(super) fn dom_id(base: &str, index: usize) -> String {
    format!("{base}-s{index}")
}

/// Lane index and position within that lane.
fn locate(state: &RunState, lane_ids: &[String], id: &str) -> Option<(usize, usize)> {
    lane_ids.iter().enumerate().find_map(|(lane, key)| {
        let pos = state.lanes.get(key)?.iter().position(|s| s == id)?;
        Some((lane, pos))
    })
}

/// The step before or after `id` on its own lane.
pub fn lane_neighbour(
    state: &RunState,
    lane_ids: &[String],
    id: &str,
    forward: bool,
) -> Option<String> {
    let (lane, pos) = locate(state, lane_ids, id)?;
    let list = state.lanes.get(&lane_ids[lane])?;
    let next = if forward {
        pos + 1
    } else {
        pos.checked_sub(1)?
    };
    list.get(next).cloned()
}

/// The first or last step on `id`'s lane.
pub fn lane_edge(state: &RunState, lane_ids: &[String], id: &str, last: bool) -> Option<String> {
    let (lane, _) = locate(state, lane_ids, id)?;
    let list = state.lanes.get(&lane_ids[lane])?;
    let edge = if last { list.last() } else { list.first() };
    edge.cloned()
}

/// On the adjacent lane, the step whose start is nearest to `id`'s; ties take the earlier.
pub fn lane_step(
    spans: &[Span],
    state: &RunState,
    sched: &Schedule,
    lane_ids: &[String],
    id: &str,
    down: bool,
) -> Option<String> {
    let (lane, _) = locate(state, lane_ids, id)?;
    let target = if down { lane + 1 } else { lane.checked_sub(1)? };
    let list = state.lanes.get(lane_ids.get(target)?)?;
    let here = sched.starts[index_of(spans, id)?];
    list.iter()
        .filter_map(|other| {
            let j = index_of(spans, other)?;
            Some((sched.starts[j].abs_diff(here), sched.starts[j], other))
        })
        .min_by_key(|(gap, start, _)| (*gap, *start))
        .map(|(_, _, other)| other.clone())
}

/// Moves `id` to the adjacent lane and pins its start to where it is now. It is
/// placed among that lane's steps by start time.
pub fn move_to_lane(
    spans: &[Span],
    state: &RunState,
    sched: &Schedule,
    lane_ids: &[String],
    id: &str,
    down: bool,
) -> Option<RunState> {
    let (lane, pos) = locate(state, lane_ids, id)?;
    let target = if down { lane + 1 } else { lane.checked_sub(1)? };
    let target_id = lane_ids.get(target)?;
    let here = sched.starts[index_of(spans, id)?];
    let mut next = state.clone();
    next.lanes.get_mut(&lane_ids[lane])?.remove(pos);
    let list = next.lanes.get_mut(target_id)?;
    let at = list
        .iter()
        .position(|other| index_of(spans, other).is_some_and(|j| sched.starts[j] > here))
        .unwrap_or(list.len());
    list.insert(at, id.to_string());
    next.floors.insert(id.to_string(), here);
    Some(next)
}

/// Steps that wait on `index`, directly or through others, earliest first. `index` leads.
pub fn follow_ups(sched: &Schedule, index: usize) -> Vec<usize> {
    let mut seen = vec![false; sched.starts.len()];
    let mut stack = vec![index];
    let mut out = Vec::new();
    while let Some(u) = stack.pop() {
        if std::mem::replace(&mut seen[u], true) {
            continue;
        }
        out.push(u);
        for &(from, to) in &sched.edges {
            if from == u {
                stack.push(to);
            }
        }
    }
    out.sort_by_key(|&i| (sched.starts[i], i));
    out
}

pub(super) fn relation_names(
    spans: &[Span],
    sched: &Schedule,
    i: usize,
    forward: bool,
) -> Vec<String> {
    let mut found: Vec<usize> = sched
        .edges
        .iter()
        .filter_map(|&(from, to)| {
            if forward {
                (from == i).then_some(to)
            } else {
                (to == i).then_some(from)
            }
        })
        .collect();
    found.sort_by_key(|&j| (sched.starts[j], j));
    found.into_iter().map(|j| spans[j].name.clone()).collect()
}

pub(super) fn join_or_nothing(names: &[String]) -> String {
    if names.is_empty() {
        "Nothing".to_string()
    } else {
        names.join(", ")
    }
}

pub(super) fn first_span(lane_ids: &[String], state: &RunState) -> Option<String> {
    lane_ids
        .iter()
        .find_map(|lane| state.lanes.get(lane).and_then(|ids| ids.first().cloned()))
}

/// What an edit did to the run's end and chain, in words for the toast.
pub(super) fn change_message(
    spans: &[Span],
    before: &Schedule,
    after: &Schedule,
    change: &Change,
    format: fn(u64) -> String,
) -> String {
    let chain: Vec<String> = critical_chain(spans, after)
        .into_iter()
        .map(|i| spans[i].name.clone())
        .collect();
    let chain = chain.join(", ");
    let end = format(after.run_end);
    match change {
        Change::Reset => {
            format!("Back to the run as supplied: ends at {end}. Critical path: {chain}.")
        }
        Change::Edit(id) | Change::Move(id) => {
            if after.run_end < before.run_end {
                let by = format(before.run_end - after.run_end);
                format!("Run ends {by} sooner, at {end}. Critical path: {chain}.")
            } else if after.run_end > before.run_end {
                let by = format(after.run_end - before.run_end);
                format!("Run ends {by} later, at {end}. Critical path: {chain}.")
            } else if index_of(spans, id).is_some_and(|i| after.is_critical(i)) {
                format!("Run end unchanged at {end}. Critical path: {chain}.")
            } else {
                let name = index_of(spans, id)
                    .map(|i| spans[i].name.clone())
                    .unwrap_or_default();
                format!("Run end unchanged at {end}: {name} has slack.")
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Change {
    Edit(String),
    Move(String),
    Reset,
}
