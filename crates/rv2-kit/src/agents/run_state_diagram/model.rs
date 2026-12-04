//! The run state diagram's data and its pure rules: which states and moves are drawn,
//! the grid cell of each state, durations, counts and the words of accessible names.

use std::collections::VecDeque;

use rv2_affect::badge::group_thousands;

use crate::agents::single_run_status_card::spoken_duration;

const COLOUR_MAX_LEN: usize = 40;

/// How a state reads to the person watching.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum StateKind {
    #[default]
    Normal,
    /// A person must act before the run continues.
    Waiting,
    Error,
    /// Terminal success.
    Final,
}

impl StateKind {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Waiting => "waiting",
            Self::Error => "error",
            Self::Final => "final",
        }
    }

    /// The kind word on the card and in the accessible name; empty for `Normal`.
    pub(super) fn word(self) -> &'static str {
        match self {
            Self::Normal => "",
            Self::Waiting => "Waiting",
            Self::Error => "Error",
            Self::Final => "Final",
        }
    }

    /// The status word after the current state in the header subline.
    pub(super) fn status(self) -> &'static str {
        match self {
            Self::Normal => "Running",
            Self::Waiting => "Needs you",
            Self::Error => "Failed",
            Self::Final => "Finished",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tool {
    pub name: String,
    /// Image URL shown in the tile. Absent shows the initial of the name.
    pub logo: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct State {
    /// Stable identity. Moves and `current` refer to it.
    pub id: String,
    /// Two or three words.
    pub label: String,
    pub kind: StateKind,
    pub description: Option<String>,
    /// Accent for the state's icon. A value that is not a plain CSS colour is ignored.
    pub color: Option<String>,
    pub tools: Vec<Tool>,
    /// Total time spent in this state so far, in milliseconds.
    pub time_ms: Option<f64>,
    /// How many times the run entered this state. Absent means zero.
    pub visits: Option<u64>,
    /// Pins the state to a grid column.
    pub col: Option<u32>,
    /// Pins the state to a grid row.
    pub row: Option<u32>,
}

impl State {
    pub fn new(id: &str, label: &str) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: StateKind::Normal,
            description: None,
            color: None,
            tools: Vec::new(),
            time_ms: None,
            visits: None,
            col: None,
            row: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Transition {
    /// Identity. A repeated id is ignored.
    pub id: Option<String>,
    pub from: String,
    pub to: String,
    /// Trigger, two or three words.
    pub label: String,
    /// How many times the run took this move. Absent means zero.
    pub count: Option<u64>,
    pub detail: Option<String>,
}

impl Transition {
    pub fn new(from: &str, to: &str, label: &str) -> Self {
        Self {
            id: None,
            from: from.into(),
            to: to.into(),
            label: label.into(),
            count: None,
            detail: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Agent {
    pub name: String,
    pub model: Option<String>,
    /// A small generated mark. Absent shows the initial of the name.
    pub mark: Option<String>,
    /// Logo of the model's maker, as an image URL.
    pub logo: Option<String>,
}

/// What the `on_select` callback receives when a card opens.
#[derive(Clone, Debug, PartialEq)]
pub enum Selection {
    State(State),
    Transition(Transition),
}

pub(super) fn index_of(states: &[State], id: &str) -> Option<usize> {
    states.iter().position(|s| s.id == id)
}

pub(super) fn label_of(states: &[State], id: &str) -> String {
    index_of(states, id).map_or_else(|| id.to_string(), |i| states[i].label.clone())
}

/// The states and moves the diagram draws. A repeated state id is ignored. A move is
/// ignored when an end is missing or its id repeats an earlier move's.
pub fn usable(states: &[State], transitions: &[Transition]) -> (Vec<State>, Vec<Transition>) {
    let mut kept: Vec<State> = Vec::new();
    for state in states {
        if !kept.iter().any(|k| k.id == state.id) {
            kept.push(state.clone());
        }
    }
    let mut seen: Vec<&str> = Vec::new();
    let mut moves = Vec::new();
    for t in transitions {
        if index_of(&kept, &t.from).is_none() || index_of(&kept, &t.to).is_none() {
            continue;
        }
        if let Some(id) = t.id.as_deref() {
            if seen.contains(&id) {
                continue;
            }
            seen.push(id);
        }
        moves.push(t.clone());
    }
    (kept, moves)
}

/// Each move as (source index, destination index). Expects the output of [`usable`].
pub(super) fn edges_of(states: &[State], moves: &[Transition]) -> Vec<(usize, usize)> {
    moves
        .iter()
        .map(|t| {
            (
                index_of(states, &t.from).unwrap_or(0),
                index_of(states, &t.to).unwrap_or(0),
            )
        })
        .collect()
}

pub(super) fn counts_of(moves: &[Transition]) -> Vec<u64> {
    moves.iter().map(|t| t.count.unwrap_or(0)).collect()
}

pub(super) fn adjacent(edges: &[(usize, usize)], a: usize, b: usize) -> bool {
    edges
        .iter()
        .any(|&(from, to)| (from == a && to == b) || (from == b && to == a))
}

/// Grid cell (column, row) of each state, in the order given. A state pinned by `col`
/// and `row` keeps that cell. Any other state takes its shortest-path column from the
/// first state, and the next free row in that column. `states` and `moves` must be the
/// output of [`usable`].
pub fn grid_cells(states: &[State], moves: &[Transition]) -> Vec<(u32, u32)> {
    if states.is_empty() {
        return Vec::new();
    }
    let edges = edges_of(states, moves);
    let mut level: Vec<Option<u32>> = vec![None; states.len()];
    level[0] = Some(0);
    let mut queue = VecDeque::from([0_usize]);
    while let Some(at) = queue.pop_front() {
        let depth = level[at].unwrap_or(0);
        for &(from, to) in &edges {
            if from == at && level[to].is_none() {
                level[to] = Some(depth + 1);
                queue.push_back(to);
            }
        }
    }
    let mut cells: Vec<Option<(u32, u32)>> = states.iter().map(|s| s.col.zip(s.row)).collect();
    let mut taken: Vec<(u32, u32)> = cells.iter().flatten().copied().collect();
    for (i, state) in states.iter().enumerate() {
        if cells[i].is_some() {
            continue;
        }
        let col = state.col.unwrap_or_else(|| level[i].unwrap_or(0));
        let row = state
            .row
            .unwrap_or_else(|| (0_u32..).find(|r| !taken.contains(&(col, *r))).unwrap_or(0));
        cells[i] = Some((col, row));
        taken.push((col, row));
    }
    cells.into_iter().map(|c| c.unwrap_or((0, 0))).collect()
}

/// Default duration text: seconds below one minute, then minutes and seconds.
pub fn default_duration(ms: f64) -> String {
    let total = (ms.max(0.0) / 1000.0) as u64;
    if total < 60 {
        format!("{total}s")
    } else {
        format!("{}m {:02}s", total / 60, total % 60)
    }
}

/// A card count: thousands separators below 10,000, then `k` and `M`.
pub fn abbreviate(n: u64) -> String {
    if n < 10_000 {
        group_thousands(n as i64)
    } else if n < 1_000_000 {
        format!("{}k", n / 1000)
    } else {
        format!("{}M", n / 1_000_000)
    }
}

pub(super) fn times(n: u64) -> String {
    if n == 1 {
        "1 time".to_string()
    } else {
        format!("{} times", group_thousands(n as i64))
    }
}

pub(super) fn visits_text(n: u64) -> String {
    if n == 1 {
        "1 visit".to_string()
    } else {
        format!("{} visits", abbreviate(n))
    }
}

/// Accessible name of a state's card: label, kind word, current, visits and, once
/// reached, the time spent.
pub fn state_name(state: &State, current: bool) -> String {
    let visits = state.visits.unwrap_or(0);
    let reached = current || visits > 0;
    let mut parts = vec![state.label.clone()];
    if state.kind != StateKind::Normal {
        parts.push(state.kind.word().to_string());
    }
    if current {
        parts.push("current".to_string());
    }
    if visits == 0 {
        parts.push("not visited".to_string());
    } else {
        parts.push(format!("visited {}", times(visits)));
    }
    if let Some(ms) = state
        .time_ms
        .filter(|ms| reached && ms.is_finite() && *ms >= 0.0)
    {
        parts.push(format!("{} spent", spoken_duration(ms as u64)));
    }
    parts.join(", ")
}

/// Accessible name of a move's count control: trigger, source, destination and count.
/// A move from a state to itself reads as a retry.
pub fn move_name(t: &Transition, from: &str, to: &str, count: u64) -> String {
    if t.from == t.to {
        format!("{}: retry of {from}, {}", t.label, times(count))
    } else {
        format!("{}: {from} to {to}, {}", t.label, times(count))
    }
}

/// A colour value that cannot close the declaration it is written into.
pub(super) fn safe_colour(value: &str) -> Option<&str> {
    let ok = !value.is_empty()
        && value.len() <= COLOUR_MAX_LEN
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || " #(),.%-".contains(c));
    ok.then_some(value)
}
