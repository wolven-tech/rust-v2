//! Data and pure logic of the call log waterfall: the call types, the run clock,
//! filtering, sorting and bar geometry. Nothing here touches the DOM, so the
//! functions are testable on the host.

use dioxus::prelude::*;
use rv2_affect::segmented_control::{SegmentCount, SegmentOption};

/// Span of the bar scale while a run is live, in run milliseconds.
const LIVE_WINDOW_MS: u64 = 60_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallKind {
    Llm,
    Tool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallStatus {
    Queued,
    Running,
    Done,
    Failed,
}

/// Leading spans of a call's bar, in run milliseconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CallPhases {
    pub queued: Option<u64>,
    /// Wait for the first token on an `llm` call.
    pub waiting: Option<u64>,
}

/// A request or response body. A string is shown as given; JSON is pretty-printed.
#[derive(Clone, Debug, PartialEq)]
pub enum Payload {
    Text(String),
    Json(serde_json::Value),
}

/// An earlier attempt of the same call.
#[derive(Clone, Debug, PartialEq)]
pub struct Retry {
    pub start: u64,
    pub duration: u64,
    pub code: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Agent {
    pub id: String,
    pub name: String,
    /// Without a colour the marker takes the next neutral identity colour, in list order.
    pub color: Option<String>,
}

#[derive(Clone, PartialEq)]
pub struct Call {
    pub id: String,
    /// The model name for an `llm` call, the full tool name for a `tool` call.
    pub name: String,
    pub detail: Option<String>,
    pub kind: CallKind,
    pub status: CallStatus,
    /// The `id` of an [`Agent`].
    pub agent: String,
    pub start: u64,
    /// `None` while the call still runs.
    pub end: Option<u64>,
    pub phases: CallPhases,
    pub tokens_in: Option<u64>,
    pub tokens_out: Option<u64>,
    pub bytes: Option<u64>,
    pub code: Option<String>,
    pub icon: Option<Element>,
    pub request: Option<Payload>,
    pub response: Option<Payload>,
    /// One human sentence, shown on the row's accessible label and in the details.
    pub error: Option<String>,
    /// Oldest first.
    pub retries: Vec<Retry>,
}

impl Call {
    /// A call with no phases, sizes, payloads, error or retries. Set the rest on the struct.
    pub fn new(
        id: &str,
        name: &str,
        kind: CallKind,
        status: CallStatus,
        agent: &str,
        start: u64,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            detail: None,
            kind,
            status,
            agent: agent.into(),
            start,
            end: None,
            phases: CallPhases::default(),
            tokens_in: None,
            tokens_out: None,
            bytes: None,
            code: None,
            icon: None,
            request: None,
            response: None,
            error: None,
            retries: Vec::new(),
        }
    }
}

/// The single-choice filter over the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    All,
    Llm,
    Tools,
    Errors,
    Retries,
}

impl Filter {
    pub const ALL: [Filter; 5] = [
        Filter::All,
        Filter::Llm,
        Filter::Tools,
        Filter::Errors,
        Filter::Retries,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Llm => "llm",
            Self::Tools => "tools",
            Self::Errors => "errors",
            Self::Retries => "retries",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Llm => "LLM",
            Self::Tools => "Tools",
            Self::Errors => "Errors",
            Self::Retries => "Retries",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|filter| filter.key() == key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortKey {
    Name,
    Size,
    Time,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDir {
    Asc,
    Desc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetailTab {
    Request,
    Response,
    Retries,
}

impl DetailTab {
    pub const ALL: [DetailTab; 3] = [DetailTab::Request, DetailTab::Response, DetailTab::Retries];

    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Request => "request",
            Self::Response => "response",
            Self::Retries => "retries",
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Request => "Request",
            Self::Response => "Response",
            Self::Retries => "Retries",
        }
    }
}

/// Sent when a row opens or its details close. `id` is the row concerned.
#[derive(Clone, PartialEq)]
pub struct OpenChange {
    pub id: String,
    pub open: bool,
    pub call: Option<Call>,
}

/// Which part of a bar a span shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Queued,
    Waiting,
    Active,
}

impl Phase {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Waiting => "waiting",
            Self::Active => "active",
        }
    }
}

/// A span of a bar, as percentages of the scale.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub phase: Phase,
    pub left: f64,
    pub width: f64,
}

/// Everything a bar draws, as percentages of the scale.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct BarView {
    pub segments: Vec<Segment>,
    pub fail_at: Option<f64>,
    pub retry_at: Vec<f64>,
    pub edge_at: Option<f64>,
}

pub fn is_active(call: &Call) -> bool {
    matches!(call.status, CallStatus::Queued | CallStatus::Running)
}

/// Where a call's bar stops on the run clock: its queued span for a queued call,
/// its end otherwise, and `now` while it has no end.
pub fn bar_end(call: &Call, now: u64) -> u64 {
    match call.status {
        CallStatus::Queued => call.start + call.phases.queued.unwrap_or(0),
        _ => call.end.unwrap_or(now).max(call.start),
    }
}

/// The latest point the list covers, on the run clock.
pub fn run_end(calls: &[Call], now: u64) -> u64 {
    calls.iter().map(|c| bar_end(c, now)).max().unwrap_or(0)
}

/// The latest recorded time, used as the component's own clock before a tick.
pub fn latest_time(calls: &[Call]) -> u64 {
    calls
        .iter()
        .map(|c| c.end.unwrap_or(c.start).max(c.start))
        .max()
        .unwrap_or(0)
}

/// Elapsed run time, `None` while queued.
pub fn elapsed_ms(call: &Call, now: u64) -> Option<u64> {
    (call.status != CallStatus::Queued).then(|| bar_end(call, now) - call.start)
}

pub fn elapsed_text(call: &Call, now: u64) -> String {
    elapsed_ms(call, now).map_or_else(|| "pending".to_string(), format_duration)
}

/// `"420 ms"`, `"1.2 s"` or `"m:ss"`.
pub fn format_duration(ms: u64) -> String {
    if ms < 1_000 {
        format!("{ms} ms")
    } else if ms < 60_000 {
        format!("{:.1} s", ms as f64 / 1_000.0)
    } else {
        format!("{}:{:02}", ms / 60_000, ms / 1_000 % 60)
    }
}

/// `1.2K`, `34M`, `5B`, `2TB`. Values under a thousand are shown as they are.
pub fn abbreviate(n: u64) -> String {
    const UNITS: [(f64, &str); 4] = [(1e12, "TB"), (1e9, "B"), (1e6, "M"), (1e3, "K")];
    for (divisor, suffix) in UNITS {
        let value = n as f64;
        if value >= divisor {
            let scaled = value / divisor;
            return if scaled < 10.0 {
                let text = format!("{scaled:.1}");
                format!("{}{suffix}", text.strip_suffix(".0").unwrap_or(&text))
            } else {
                format!("{scaled:.0}{suffix}")
            };
        }
    }
    n.to_string()
}

/// Tokens for an `llm` call, bytes for a `tool` call; `None` when neither is known.
pub fn size_value(call: &Call) -> Option<u64> {
    match call.kind {
        CallKind::Llm => match (call.tokens_in, call.tokens_out) {
            (None, None) => None,
            (tokens_in, tokens_out) => Some(tokens_in.unwrap_or(0) + tokens_out.unwrap_or(0)),
        },
        CallKind::Tool => call.bytes,
    }
}

pub fn size_text(call: &Call) -> String {
    size_value(call).map_or_else(|| "–".to_string(), abbreviate)
}

/// Tokens summed over the `llm` calls that report any; `None` when none does.
pub fn total_tokens<'a>(calls: impl Iterator<Item = &'a Call>) -> Option<u64> {
    calls
        .filter(|c| c.kind == CallKind::Llm)
        .filter_map(size_value)
        .reduce(|a, b| a + b)
}

pub fn failed_count(calls: &[Call]) -> usize {
    calls
        .iter()
        .filter(|c| c.status == CallStatus::Failed)
        .count()
}

pub fn matches_filter(call: &Call, filter: Filter) -> bool {
    match filter {
        Filter::All => true,
        Filter::Llm => call.kind == CallKind::Llm,
        Filter::Tools => call.kind == CallKind::Tool,
        Filter::Errors => call.status == CallStatus::Failed,
        Filter::Retries => !call.retries.is_empty(),
    }
}

/// `needle` is lower-case and already trimmed. Empty matches everything.
pub fn matches_search(call: &Call, agent_name: &str, needle: &str) -> bool {
    needle.is_empty()
        || [
            call.name.as_str(),
            call.detail.as_deref().unwrap_or(""),
            agent_name,
        ]
        .iter()
        .any(|text| text.to_lowercase().contains(needle))
}

/// Whether the call's bar reaches into `range`.
pub fn overlaps(call: &Call, now: u64, (from, to): (u64, u64)) -> bool {
    call.start <= to && bar_end(call, now) >= from
}

pub fn agent_name(agents: &[Agent], id: &str) -> String {
    agents
        .iter()
        .find(|agent| agent.id == id)
        .map_or_else(|| id.to_string(), |agent| agent.name.clone())
}

/// Indices into `calls` that the filter, search, range and sort leave visible.
/// Without a sort the run order is kept.
pub fn visible_order(
    calls: &[Call],
    agents: &[Agent],
    now: u64,
    filter: Filter,
    needle: &str,
    range: Option<(u64, u64)>,
    sort: Option<(SortKey, SortDir)>,
) -> Vec<usize> {
    let mut order: Vec<usize> = (0..calls.len())
        .filter(|&i| {
            let call = &calls[i];
            matches_filter(call, filter)
                && matches_search(call, &agent_name(agents, &call.agent), needle)
                && range.is_none_or(|r| overlaps(call, now, r))
        })
        .collect();
    if let Some((key, dir)) = sort {
        order.sort_by(|&a, &b| {
            let (x, y) = (&calls[a], &calls[b]);
            let ord = match key {
                SortKey::Name => x.name.to_lowercase().cmp(&y.name.to_lowercase()),
                SortKey::Size => size_value(x).cmp(&size_value(y)),
                SortKey::Time => elapsed_ms(x, now).cmp(&elapsed_ms(y, now)),
            };
            if dir == SortDir::Desc {
                ord.reverse()
            } else {
                ord
            }
        });
    }
    order
}

/// Click once for ascending, again for descending, a third time for run order.
pub fn next_sort(current: Option<(SortKey, SortDir)>, key: SortKey) -> Option<(SortKey, SortDir)> {
    match current {
        Some((k, SortDir::Asc)) if k == key => Some((key, SortDir::Desc)),
        Some((k, SortDir::Desc)) if k == key => None,
        _ => Some((key, SortDir::Asc)),
    }
}

/// The span of the bar scale: the selected range, else the run, else the last
/// minute of a live run.
pub fn scale_domain(calls: &[Call], now: u64, live: bool, range: Option<(u64, u64)>) -> (u64, u64) {
    if let Some((from, to)) = range {
        return (from, to.max(from + 1));
    }
    let end = run_end(calls, now).max(1);
    if live && end > LIVE_WINDOW_MS {
        (end - LIVE_WINDOW_MS, end)
    } else {
        (0, end)
    }
}

/// Bar geometry for one call on the scale `(from, to)`.
pub fn bar_view(call: &Call, now: u64, (from, to): (u64, u64)) -> BarView {
    let span = to.saturating_sub(from).max(1) as f64;
    let pct = |t: u64| (t.saturating_sub(from) as f64 / span * 100.0).clamp(0.0, 100.0);
    let end = bar_end(call, now);
    let queued_end = call.start + call.phases.queued.unwrap_or(0);
    let waiting_end = queued_end + call.phases.waiting.unwrap_or(0);
    let spans = [
        (Phase::Queued, call.start, queued_end),
        (Phase::Waiting, queued_end, waiting_end),
        (Phase::Active, waiting_end, end),
    ];
    let segments = spans
        .into_iter()
        .filter(|(phase, _, _)| *phase != Phase::Active || call.status != CallStatus::Queued)
        .filter_map(|(phase, a, b)| {
            let b = b.min(end);
            (b > a).then(|| {
                let left = pct(a);
                Segment {
                    phase,
                    left,
                    width: pct(b) - left,
                }
            })
        })
        .collect();
    BarView {
        segments,
        fail_at: (call.status == CallStatus::Failed).then(|| pct(end)),
        retry_at: call.retries.iter().map(|r| pct(r.start)).collect(),
        edge_at: (call.status == CallStatus::Running).then(|| pct(now)),
    }
}

/// The range after one arrow step on the overview. `dir` is `1` or `-1`. Plain
/// arrows move the range; with `shift` they resize its far end.
pub fn step_range(current: Option<(u64, u64)>, total: u64, dir: i64, shift: bool) -> (u64, u64) {
    let step = (total / 20).max(1);
    match current {
        Some((a, b)) if shift => {
            if dir > 0 {
                (a, (b + step).min(total))
            } else {
                (a, b.saturating_sub(step).max(a + 1))
            }
        }
        Some((a, b)) => {
            let width = b - a;
            let start = if dir > 0 {
                (a + step).min(total.saturating_sub(width))
            } else {
                a.saturating_sub(step)
            };
            (start, start + width)
        }
        None if dir > 0 => (0, step.min(total)),
        None => (total.saturating_sub(step), total),
    }
}

/// Run time under horizontal pixel `x` of a track `width` px wide.
pub fn x_to_ms(x: f64, width: f64, total: u64) -> u64 {
    if width <= 0.0 {
        return 0;
    }
    ((x / width).clamp(0.0, 1.0) * total as f64).round() as u64
}

pub fn ordered(a: u64, b: u64) -> (u64, u64) {
    (a.min(b), a.max(b))
}

pub fn row_label(call: &Call, agent: &str, now: u64) -> String {
    let mut parts = vec![call.name.clone()];
    if let Some(detail) = call.detail.as_deref().filter(|d| !d.is_empty()) {
        parts.push(detail.to_string());
    }
    parts.push(format!("{} by {agent}", kind_phrase(call.kind)));
    parts.push(match (call.status, &call.error) {
        (CallStatus::Failed, Some(error)) => format!("failed: {error}"),
        _ => status_word(call.status).to_string(),
    });
    parts.push(elapsed_text(call, now));
    parts.join(", ")
}

pub fn failed_announcement(count: usize) -> String {
    match count {
        0 => "No failed calls.".to_string(),
        1 => "1 call failed.".to_string(),
        n => format!("{n} calls failed."),
    }
}

pub(super) fn kind_phrase(kind: CallKind) -> &'static str {
    match kind {
        CallKind::Llm => "LLM call",
        CallKind::Tool => "tool call",
    }
}

pub(super) fn kind_key(kind: CallKind) -> &'static str {
    match kind {
        CallKind::Llm => "llm",
        CallKind::Tool => "tool",
    }
}

pub(super) fn status_word(status: CallStatus) -> &'static str {
    match status {
        CallStatus::Queued => "queued",
        CallStatus::Running => "running",
        CallStatus::Done => "done",
        CallStatus::Failed => "failed",
    }
}

pub(super) fn status_glyph(status: CallStatus) -> &'static str {
    match status {
        CallStatus::Queued => "○",
        CallStatus::Running => "●",
        CallStatus::Done => "✓",
        CallStatus::Failed => "✕",
    }
}

pub(super) fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("{n} {one}")
    } else {
        format!("{n} {many}")
    }
}

pub(super) fn sort_attr(sort: Option<(SortKey, SortDir)>, key: SortKey) -> &'static str {
    match sort {
        Some((k, SortDir::Asc)) if k == key => "ascending",
        Some((k, SortDir::Desc)) if k == key => "descending",
        _ => "none",
    }
}

pub(super) fn sort_glyph(sort: Option<(SortKey, SortDir)>, key: SortKey) -> &'static str {
    match sort_attr(sort, key) {
        "ascending" => "↑",
        "descending" => "↓",
        _ => "",
    }
}

/// The identity colour of an agent's marker: its own colour, else the next
/// neutral identity colour in list order.
pub(super) fn agent_style(agents: &[Agent], id: &str) -> String {
    match agents.iter().position(|agent| agent.id == id) {
        Some(i) => match agents[i].color.as_deref() {
            Some(color) => format!("--kit-cw-agent: {color}"),
            None => format!("--kit-cw-agent: var(--kit-id-{})", i % 6 + 1),
        },
        None => "--kit-cw-agent: var(--kit-id-6)".to_string(),
    }
}

pub(super) fn filter_options(calls: &[Call]) -> Vec<SegmentOption> {
    Filter::ALL
        .into_iter()
        .map(|filter| {
            let count = calls.iter().filter(|c| matches_filter(c, filter)).count();
            let text = filter.label();
            SegmentOption {
                value: filter.key().to_string(),
                label: Some(rsx! { "{text}" }),
                count: Some(SegmentCount::Number(count as f64)),
                ..Default::default()
            }
        })
        .collect()
}

pub(super) fn tab_dom(base: &str, tab: DetailTab) -> String {
    format!("{base}-tab-{}", tab.key())
}

pub(super) fn payload_text(payload: &Payload) -> String {
    match payload {
        Payload::Text(text) => text.clone(),
        Payload::Json(value) => serde_json::to_string_pretty(value).unwrap_or_default(),
    }
}

pub(super) fn attempt_text(index: usize, retry: &Retry) -> String {
    let mut text = format!(
        "Attempt {}: started {}, ran {}",
        index + 1,
        format_duration(retry.start),
        format_duration(retry.duration)
    );
    if let Some(code) = &retry.code {
        text.push_str(&format!(", code {code}"));
    }
    if let Some(error) = &retry.error {
        text.push_str(&format!(": {error}"));
    }
    text
}
