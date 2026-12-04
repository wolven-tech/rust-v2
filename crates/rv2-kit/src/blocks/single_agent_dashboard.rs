//! Single agent dashboard: one agent's page on one screen, as six cards in a fixed reading order.
//! Row one is tool calls and time split, row two token budget and latency range, row three run
//! transit and run window. Each card answers one question and keeps its own keyboard behaviour.
//!
//! Design choice: a card that is not supplied is removed and the rest keep their order; a lone
//! card spans both columns.
//! Design choice: the layout follows the block's own container width (a container query), so a
//! narrow side panel stacks to one column as well as a narrow window does.
//! Design choice: one host `clock_ms` drives every elapsed, remaining and "starts in" figure. The
//! block schedules no timer; the host re-renders with a new clock.
//! Design choice: `eta_ms` is the remaining time at `started_at_ms`. It counts down with
//! `clock_ms`, so the ETA moves with the host's clock.
//! Design choice: `over_count` is computed here from `runs` and `limit`; `average` is the host's.
//! Design choice: the run window labels its ruler through `format_clock`. Epoch milliseconds carry
//! no time zone, so the default prints UTC; a host passes its own formatter.
//! Design choice: the movable run is the running one when present, else the next run. Only that
//! run takes arrow keys and pointer drags, and only when `on_move` is supplied.
//! Design choice: a headline figure rolls to its new value over `ROLL_STEPS` frames, as the
//! metric board does; reduced motion sets it at once.
//! Browser checks: at desktop width two columns in the fixed order; arrow keys step the tool grid,
//! time bars, token runs and latency hours, Escape releases each; Open on one card leaves the rest
//! untouched; the run window drags and snaps to 15 minutes and calls `on_move` once on release;
//! narrow container stacks to one column; dark theme through the kit tokens.
//! Not implemented: moving a run to a time outside the displayed span; the host sets the span.
//! The tool grid's tooltip is positioned over the grid, not clipped to the card's own scroll area.

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, next_id};

const CSS: Asset = asset!("/assets/single-agent-dashboard.css");

const MINUTE_MS: u64 = 60_000;
const HOUR_MS: u64 = 60 * MINUTE_MS;
/// Keyboard step, pointer snap and ruler grid for a movable run.
pub const RUN_STEP_MS: u64 = 15 * MINUTE_MS;
/// Latency chart geometry, in SVG user units.
const LAT_W: f64 = 300.0;
const LAT_H: f64 = 120.0;

/// One tool on the tool-activity grid. A card shows at most five.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolDef {
    pub id: String,
    pub label: String,
}

/// Tool calls per day over a window, broken out by tool.
#[derive(Clone, PartialEq)]
pub struct ToolActivity {
    pub days: Vec<String>,
    pub tools: Vec<ToolDef>,
    /// `counts[day][tool]`, in the order of `days` and `tools`.
    pub counts: Vec<Vec<u32>>,
    pub today_total: u64,
    pub window_total: u64,
    pub window_label: String,
    pub open_href: Option<String>,
    pub on_open: Option<EventHandler<()>>,
}

/// The state a slice of the agent's time was spent in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeRole {
    Working,
    Tool,
    Waiting,
    Idle,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimeState {
    pub id: String,
    pub label: String,
    pub role: TimeRole,
}

/// A state's total over the window, with its fraction of the window total.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateTotal {
    pub ms: u64,
    pub share: f64,
}

/// Per-day time in four states, with totals for the window.
#[derive(Clone, PartialEq)]
pub struct TimeSplit {
    pub days: Vec<String>,
    pub states: Vec<TimeState>,
    /// `durations[day][state]` in milliseconds, in the order of `days` and `states`.
    pub durations: Vec<Vec<u64>>,
    /// One per state, in the order of `states`.
    pub totals: Vec<StateTotal>,
    pub total: u64,
    pub on_open: Option<EventHandler<()>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TokenRun {
    pub id: String,
    pub tokens: u64,
    pub model_id: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelOption {
    pub id: String,
    pub label: String,
}

/// Tokens per run, each tagged with its model, against a single limit.
#[derive(Clone, PartialEq)]
pub struct TokenBudget {
    pub runs: Vec<TokenRun>,
    pub limit: u64,
    pub average: u64,
    pub models: Vec<ModelOption>,
    pub on_open: Option<EventHandler<()>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HourLatency {
    pub label: String,
    pub median_s: f64,
    pub low_s: f64,
    pub high_s: f64,
}

/// Response time per hour, with the current value and the stable range.
#[derive(Clone, PartialEq)]
pub struct LatencyRange {
    pub hours: Vec<HourLatency>,
    pub current_s: f64,
    pub stable_low_s: f64,
    pub stable_high_s: f64,
    pub on_open: Option<EventHandler<()>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Endpoint {
    pub name: String,
    pub system: String,
    pub site: Option<String>,
}

/// The job in flight. `progress` is 0 to 1, or absent when unknown.
#[derive(Clone, PartialEq)]
pub struct RunTransit {
    pub from: Endpoint,
    pub to: Endpoint,
    pub job_label: String,
    pub progress: Option<f64>,
    pub eta_ms: Option<u64>,
    pub started_at_ms: u64,
    pub on_open: Option<EventHandler<()>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interval {
    pub start_ms: u64,
    pub end_ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScheduledRun {
    pub job_label: String,
    pub starts_at_ms: u64,
    pub duration_ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunningRun {
    pub job_label: String,
    pub starts_at_ms: u64,
    pub duration_ms: u64,
    pub started_at_ms: u64,
}

/// The permitted running window on a ruler, the next run and the run in flight.
#[derive(Clone, PartialEq)]
pub struct RunWindow {
    /// Start and end of the displayed span, in epoch milliseconds.
    pub day_span: (u64, u64),
    pub allowed: Vec<Interval>,
    pub next_run: Option<ScheduledRun>,
    pub running_now: Option<RunningRun>,
    pub on_move: Option<EventHandler<u64>>,
    pub on_open: Option<EventHandler<()>>,
}

/// A keyboard step along a row of points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Forward,
    Back,
    First,
    Last,
    Release,
}

/// The point after `step` on a row of `len` points; `None` releases the point.
pub fn step_point(current: Option<usize>, step: Step, len: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;
    match step {
        Step::Release => None,
        Step::First => Some(0),
        Step::Last => Some(last),
        Step::Forward => Some(current.map_or(0, |i| (i + 1).min(last))),
        Step::Back => Some(current.map_or(last, |i| i.saturating_sub(1).min(last))),
    }
}

/// The step an arrow, Home, End or Escape key asks for.
pub fn key_step(key: &Key) -> Option<Step> {
    match key {
        Key::ArrowRight | Key::ArrowDown => Some(Step::Forward),
        Key::ArrowLeft | Key::ArrowUp => Some(Step::Back),
        Key::Home => Some(Step::First),
        Key::End => Some(Step::Last),
        Key::Escape => Some(Step::Release),
        _ => None,
    }
}

/// Tokens as `950`, `250k` or `1.2M`.
pub fn format_tokens(tokens: u64) -> String {
    if tokens >= 1_000_000 {
        format!("{:.1}M", tokens as f64 / 1_000_000.0)
    } else if tokens >= 1_000 && tokens.is_multiple_of(1_000) {
        format!("{}k", tokens / 1_000)
    } else if tokens >= 1_000 {
        format!("{:.1}k", tokens as f64 / 1_000.0)
    } else {
        tokens.to_string()
    }
}

/// A count with thousands separators: `1,800`.
pub fn format_count(n: u64) -> String {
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

/// A duration as `45 s`, `13 min` or `2 h 5 min`.
pub fn format_duration_ms(ms: u64) -> String {
    if ms < MINUTE_MS {
        return format!("{} s", ms / 1_000);
    }
    let minutes = ms / MINUTE_MS;
    if minutes < 60 {
        return format!("{minutes} min");
    }
    let (hours, rest) = (minutes / 60, minutes % 60);
    if rest == 0 {
        format!("{hours} h")
    } else {
        format!("{hours} h {rest} min")
    }
}

/// `Starts in 17 min` before the start, `Due now` at or after it.
pub fn starts_in(starts_at_ms: u64, clock_ms: u64) -> String {
    if starts_at_ms > clock_ms {
        format!("Starts in {}", format_duration_ms(starts_at_ms - clock_ms))
    } else {
        "Due now".to_string()
    }
}

/// UTC `HH:MM` for an epoch-millisecond instant; the default `format_clock`.
pub fn utc_clock(ms: u64) -> String {
    let minute = (ms / MINUTE_MS) % 1_440;
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// Runs whose tokens are above the limit.
pub fn over_limit_count(runs: &[TokenRun], limit: u64) -> usize {
    runs.iter().filter(|run| run.tokens > limit).count()
}

/// Time left on a transit: `eta_ms` counted down from `started_at_ms` by `clock_ms`.
pub fn eta_remaining_ms(eta_ms: Option<u64>, started_at_ms: u64, clock_ms: u64) -> Option<u64> {
    eta_ms.map(|eta| eta.saturating_sub(clock_ms.saturating_sub(started_at_ms)))
}

/// Progress clamped to 0 to 1; unknown or non-finite progress is the track start.
pub fn progress_fraction(progress: Option<f64>) -> f64 {
    progress
        .filter(|p| p.is_finite())
        .map_or(0.0, |p| p.clamp(0.0, 1.0))
}

/// Where `ms` sits on the span, as a percentage clamped to the span.
pub fn span_pct(ms: u64, span: (u64, u64)) -> f64 {
    let (start, end) = span;
    if end <= start {
        return 0.0;
    }
    (ms.clamp(start, end) - start) as f64 / (end - start) as f64 * 100.0
}

/// Every whole hour inside the span, in order.
pub fn hour_ticks(span: (u64, u64)) -> Vec<u64> {
    let first = span.0.div_ceil(HOUR_MS) * HOUR_MS;
    (0..)
        .map(|i| first + i * HOUR_MS)
        .take_while(|t| *t <= span.1)
        .collect()
}

/// `ms` rounded to the nearest multiple of `step`.
pub fn snap_ms(ms: u64, step: u64) -> u64 {
    (ms + step / 2) / step * step
}

/// `start` when a run of `duration_ms` lies wholly inside one allowed interval.
pub fn fit_start(start: u64, duration_ms: u64, allowed: &[Interval]) -> Option<u64> {
    let end = start.checked_add(duration_ms)?;
    allowed
        .iter()
        .any(|iv| iv.start_ms <= start && end <= iv.end_ms)
        .then_some(start)
}

/// The run's start one `RUN_STEP_MS` forward or back, when it still fits.
pub fn shift_start(
    start: u64,
    duration_ms: u64,
    allowed: &[Interval],
    forward: bool,
) -> Option<u64> {
    let next = if forward {
        start.checked_add(RUN_STEP_MS)?
    } else {
        start.checked_sub(RUN_STEP_MS)?
    };
    fit_start(next, duration_ms, allowed)
}

/// Day indices labelled under a grid: first, middle and last.
fn reference_indices(len: usize) -> Vec<usize> {
    if len == 0 {
        return Vec::new();
    }
    let mut refs = vec![0, len / 2, len - 1];
    refs.dedup();
    refs
}

/// Column height for one count, from 0 for none to full at the peak.
fn dot_scale(count: u32, peak: u32) -> f64 {
    if count == 0 {
        0.0
    } else {
        0.3 + 0.7 * f64::from(count) / f64::from(peak.max(1))
    }
}

fn role_name(role: TimeRole) -> &'static str {
    match role {
        TimeRole::Working => "working",
        TimeRole::Tool => "tool",
        TimeRole::Waiting => "waiting",
        TimeRole::Idle => "idle",
    }
}

fn count_figure(v: f64) -> String {
    format_count(v.max(0.0).round() as u64)
}

fn tokens_figure(v: f64) -> String {
    format_tokens(v.max(0.0).round() as u64)
}

fn duration_figure(v: f64) -> String {
    format_duration_ms(v.max(0.0).round() as u64)
}

fn seconds_figure(v: f64) -> String {
    format!("{v:.1} s")
}

fn endpoint_line(end: &Endpoint) -> String {
    match &end.site {
        Some(site) => format!("{} · {site}", end.system),
        None => end.system.clone(),
    }
}

fn day_line(data: &ToolActivity, day: usize) -> String {
    let parts: Vec<String> = data
        .tools
        .iter()
        .enumerate()
        .map(|(t, tool)| {
            let count = data.counts.get(day).and_then(|row| row.get(t)).copied();
            format!("{} {}", tool.label, count.unwrap_or(0))
        })
        .collect();
    let name = data.days.get(day).map_or("", String::as_str);
    format!("{name}: {}", parts.join(", "))
}

fn window_summary(data: &ToolActivity) -> String {
    let today = count_figure(data.today_total as f64);
    let window = count_figure(data.window_total as f64);
    format!(
        "Window total {window} calls over {}, {today} today",
        data.window_label
    )
}

fn axis_text(days: &[String], refs: &[usize], day: usize) -> String {
    if refs.contains(&day) {
        days.get(day).cloned().unwrap_or_default()
    } else {
        String::new()
    }
}

fn split_line(data: &TimeSplit, day: usize) -> String {
    let parts: Vec<String> = data
        .states
        .iter()
        .enumerate()
        .map(|(s, state)| {
            let ms = data.durations.get(day).and_then(|row| row.get(s)).copied();
            format!(
                "{} {}",
                state.label,
                duration_figure(ms.unwrap_or(0) as f64)
            )
        })
        .collect();
    let name = data.days.get(day).map_or("", String::as_str);
    format!("{name}: {}", parts.join(", "))
}

fn run_line(data: &TokenBudget, index: usize) -> String {
    let Some(run) = data.runs.get(index) else {
        return String::new();
    };
    let model = data
        .models
        .iter()
        .find(|m| m.id == run.model_id)
        .map_or(run.model_id.as_str(), |m| m.label.as_str());
    let limit = if run.tokens > data.limit {
        "over the limit"
    } else {
        "under the limit"
    };
    format!(
        "Run {}, {model}: {} tokens, {limit}",
        index + 1,
        format_tokens(run.tokens)
    )
}

fn hour_line(hour: &HourLatency) -> String {
    format!(
        "{}: median {:.1} s, band {:.1} to {:.1} s",
        hour.label, hour.median_s, hour.low_s, hour.high_s
    )
}

mod cards;

use cards::{LatencyCard, TimeCard, TokenCard, ToolCard, TransitCard, WindowCard};

/// The single-agent dashboard: one agent's page with six cards. Each card is optional; the
/// block is a grid of whichever cards are supplied, in the fixed reading order.
#[component]
pub fn SingleAgentDashboard(
    #[props(default)] heading: Option<String>,
    #[props(default)] subheading: Option<String>,
    #[props(default)] tool_activity: Option<ToolActivity>,
    #[props(default)] time_split: Option<TimeSplit>,
    #[props(default)] token_budget: Option<TokenBudget>,
    #[props(default)] latency_range: Option<LatencyRange>,
    #[props(default)] run_transit: Option<RunTransit>,
    #[props(default)] run_window: Option<RunWindow>,
    #[props(default)] clock_ms: u64,
    #[props(default = utc_clock as fn(u64) -> String)] format_clock: fn(u64) -> String,
    #[props(default, into)] class_name: String,
) -> Element {
    let uid = use_signal(|| format!("kit-sad-{}", next_id()));
    let supplied = [
        tool_activity.is_some(),
        time_split.is_some(),
        token_budget.is_some(),
        latency_range.is_some(),
        run_transit.is_some(),
        run_window.is_some(),
    ]
    .iter()
    .filter(|present| **present)
    .count();
    let labelled = heading.is_some().then(|| format!("{}-title", uid()));
    let root = class_list("kit-sad", &class_name);
    let cards = supplied.to_string();
    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class: "{root}",
            "data-cards": "{cards}",
            "aria-labelledby": labelled.clone(),
            "aria-label": labelled.is_none().then_some("Agent overview"),
            if heading.is_some() || subheading.is_some() {
                header { class: "kit-sad__head",
                    if let Some(title) = heading.clone() {
                        h2 { id: "{uid()}-title", class: "kit-sad__title", "{title}" }
                    }
                    if let Some(sub) = subheading.clone() {
                        p { class: "kit-sad__sub", "{sub}" }
                    }
                }
            }
            div { class: "kit-sad__grid",
                if let Some(data) = tool_activity.clone() {
                    ToolCard { data }
                }
                if let Some(data) = time_split.clone() {
                    TimeCard { data }
                }
                if let Some(data) = token_budget.clone() {
                    TokenCard { data }
                }
                if let Some(data) = latency_range.clone() {
                    LatencyCard { data }
                }
                if let Some(data) = run_transit.clone() {
                    TransitCard { data, clock_ms }
                }
                if let Some(data) = run_window.clone() {
                    WindowCard { data, clock_ms, format_clock }
                }
            }
        }
    }
}
