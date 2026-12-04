//! Pure rules of the delegated run chat: agent and run states, the team order,
//! answers, zoom and the streamed reply. Nothing here touches the DOM.

/// Answer id that closes the working step instead of starting the next one.
pub const SKIP_ANSWER: &str = "skip";
/// Smallest and largest zoom the canvas controls reach.
pub const ZOOM_MIN: f64 = 0.5;
pub const ZOOM_MAX: f64 = 1.5;
const ZOOM_STEP: f64 = 0.1;
/// Card width, gap and side padding of the team, in CSS px at zoom 1.
const CARD_WIDTH: f64 = 200.0;
const GAP: f64 = 16.0;
const PAD: f64 = 16.0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    Done,
    Working,
    Waiting,
}

impl StepState {
    pub fn word(self) -> &'static str {
        match self {
            Self::Done => "Done",
            Self::Working => "Working",
            Self::Waiting => "Waiting",
        }
    }

    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Working => "working",
            Self::Waiting => "waiting",
        }
    }

    pub(super) fn glyph(self) -> &'static str {
        match self {
            Self::Done => "✓",
            Self::Working => "●",
            Self::Waiting => "○",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub label: String,
    pub state: StepState,
}

/// One unit of the team. The orchestrator is an `Agent` too; its `tier` is unused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agent {
    pub id: String,
    pub role: String,
    pub description: String,
    pub model_label: String,
    /// Row in the team diagram. Tier 1 sits directly under the orchestrator.
    pub tier: u8,
    pub step_list: Vec<Step>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockTone {
    Wait,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub id: String,
    pub full_label: String,
    pub short_label: String,
}

/// Work that waits for the person. Answers are the host's choice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub id: String,
    pub agent_id: String,
    pub tone: BlockTone,
    pub message: String,
    /// Short phrase read after the role in the card's name, for example "account link".
    pub waiting_for: String,
    pub answer_list: Vec<Answer>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chat {
    pub id: String,
    pub title: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentState {
    Idle,
    Working,
    NeedsYou,
    Done,
    Failed,
}

impl AgentState {
    pub fn word(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Working => "Working",
            Self::NeedsYou => "Needs you",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }

    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Working => "working",
            Self::NeedsYou => "needs-you",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunPhase {
    Empty,
    Loading,
    Waiting,
    Running,
    Complete,
}

/// Applies an answer to an agent. A skip closes its working step; any answer starts
/// the next waiting step. With nothing waiting, the agent keeps its steps as they are.
pub fn resume_agent(agent: &Agent, answer_id: &str) -> Agent {
    let mut next = agent.clone();
    if answer_id == SKIP_ANSWER {
        if let Some(step) = next
            .step_list
            .iter_mut()
            .find(|step| step.state == StepState::Working)
        {
            step.state = StepState::Done;
        }
    }
    if let Some(step) = next
        .step_list
        .iter_mut()
        .find(|step| step.state == StepState::Waiting)
    {
        step.state = StepState::Working;
    }
    next
}

/// The state word of `agent` given the blocks open on it.
pub fn agent_state(agent: &Agent, open: &[Block]) -> AgentState {
    if open.iter().any(|block| block.tone == BlockTone::Error) {
        AgentState::Failed
    } else if !open.is_empty() {
        AgentState::NeedsYou
    } else if !agent
        .step_list
        .iter()
        .any(|step| step.state != StepState::Waiting)
    {
        AgentState::Idle
    } else if agent
        .step_list
        .iter()
        .all(|step| step.state == StepState::Done)
    {
        AgentState::Done
    } else {
        AgentState::Working
    }
}

pub fn run_phase(
    empty: bool,
    loading: bool,
    open_count: usize,
    done: usize,
    total: usize,
) -> RunPhase {
    if loading {
        RunPhase::Loading
    } else if empty {
        RunPhase::Empty
    } else if open_count > 0 {
        RunPhase::Waiting
    } else if total > 0 && done == total {
        RunPhase::Complete
    } else {
        RunPhase::Running
    }
}

/// The run bar counter: "N of M done", or "N/N done" once the run is complete.
pub fn progress_text(phase: RunPhase, done: usize, total: usize) -> String {
    match phase {
        RunPhase::Complete => format!("{total}/{total} done"),
        _ => format!("{done} of {total} done"),
    }
}

/// What an idle agent's step area says: "Nothing yet" before any step, else its turn.
pub fn idle_line(agent: &Agent) -> &'static str {
    if agent.step_list.is_empty() {
        "Nothing yet"
    } else {
        "Waiting for its turn"
    }
}

pub fn steps_summary(count: usize) -> String {
    match count {
        1 => "1 step".to_string(),
        n => format!("{n} steps"),
    }
}

/// The accessible name of an agent card, for example "Research, needs you, waiting for
/// account link".
pub fn card_label(role: &str, state: AgentState, waiting: Option<&str>) -> String {
    let phrase = state.word().to_lowercase();
    match waiting {
        Some(what) if !what.is_empty() => format!("{role}, {phrase}, waiting for {what}"),
        _ => format!("{role}, {phrase}"),
    }
}

/// Agent indices grouped by tier, tiers ascending, agents in input order within a tier.
pub fn tier_rows(agents: &[Agent]) -> Vec<(u8, Vec<usize>)> {
    let mut tiers: Vec<u8> = agents.iter().map(|agent| agent.tier).collect();
    tiers.sort_unstable();
    tiers.dedup();
    tiers
        .into_iter()
        .map(|tier| {
            let row = agents
                .iter()
                .enumerate()
                .filter(|(_, agent)| agent.tier == tier)
                .map(|(index, _)| index)
                .collect();
            (tier, row)
        })
        .collect()
}

/// The agent id that Down from the orchestrator and the roving Tab stop land on first.
pub fn first_agent(agents: &[Agent]) -> Option<String> {
    let rows = tier_rows(agents);
    rows.first()
        .and_then(|(_, row)| row.first())
        .map(|&index| agents[index].id.clone())
}

/// The neighbour of `from` within its own tier, `delta` steps away.
pub fn tier_neighbour(agents: &[Agent], from: &str, delta: isize) -> Option<String> {
    let here = agents.iter().find(|agent| agent.id == from)?;
    let row: Vec<&Agent> = agents
        .iter()
        .filter(|agent| agent.tier == here.tier)
        .collect();
    let at = row.iter().position(|agent| agent.id == from)?;
    let next = at.checked_add_signed(delta)?;
    row.get(next).map(|agent| agent.id.clone())
}

/// Ids in `open` that are not in `seen`, in the order given.
pub fn newly_open(open: &[String], seen: &[String]) -> Vec<String> {
    open.iter()
        .filter(|id| !seen.iter().any(|known| known == *id))
        .cloned()
        .collect()
}

/// Zoom after one step in (`delta` 1) or out (`delta` -1), in tenths, within bounds.
pub fn zoom_step(current: f64, delta: i32) -> f64 {
    let next = (current * 10.0).round() / 10.0 + f64::from(delta) * ZOOM_STEP;
    (next.clamp(ZOOM_MIN, ZOOM_MAX) * 10.0).round() / 10.0
}

/// The largest tenth of zoom at which the team of `natural` px fits the viewport, at
/// most 1. Without a measurement (SSR, tests) the team stays at 1.
pub fn fit_zoom(viewport: Option<f64>, natural: f64) -> f64 {
    match viewport {
        Some(width) if width > 0.0 && natural > 0.0 => {
            let tenths = ((width / natural).min(1.0) * 10.0).floor();
            tenths.max(ZOOM_MIN * 10.0) / 10.0
        }
        _ => 1.0,
    }
}

/// Width at zoom 1 of the widest tier.
pub fn stage_width(agents: &[Agent]) -> f64 {
    let widest = tier_rows(agents)
        .iter()
        .map(|(_, row)| row.len())
        .max()
        .unwrap_or(1)
        .max(1) as f64;
    widest * CARD_WIDTH + (widest - 1.0) * GAP + 2.0 * PAD
}

pub fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

/// The text up to the start of word number `words` (zero based), so the first
/// `words` words are shown with the whitespace before the next one.
pub fn reveal_prefix(text: &str, words: usize) -> &str {
    let mut count = 0;
    let mut in_word = false;
    for (index, ch) in text.char_indices() {
        if ch.is_whitespace() {
            in_word = false;
        } else if !in_word {
            if count == words {
                return &text[..index];
            }
            count += 1;
            in_word = true;
        }
    }
    text
}

pub fn can_send(text: &str) -> bool {
    !text.trim().is_empty()
}

/// The blocks in `open` that belong to `agent_id`.
pub fn blocks_for(open: &[Block], agent_id: &str) -> Vec<Block> {
    open.iter()
        .filter(|block| block.agent_id == agent_id)
        .cloned()
        .collect()
}
