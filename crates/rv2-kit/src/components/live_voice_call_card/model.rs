//! Pure logic for the live voice call card: phases, turns, budget, clock and lane helpers.
//! Kept apart from the component so each stays under the size cap; re-exported by the parent.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use rv2_affect::badge::BadgeTone;
use rv2_affect::motion::number_ticker::format_value;

/// Bars kept per lane. The oldest drops off the leading edge.
pub const LANE_BARS: usize = 48;
/// Steps the headline takes to count up to the latest response.
pub(crate) const COUNT_FRAMES: u32 = 40;

/// Where the call is. Drives the badge, the agent mark, the lanes and the headline number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallPhase {
    Connecting,
    Listening,
    Thinking,
    Speaking,
    Ended,
}

impl CallPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Connecting => "Connecting",
            Self::Listening => "Listening",
            Self::Thinking => "Thinking",
            Self::Speaking => "Speaking",
            Self::Ended => "Ended",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Connecting => "connecting",
            Self::Listening => "listening",
            Self::Thinking => "thinking",
            Self::Speaking => "speaking",
            Self::Ended => "ended",
        }
    }

    pub fn tone(self) -> BadgeTone {
        match self {
            Self::Connecting | Self::Ended => BadgeTone::Neutral,
            Self::Listening => BadgeTone::Info,
            Self::Thinking => BadgeTone::Purple,
            Self::Speaking => BadgeTone::Success,
        }
    }

    pub fn is_live(self) -> bool {
        matches!(self, Self::Listening | Self::Thinking | Self::Speaking)
    }

    /// The clock runs and the lanes sample: a live call that is not paused.
    pub fn is_running(self, paused: bool) -> bool {
        !paused && !matches!(self, Self::Connecting | Self::Ended)
    }

    /// Pause and barge-in are operable: the call has started and has not ended.
    pub fn can_control(self) -> bool {
        !matches!(self, Self::Connecting | Self::Ended)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    Person,
    Agent,
}

/// Milliseconds spent in each stage of one agent response.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Latency {
    pub endpoint: u64,
    pub transcribe: u64,
    pub model: u64,
    pub voice: u64,
    pub network: u64,
}

impl Latency {
    pub fn stages(&self) -> [u64; 5] {
        [
            self.endpoint,
            self.transcribe,
            self.model,
            self.voice,
            self.network,
        ]
    }

    pub fn total(&self) -> u64 {
        self.stages().iter().sum()
    }
}

/// The five stages of a response, in the order they happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Endpoint,
    Transcribe,
    Model,
    Voice,
    Network,
}

impl Stage {
    pub const ALL: [Stage; 5] = [
        Stage::Endpoint,
        Stage::Transcribe,
        Stage::Model,
        Stage::Voice,
        Stage::Network,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Endpoint => "Endpoint",
            Self::Transcribe => "Transcribe",
            Self::Model => "Model",
            Self::Voice => "Voice",
            Self::Network => "Network",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    /// Stable key.
    pub id: String,
    pub speaker: Speaker,
    pub text: String,
    /// Words already spoken. Absent means fully spoken.
    pub spoken: Option<usize>,
    /// The person cut the turn off. Shown as a stopped turn.
    pub interrupted: bool,
    /// Agent turns only: from the end of the person's speech to the agent's first sound.
    pub response_ms: Option<u64>,
    /// Agent turns only: the five stages, which sum to `response_ms` when both are given.
    pub latency: Option<Latency>,
}

impl Turn {
    pub fn person(id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            speaker: Speaker::Person,
            text: text.into(),
            spoken: None,
            interrupted: false,
            response_ms: None,
            latency: None,
        }
    }

    pub fn agent(
        id: impl Into<String>,
        text: impl Into<String>,
        response_ms: u64,
        latency: Latency,
    ) -> Self {
        Self {
            id: id.into(),
            speaker: Speaker::Agent,
            text: text.into(),
            spoken: None,
            interrupted: false,
            response_ms: Some(response_ms),
            latency: Some(latency),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Agent {
    /// Derives the agent's pixel mark, so the same id always draws the same mark.
    pub id: String,
    pub name: String,
    /// Identity slot 1 to 6 (`--kit-id-N`) that tints the lane and the voice. The system accent
    /// when absent or out of range.
    pub color: Option<u8>,
}

/// Loudness of each side, 0 to 1. An absent side reads as silence.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Levels {
    pub person: f64,
    pub agent: f64,
}

impl Levels {
    pub fn clamped(self) -> Self {
        Self {
            person: clamp_unit(self.person),
            agent: clamp_unit(self.agent),
        }
    }
}

fn clamp_unit(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SettingsSection {
    pub title: Option<String>,
    pub items: Vec<SettingsItem>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SettingsItem {
    pub id: String,
    pub label: String,
    pub icon: Option<Element>,
    /// Set for a choice: the item shows a check and the menu stays open after a pick.
    pub checked: Option<bool>,
    pub on_select: Option<EventHandler<()>>,
}

/// A turn's response time: its own `response_ms`, else the sum of its stages.
pub fn response_of(turn: &Turn) -> Option<u64> {
    turn.response_ms.or_else(|| turn.latency.map(|l| l.total()))
}

pub fn latest_agent(turns: &[Turn]) -> Option<&Turn> {
    turns.iter().rev().find(|t| t.speaker == Speaker::Agent)
}

/// The response time of the newest agent turn: the number the headline shows.
pub fn latest_response(turns: &[Turn]) -> Option<u64> {
    latest_agent(turns).and_then(response_of)
}

/// Median of the values; for an even count, the floor of the mean of the two middle values.
pub fn median(values: &[u64]) -> Option<u64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let mid = sorted.len() / 2;
    Some(if sorted.len() % 2 == 1 {
        sorted[mid]
    } else {
        (sorted[mid - 1] + sorted[mid]) / 2
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Budget {
    Under(u64),
    Over(u64),
}

/// A response at or below the budget is under it, by the difference.
pub fn budget_verdict(response_ms: u64, budget_ms: u64) -> Budget {
    if response_ms > budget_ms {
        Budget::Over(response_ms - budget_ms)
    } else {
        Budget::Under(budget_ms - response_ms)
    }
}

/// Words already spoken and all words of a turn. An interrupted turn counts only what was spoken
/// before the cut; without a count, none of it.
pub fn word_progress(turn: &Turn) -> (usize, usize) {
    let total = turn.text.split_whitespace().count();
    let spoken = if turn.interrupted {
        turn.spoken.unwrap_or(0)
    } else {
        turn.spoken.unwrap_or(total)
    };
    (spoken.min(total), total)
}

/// A turn has ended when it is interrupted or every word is spoken.
pub fn turn_ended(turn: &Turn) -> bool {
    turn.interrupted || {
        let (spoken, total) = word_progress(turn);
        spoken >= total
    }
}

/// The text the live region announces: the newest ended turn, with its speaker.
pub fn announcement(turns: &[Turn], agent_name: &str, person_name: &str) -> Option<String> {
    turns.iter().rev().find(|t| turn_ended(t)).map(|t| {
        let who = match t.speaker {
            Speaker::Person => person_name,
            Speaker::Agent => agent_name,
        };
        if t.interrupted {
            format!("{who}, interrupted: {}", t.text)
        } else {
            format!("{who}: {}", t.text)
        }
    })
}

/// `m:ss`, or `h:mm:ss` from an hour.
pub fn format_clock(ms: u64) -> String {
    crate::internal::text::clock_secs(ms / 1000)
}

/// `1,180 ms`.
pub fn ms_text(ms: u64) -> String {
    format!("{} ms", format_value(ms as f64, 0, true))
}

/// Whole percent of `whole`, rounded; zero when `whole` is zero.
pub fn share_percent(part: u64, whole: u64) -> u64 {
    if whole == 0 {
        0
    } else {
        (part as f64 * 100.0 / whole as f64).round() as u64
    }
}

/// `over budget by 280 ms` or `under budget by 120 ms`.
pub fn verdict_text(response_ms: u64, budget_ms: u64) -> String {
    match budget_verdict(response_ms, budget_ms) {
        Budget::Over(by) => format!("over budget by {}", ms_text(by)),
        Budget::Under(by) => format!("under budget by {}", ms_text(by)),
    }
}

/// The headline's accessible name: the total and whether it is under or over budget, in words.
pub fn headline_label(response_ms: Option<u64>, budget_ms: u64) -> String {
    match response_ms {
        None => "Voice to voice: no response yet".to_string(),
        Some(ms) => format!(
            "Voice to voice: {}, {}",
            ms_text(ms),
            verdict_text(ms, budget_ms)
        ),
    }
}

/// The headline value at `frame` of the count-up, ease-out cubic, reaching `target` on the last.
pub fn count_value(target: u64, frame: u32) -> u64 {
    let t = f64::from(frame.min(COUNT_FRAMES)) / f64::from(COUNT_FRAMES);
    (target as f64 * (1.0 - (1.0 - t).powi(3))).round() as u64
}

/// A lane bar's height in percent of its track. Silence keeps a sliver so the lane stays drawn.
pub fn bar_percent(level: f64) -> f64 {
    (clamp_unit(level) * 100.0).max(3.0)
}

/// Adds one sample to a lane and drops the oldest past `LANE_BARS`.
pub fn push_sample(lane: &mut Vec<(u64, Levels)>, seq: u64, levels: Levels) {
    lane.push((seq, levels.clamped()));
    let excess = lane.len().saturating_sub(LANE_BARS);
    lane.drain(..excess);
}

/// Start and width of each stage, in percent, on a bar `scale` ms wide.
pub fn stage_spans(stages: [u64; 5], scale: u64) -> [(f64, f64); 5] {
    let scale = scale.max(1) as f64;
    let mut start = 0.0;
    let mut spans = [(0.0, 0.0); 5];
    for (span, ms) in spans.iter_mut().zip(stages) {
        let width = ms as f64 / scale * 100.0;
        *span = (start, width);
        start += width;
    }
    spans
}

/// The identity slot named by `agent.color`, when it is in range.
pub fn agent_tone(agent: &Agent) -> Option<u8> {
    agent.color.filter(|slot| (1..=6).contains(slot))
}

/// A checkable item's state: the host's `checked`, unless the viewer has toggled it.
pub fn checked_now(item: &SettingsItem, overrides: &BTreeMap<String, bool>) -> Option<bool> {
    item.checked
        .map(|base| overrides.get(&item.id).copied().unwrap_or(base))
}

/// Records the viewer flipping a checkable item, keyed by the item's `id` that
/// [`checked_now`] reads. A plain item is left alone.
pub fn toggle_checked(item: &SettingsItem, overrides: &mut BTreeMap<String, bool>) {
    if let Some(now) = checked_now(item, overrides) {
        overrides.insert(item.id.clone(), !now);
    }
}
