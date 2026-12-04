//! Step loop row: one run through a fixed sequence of steps. Every return from a later
//! step to an earlier one is drawn as an arc beneath the row, and the artifacts each
//! step produced are tiled below the arcs.
//!
//! Design choice: a loop is drawn only when both of its steps exist and it runs back or
//! stays on its step. Any other loop is dropped from the arcs, the bubbles and the return
//! counts, with no error. A repeated step key keeps its first occurrence.
//! Design choice: the header iteration defaults to 1 plus the routes that fired (count
//! above zero). The spec's demo reads 3 under that rule; a sum of counts would read 4.
//! Design choice: layout is measured. Below 480px the steps stack and the arcs run down
//! the trailing gutter. Above it the gaps narrow to 8px before the whole row scales.
//! Design choice: the open card is a dialog over a scrim. It takes focus on open and
//! returns focus to its trigger on close.
//! Not implemented: the scale-down uses CSS `zoom` and is not checked against the
//! browser's measured row. Stacked arcs carry no spark.
//! Browser checks: Left and Right move between steps, Up and Down only when stacked,
//! Home and End go to the ends; Enter and Space open a card and Escape closes it; a
//! count bubble lights its two steps and fades the rest; a zero count is dashed with no
//! spark; reduced motion shows final states; the row scales instead of scrolling between
//! 480px and its minimum band; phone width has no sideways scroll.

use dioxus::prelude::*;

mod view;
pub use view::*;

/// Measured widths below this stack the steps vertically.
pub const STACK_BELOW_PX: f64 = 480.0;
/// The narrowest a card may get before the whole row scales down.
pub const BAND_MIN_PX: f64 = 136.0;
/// Widest gap between neighbouring cards, and the narrowest before the row scales.
pub const GAP_MAX_PX: f64 = 22.0;
pub const GAP_MIN_PX: f64 = 8.0;

/// Depth of the first arc, plus the extra depth each later arc adds.
const DEPTH_BASE_PX: u32 = 14;
const DEPTH_STEP_PX: u32 = 12;
/// Distance from the row to the arcs, and half the width of a count bubble.
const ARC_TOP_PX: u32 = 6;
const BUBBLE_HALF_PX: u32 = 12;
/// Inset of a self-loop's arc: a route to the same step draws a short bracket.
const SELF_LOOP_PAD_PX: u32 = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum StepStatus {
    #[default]
    Queued,
    Running,
    Done,
    Failed,
}

impl StepStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::Running => "Running",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }

    fn glyph(self) -> &'static str {
        match self {
            Self::Queued => "○",
            Self::Running => "◌",
            Self::Done => "✓",
            Self::Failed => "✕",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct AgentRef {
    pub agent_key: Option<String>,
    pub name: Option<String>,
    /// Any CSS colour. Left unset, the step gets one of the identity registers.
    pub color: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct ModelRef {
    pub name: String,
    /// Image URL of the model's mark. Without one the mark is the name's initial.
    pub logo: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolRef {
    pub name: String,
    pub logo: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub step_key: String,
    pub label: String,
    pub status: StepStatus,
    pub agent: AgentRef,
    pub model: ModelRef,
    pub summary: String,
    pub tokens: Option<u64>,
    pub elapsed_ms: Option<u64>,
    /// 0 to 1, read only while running. Absent while running sweeps instead.
    pub progress: Option<f64>,
    pub tools: Vec<ToolRef>,
}

impl Step {
    pub fn new(step_key: &str, label: &str, status: StepStatus) -> Self {
        Self {
            step_key: step_key.into(),
            label: label.into(),
            status,
            agent: AgentRef::default(),
            model: ModelRef::default(),
            summary: String::new(),
            tokens: None,
            elapsed_ms: None,
            progress: None,
            tools: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Loop {
    pub loop_key: Option<String>,
    pub from_step: String,
    pub to_step: String,
    pub count: u32,
    pub label: Option<String>,
    pub reasons: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactKind {
    Screenshot,
    Log,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Artifact {
    pub artifact_key: String,
    pub title: String,
    pub kind: ArtifactKind,
    pub step_key: Option<String>,
    pub status: Option<String>,
    /// Picture for a screenshot.
    pub source: Option<String>,
    /// First lines of a log.
    pub lines: Vec<String>,
    pub meta: Option<String>,
    /// Image URL of the mark showing where the artifact came from.
    pub source_logo: Option<String>,
}

/// What `on_select` reports when a card opens.
#[derive(Clone, Debug, PartialEq)]
pub enum Selection {
    Step(Step),
    Loop(Loop),
    Artifact(Artifact),
}

/// A loop the row draws, with its endpoints as indices into the step list.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnLoop {
    pub key: String,
    pub from: usize,
    pub to: usize,
    pub source: Loop,
}

/// What a pointer rests on. Keyboard focus does not change the emphasis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Step(usize),
    Loop(usize),
}

/// Which items stay lit for a focus, index by index.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Lit {
    pub steps: Vec<bool>,
    pub loops: Vec<bool>,
    pub artifacts: Vec<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RowLayout {
    Stacked,
    Row { gap_px: f64, scale: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Open {
    Step(usize),
    Loop(usize),
    Artifact(usize),
}

fn trigger_id(root: &str, open: &Open) -> String {
    match open {
        Open::Step(index) => format!("{root}-step-{index}"),
        Open::Loop(index) => format!("{root}-loop-{index}"),
        Open::Artifact(index) => format!("{root}-tile-{index}"),
    }
}

/// Steps with the first occurrence of each key; later repeats are ignored.
fn dedupe_steps(steps: &[Step]) -> Vec<Step> {
    let mut seen: Vec<&str> = Vec::new();
    steps
        .iter()
        .filter(|step| {
            if seen.contains(&step.step_key.as_str()) {
                false
            } else {
                seen.push(step.step_key.as_str());
                true
            }
        })
        .cloned()
        .collect()
}

/// Identity of a loop: its key when given, else its endpoints.
pub fn loop_key(routine: &Loop) -> String {
    routine
        .loop_key
        .clone()
        .unwrap_or_else(|| format!("{}>{}", routine.from_step, routine.to_step))
}

/// The loops the row draws, in input order. A loop naming a missing step, a forward
/// route (its target after its origin) is dropped without an error.
pub fn drawn_loops(steps: &[Step], loops: &[Loop]) -> Vec<DrawnLoop> {
    let position = |key: &str| steps.iter().position(|step| step.step_key == key);
    loops
        .iter()
        .filter_map(|routine| {
            let from = position(&routine.from_step)?;
            let to = position(&routine.to_step)?;
            (to <= from).then(|| DrawnLoop {
                key: loop_key(routine),
                from,
                to,
                source: routine.clone(),
            })
        })
        .collect()
}

/// Times a return happened into `step_key`, over the loops that are drawn.
pub fn returns_to(drawn: &[DrawnLoop], step_key: &str) -> u32 {
    drawn
        .iter()
        .filter(|routine| routine.source.to_step == step_key)
        .map(|routine| routine.source.count)
        .sum()
}

/// Header iteration when the host gives none: 1 plus the routes that have fired.
pub fn default_iteration(drawn: &[DrawnLoop]) -> u32 {
    1 + drawn
        .iter()
        .filter(|routine| routine.source.count > 0)
        .count() as u32
}

/// `n times`, with the singular for one.
pub fn times(count: u32) -> String {
    if count == 1 {
        "1 time".to_string()
    } else {
        format!("{count} times")
    }
}

/// The card's returns figure: `Not yet` when the step was never returned to.
pub fn returns_fact(count: u32) -> String {
    if count == 0 {
        "Not yet".to_string()
    } else {
        times(count)
    }
}

/// The run state as a status word, which the header shows and the polite region announces.
pub fn run_word(steps: &[Step]) -> String {
    if steps.is_empty() {
        return "No steps".to_string();
    }
    if let Some(step) = steps.iter().find(|s| s.status == StepStatus::Running) {
        return format!("Running · {}", step.label);
    }
    if steps.iter().any(|s| s.status == StepStatus::Failed) {
        return "Failed".to_string();
    }
    if steps.iter().all(|s| s.status == StepStatus::Done) {
        return "Done".to_string();
    }
    "Queued".to_string()
}

pub fn run_state_key(steps: &[Step]) -> &'static str {
    if steps.is_empty() {
        "empty"
    } else if steps.iter().any(|s| s.status == StepStatus::Running) {
        "running"
    } else if steps.iter().any(|s| s.status == StepStatus::Failed) {
        "failed"
    } else if steps.iter().all(|s| s.status == StepStatus::Done) {
        "done"
    } else {
        "queued"
    }
}

/// `12s` below a minute, then `2m 05s`.
pub fn default_duration(ms: u64) -> String {
    let total = ms / 1000;
    if total < 60 {
        format!("{total}s")
    } else {
        format!("{}m {:02}s", total / 60, total % 60)
    }
}

/// Short token figure: `950`, `4.8K`, `48K`, `1.2M`.
pub fn format_tokens(tokens: u64) -> String {
    fn short(value: f64) -> String {
        let rounded = (value * 10.0).round() / 10.0;
        if rounded.fract() == 0.0 {
            format!("{rounded:.0}")
        } else {
            format!("{rounded:.1}")
        }
    }
    if tokens < 1_000 {
        tokens.to_string()
    } else if tokens < 1_000_000 {
        format!("{}K", short(tokens as f64 / 1_000.0))
    } else {
        format!("{}M", short(tokens as f64 / 1_000_000.0))
    }
}

/// Progress as a fraction of the bar, or `None` for an indeterminate sweep.
pub fn progress_fraction(progress: Option<f64>) -> Option<f64> {
    progress
        .filter(|value| value.is_finite())
        .map(|value| value.clamp(0.0, 1.0))
}

/// Gap and scale for a measured row width. Gaps narrow first; the row scales only when
/// the cards would fall below their minimum band with the gaps at their narrowest.
pub fn row_layout(width: Option<f64>, step_count: usize) -> RowLayout {
    let Some(width) = width else {
        return RowLayout::Row {
            gap_px: GAP_MAX_PX,
            scale: 1.0,
        };
    };
    if width < STACK_BELOW_PX {
        return RowLayout::Stacked;
    }
    let cards = step_count.max(1) as f64;
    let gaps = (cards - 1.0).max(1.0);
    let gap_px = ((width - cards * BAND_MIN_PX) / gaps).clamp(GAP_MIN_PX, GAP_MAX_PX);
    let needed = cards * BAND_MIN_PX + (cards - 1.0) * gap_px;
    RowLayout::Row {
        gap_px,
        scale: (width / needed).min(1.0),
    }
}

/// Next focused step for an arrow, Home or End key, or `None` for other keys. Up and
/// Down move only when the row is stacked.
pub fn move_step(len: usize, current: usize, key: &str, stacked: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let last = len - 1;
    match key {
        "ArrowLeft" => Some(current.saturating_sub(1)),
        "ArrowRight" => Some((current + 1).min(last)),
        "ArrowUp" if stacked => Some(current.saturating_sub(1)),
        "ArrowDown" if stacked => Some((current + 1).min(last)),
        "Home" => Some(0),
        "End" => Some(last),
        _ => None,
    }
}

/// The route line of a step: every drawn loop it starts or ends.
pub fn step_routes(steps: &[Step], drawn: &[DrawnLoop], index: usize) -> Option<String> {
    let parts: Vec<String> = drawn
        .iter()
        .filter_map(|routine| {
            let (from, to) = (steps.get(routine.from)?, steps.get(routine.to)?);
            if routine.from == index || routine.to == index {
                Some(format!("{} → {}", from.label, to.label))
            } else {
                None
            }
        })
        .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// Accessible name of a loop: its trigger and route, then the count.
pub fn loop_name(routine: &Loop, from_label: &str, to_label: &str) -> String {
    let route = format!("{from_label} back to {to_label}, {}", times(routine.count));
    match routine.label.as_deref().filter(|label| !label.is_empty()) {
        Some(label) => format!("{label}: {route}"),
        None => route,
    }
}

/// Accessible name of a step: label, position, status word, model, summary, time,
/// tokens and returns, in that order.
pub fn step_name(
    step: &Step,
    position: usize,
    total: usize,
    elapsed: &str,
    tokens: &str,
    returns: u32,
) -> String {
    let mut parts = vec![
        step.label.clone(),
        format!("step {position} of {total}"),
        step.status.word().to_string(),
    ];
    if !step.model.name.is_empty() {
        parts.push(step.model.name.clone());
    }
    let summary = step_summary(step);
    if !summary.is_empty() {
        parts.push(summary);
    }
    if !elapsed.is_empty() {
        parts.push(format!("elapsed {elapsed}"));
    }
    if !tokens.is_empty() {
        parts.push(format!("{tokens} tokens"));
    }
    parts.push(match returns {
        0 => "not returned to".to_string(),
        n => format!("returned to {}", times(n)),
    });
    parts.join(", ")
}

/// The summary a step shows: its own line, or the wait line while queued.
pub fn step_summary(step: &Step) -> String {
    if !step.summary.trim().is_empty() {
        step.summary.clone()
    } else if step.status == StepStatus::Queued {
        "Waiting for its turn".to_string()
    } else {
        String::new()
    }
}

/// Stable identity colour for a step that has no chosen one: an identity register,
/// picked by a hash of its key so the same step keeps its colour.
pub fn agent_color(agent: &AgentRef, step_key: &str) -> String {
    match &agent.color {
        Some(color) => color.clone(),
        None => {
            let hash = step_key.bytes().fold(0usize, |h, b| {
                h.wrapping_mul(31).wrapping_add(usize::from(b))
            });
            format!("var(--kit-id-{})", hash % 6 + 1)
        }
    }
}

/// Lit items for a pointer focus. A step lights every step and its own loops and
/// artifacts; a loop lights its two steps and only itself.
pub fn lit_for(steps: &[Step], drawn: &[DrawnLoop], artifacts: &[Artifact], focus: Focus) -> Lit {
    let mut lit = Lit {
        steps: vec![false; steps.len()],
        loops: vec![false; drawn.len()],
        artifacts: vec![false; artifacts.len()],
    };
    match focus {
        Focus::Step(index) => {
            lit.steps.iter_mut().for_each(|on| *on = true);
            let key = steps.get(index).map(|step| step.step_key.as_str());
            for (k, routine) in drawn.iter().enumerate() {
                if routine.from == index || routine.to == index {
                    light(&mut lit.loops, k);
                }
            }
            for (a, artifact) in artifacts.iter().enumerate() {
                if key.is_some() && artifact.step_key.as_deref() == key {
                    light(&mut lit.artifacts, a);
                }
            }
        }
        Focus::Loop(k) => {
            if let Some(routine) = drawn.get(k) {
                light(&mut lit.steps, routine.from);
                light(&mut lit.steps, routine.to);
                light(&mut lit.loops, k);
            }
        }
    }
    lit
}

fn light(flags: &mut [bool], index: usize) {
    if let Some(flag) = flags.get_mut(index) {
        *flag = true;
    }
}

fn fmt_ms(format: Option<Callback<u64, String>>, ms: u64) -> String {
    match format {
        Some(format) => format.call(ms),
        None => default_duration(ms),
    }
}

/// Everything a card shows, resolved to text.
#[derive(Clone, Debug, PartialEq)]
struct CardContent {
    kicker: String,
    heading: String,
    route: Option<String>,
    body: Vec<String>,
    facts: Vec<(String, String)>,
    tools: Vec<ToolRef>,
    image: Option<String>,
    lines: Vec<String>,
}

fn card_content(
    target: Open,
    steps: &[Step],
    drawn: &[DrawnLoop],
    artifacts: &[Artifact],
    format: Option<Callback<u64, String>>,
) -> Option<CardContent> {
    match target {
        Open::Step(index) => {
            let step = steps.get(index)?;
            let returns = returns_to(drawn, &step.step_key);
            let elapsed = match (step.status, step.elapsed_ms) {
                (StepStatus::Queued, _) | (_, None) => "–".to_string(),
                (_, Some(ms)) => fmt_ms(format, ms),
            };
            let tokens = match (step.status, step.tokens) {
                (StepStatus::Queued, _) | (_, None) => "–".to_string(),
                (_, Some(n)) => format_tokens(n),
            };
            let who = [
                step.agent.name.clone().unwrap_or_default(),
                step.model.name.clone(),
            ]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
            let mut body = Vec::new();
            if !who.is_empty() {
                body.push(who);
            }
            let summary = step_summary(step);
            if !summary.is_empty() {
                body.push(summary);
            }
            Some(CardContent {
                kicker: format!(
                    "Step {} of {} · {}",
                    index + 1,
                    steps.len(),
                    step.status.word()
                ),
                heading: step.label.clone(),
                route: Some(
                    step_routes(steps, drawn, index).unwrap_or_else(|| "No return route".into()),
                ),
                body,
                facts: vec![
                    ("Elapsed".into(), elapsed),
                    ("Tokens".into(), tokens),
                    ("Returned to".into(), returns_fact(returns)),
                ],
                tools: step.tools.clone(),
                image: None,
                lines: Vec::new(),
            })
        }
        Open::Loop(k) => {
            let routine = drawn.get(k)?;
            let from = steps.get(routine.from)?.label.clone();
            let to = steps.get(routine.to)?.label.clone();
            Some(CardContent {
                kicker: "Return route".into(),
                heading: routine
                    .source
                    .label
                    .clone()
                    .filter(|label| !label.is_empty())
                    .unwrap_or_else(|| "Route".into()),
                route: Some(format!("{from} → {to}")),
                body: routine.source.reasons.clone(),
                facts: vec![("Returns".into(), returns_fact(routine.source.count))],
                tools: Vec::new(),
                image: None,
                lines: Vec::new(),
            })
        }
        Open::Artifact(a) => {
            let artifact = artifacts.get(a)?;
            let from = artifact
                .step_key
                .as_ref()
                .and_then(|key| steps.iter().find(|step| &step.step_key == key))
                .map(|step| format!("From {}", step.label));
            let (kind, image, lines) = match artifact.kind {
                ArtifactKind::Screenshot => ("Screenshot", artifact.source.clone(), Vec::new()),
                ArtifactKind::Log => ("Log", None, artifact.lines.clone()),
            };
            Some(CardContent {
                kicker: format!("{kind} artifact"),
                heading: artifact.title.clone(),
                route: from,
                body: artifact.meta.clone().into_iter().collect(),
                facts: vec![(
                    "Status".into(),
                    artifact.status.clone().unwrap_or_else(|| "–".into()),
                )],
                tools: Vec::new(),
                image,
                lines,
            })
        }
    }
}
