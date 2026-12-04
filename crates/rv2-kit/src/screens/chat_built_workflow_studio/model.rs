//! The workbench's data and pure rules: the workflow, chat and run types, graph layout, view and zoom,
//! pane bounds, key mapping and the slash commands. Nothing here renders.

use std::rc::Rc;

use dioxus::prelude::*;

pub(crate) const CARD_W: f64 = 200.0;
pub(crate) const CARD_H: f64 = 96.0;
pub(crate) const COL_GAP: f64 = 64.0;
pub(crate) const ROW_GAP: f64 = 56.0;
pub(crate) const EDGE_PAD: f64 = 56.0;
/// Room above the cards for the group tags.
pub(crate) const TAG_ROOM: f64 = 28.0;
pub(crate) const ZOOM_MIN: f64 = 0.4;
pub(crate) const ZOOM_MAX: f64 = 1.0;
pub(crate) const ZOOM_STEP: f64 = 0.1;
pub(crate) const NARROW_BOARD: f64 = 560.0;
pub(crate) const SIDEBAR_FOLDED: f64 = 56.0;
pub(crate) const SIDEBAR_OPEN: f64 = 232.0;
pub(crate) const KEY_STEP: f64 = 16.0;
pub(crate) const DRAG_SLOP: f64 = 4.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RunMode {
    #[default]
    Sample,
    Live,
}

impl RunMode {
    pub fn word(self) -> &'static str {
        match self {
            Self::Sample => "Sample",
            Self::Live => "Live",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RunState {
    #[default]
    Running,
    Passed,
    Failed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepState {
    #[default]
    Pending,
    Running,
    Done,
    Failed,
    Skipped,
    NeedsYou,
}

impl StepState {
    pub fn word(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Running => "Running",
            Self::Done => "Done",
            Self::Failed => "Failed",
            Self::Skipped => "Skipped",
            Self::NeedsYou => "Waiting for you",
        }
    }

    pub(crate) fn slug(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
            Self::NeedsYou => "needs-you",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkflowStatus {
    #[default]
    Draft,
    NeedsYou,
    Published,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GroupTone {
    #[default]
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
}

impl GroupTone {
    pub(crate) fn index(self) -> usize {
        match self {
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
            Self::Five => 5,
            Self::Six => 6,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChatState {
    #[default]
    Idle,
    NeedsYou,
    Done,
}

impl ChatState {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::NeedsYou => "Needs you",
            Self::Done => "Done",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Speaker {
    #[default]
    Person,
    Assistant,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chat {
    pub id: String,
    pub title: String,
    pub scope: String,
    pub state: ChatState,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageBody {
    Text(String),
    List(Vec<String>),
    /// A card in the thread that opens the named sheet in the sheet dialog.
    SheetCard {
        sheet_name: String,
        caption: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatMessage {
    pub id: String,
    pub speaker: Speaker,
    pub body: MessageBody,
}

#[derive(Clone, Debug, PartialEq)]
pub struct QuestionAction {
    pub action_id: String,
    pub label: String,
    /// The test run this answer starts, if any. The run starts with the answer.
    pub run: Option<RunMode>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub block_id: String,
    pub text: String,
    pub note: Option<String>,
    pub action_list: Vec<QuestionAction>,
    /// The label of the answer once one was given; its buttons are replaced by a line naming it.
    pub answered: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Step {
    pub step_key: String,
    pub title: String,
    /// The group the step belongs to; matches a `Group::name`.
    pub kind: String,
    pub provider: String,
    /// A short glyph shown beside the provider name. The name always carries the meaning.
    pub icon: String,
    pub state: StepState,
    pub items_in: u32,
    pub items_out: u32,
    pub duration_ms: Option<u64>,
    pub summary: String,
    /// Why a skipped step did not run, for example "no items on this branch".
    pub skip_reason: Option<String>,
    /// The data the step reads: a sheet name, or another source.
    pub source: Option<String>,
    pub input_rows: Table,
    pub output_rows: Table,
    /// The assistant just edited this step; it glows once.
    pub changed: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Group {
    pub name: String,
    pub tone: GroupTone,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub label: String,
    /// The branch this edge opens, if it leaves the main flow.
    pub branch: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Workflow {
    pub title: String,
    /// Breadcrumb from the scope down to the workflow name.
    pub path: Vec<String>,
    pub status: WorkflowStatus,
    pub steps: Vec<Step>,
    pub groups: Vec<Group>,
    pub edges: Vec<Edge>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StepResult {
    pub step_key: String,
    pub state: StepState,
    pub items_in: u32,
    pub items_out: u32,
    pub duration_ms: Option<u64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub mode: RunMode,
    pub started_at_ms: u64,
    pub state: RunState,
    pub results: Vec<StepResult>,
}

/// One row of the logs: a step as it ran, in execution order.
#[derive(Clone, Debug, PartialEq)]
pub struct LogRow {
    pub step_key: String,
    pub title: String,
    pub group: String,
    pub duration_ms: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub name: String,
    /// The point in the run the rows were read at, for example "Before Pull pitches".
    pub at_label: String,
    pub table: Table,
}

/// Milliseconds below a second, seconds with one decimal place below a minute, then minutes and seconds.
pub fn format_duration_default(ms: u64) -> String {
    if ms < 1_000 {
        format!("{ms} ms")
    } else if ms < 60_000 {
        format!("{:.1} s", ms as f64 / 1_000.0)
    } else {
        format!("{} min {} s", ms / 60_000, (ms % 60_000) / 1_000)
    }
}

/// Counts up to ten as words, so an accessible name reads "two items" rather than "2 items".
pub fn count_words(n: u32) -> String {
    const WORDS: [&str; 11] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    ];
    match WORDS.get(n as usize) {
        Some(word) => (*word).to_string(),
        None => n.to_string(),
    }
}

/// The accessible name of a step: title, state word, then the detail its state shows, all in words.
pub fn step_name(step: &Step, format: fn(u64) -> String) -> String {
    let mut parts = vec![step.title.clone(), step.state.word().to_string()];
    match step.state {
        StepState::Done | StepState::Failed => {
            parts.push(if step.items_out == 1 {
                "one item".to_string()
            } else {
                format!("{} items", count_words(step.items_out))
            });
            if let Some(ms) = step.duration_ms {
                parts.push(format(ms));
            }
        }
        StepState::Skipped => {
            if let Some(reason) = &step.skip_reason {
                parts.push(reason.clone());
            }
        }
        _ => {}
    }
    parts.join(", ")
}

/// Column and row of each step, in the order of `steps`. A step sits one column past each step that feeds it;
/// a branch edge adds a row.
pub fn layout_cells(steps: &[Step], edges: &[Edge]) -> Vec<(usize, usize)> {
    let position = |key: &str| steps.iter().position(|step| step.step_key == key);
    let mut cells = vec![(0usize, 0usize); steps.len()];
    for _ in 0..steps.len() {
        for edge in edges {
            let (Some(from), Some(to)) = (position(&edge.from), position(&edge.to)) else {
                continue;
            };
            let (col, row) = cells[from];
            let branch = usize::from(edge.branch.is_some());
            cells[to] = (cells[to].0.max(col + 1), cells[to].1.max(row + branch));
        }
    }
    cells
}

/// Top-left corner of a step's card in canvas units, before pan and zoom.
pub fn origin_of((col, row): (usize, usize)) -> (f64, f64) {
    (
        EDGE_PAD + col as f64 * (CARD_W + COL_GAP),
        EDGE_PAD + TAG_ROOM + row as f64 * (CARD_H + ROW_GAP),
    )
}

/// Width and height of the whole graph, with a margin on every side.
pub fn world_size(cells: &[(usize, usize)]) -> (f64, f64) {
    if cells.is_empty() {
        return (0.0, 0.0);
    }
    let cols = cells.iter().map(|c| c.0).max().unwrap_or(0) as f64 + 1.0;
    let rows = cells.iter().map(|c| c.1).max().unwrap_or(0) as f64 + 1.0;
    (
        2.0 * EDGE_PAD + cols * CARD_W + (cols - 1.0) * COL_GAP,
        2.0 * EDGE_PAD + TAG_ROOM + rows * CARD_H + (rows - 1.0) * ROW_GAP,
    )
}

/// Whether a step is the first of its group in drawn order. Only that step shows the group tag.
pub fn group_heads(steps: &[Step], cells: &[(usize, usize)]) -> Vec<bool> {
    (0..steps.len())
        .map(|index| {
            steps
                .iter()
                .enumerate()
                .filter(|(_, step)| step.kind == steps[index].kind)
                .min_by_key(|(other, _)| cells[*other])
                .map(|(other, _)| other)
                == Some(index)
        })
        .collect()
}

/// The step the logs open on: the last one that finished, or the first when none has.
pub fn default_selected(steps: &[Step]) -> Option<usize> {
    steps
        .iter()
        .rposition(|step| matches!(step.state, StepState::Done | StepState::Failed))
        .or(if steps.is_empty() { None } else { Some(0) })
}

/// The run that started last.
pub fn latest_run(runs: &[Run]) -> Option<&Run> {
    runs.iter().max_by_key(|run| run.started_at_ms)
}

/// The one-line result of a run, in words.
pub fn run_summary(run: &Run, steps: &[Step]) -> String {
    let label = run.mode.word();
    match run.state {
        RunState::Running => format!("{label} test running."),
        RunState::Passed => {
            let done = run
                .results
                .iter()
                .filter(|result| result.state == StepState::Done)
                .count();
            let total = run
                .results
                .iter()
                .filter(|result| result.state != StepState::Skipped)
                .count();
            format!("{label} test passed. {done} of {total} steps done.")
        }
        RunState::Failed => {
            let failed: Vec<&str> = run
                .results
                .iter()
                .filter(|result| result.state == StepState::Failed)
                .filter_map(|result| {
                    steps
                        .iter()
                        .find(|step| step.step_key == result.step_key)
                        .map(|step| step.title.as_str())
                })
                .collect();
            format!("{label} test failed: {} failed.", failed.join(", "))
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// The step nearest `current` in the direction pressed, measured on the drawn centres. Distance along the
/// direction counts fully; sideways drift counts double. A step behind the direction is never chosen.
pub fn nearest_step(centres: &[(f64, f64)], current: usize, dir: Dir) -> Option<usize> {
    let (cx, cy) = *centres.get(current)?;
    let mut best: Option<(usize, f64)> = None;
    for (index, &(x, y)) in centres.iter().enumerate() {
        if index == current {
            continue;
        }
        let (along, across) = match dir {
            Dir::Right => (x - cx, y - cy),
            Dir::Left => (cx - x, y - cy),
            Dir::Down => (y - cy, x - cx),
            Dir::Up => (cy - y, x - cx),
        };
        if along <= 0.0 {
            continue;
        }
        let score = along + 2.0 * across.abs();
        if best.is_none_or(|(_, known)| score < known) {
            best = Some((index, score));
        }
    }
    best.map(|(index, _)| index)
}

/// Pan in screen pixels and a scale: a canvas point `p` draws at `pan + p * zoom`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub pan_x: f64,
    pub pan_y: f64,
    pub zoom: f64,
}

impl Default for View {
    fn default() -> Self {
        Self {
            pan_x: 0.0,
            pan_y: 0.0,
            zoom: 1.0,
        }
    }
}

/// The zoom at which the whole graph fits the board, never above full size and never below the floor.
pub fn fit_zoom(world: (f64, f64), board: (f64, f64)) -> f64 {
    if world.0 <= 0.0 || world.1 <= 0.0 || board.0 <= 0.0 || board.1 <= 0.0 {
        return 1.0;
    }
    (board.0 / world.0)
        .min(board.1 / world.1)
        .clamp(ZOOM_MIN, ZOOM_MAX)
}

/// The view that shows the whole graph centred on the board.
pub fn fit_view(world: (f64, f64), board: (f64, f64)) -> View {
    let zoom = fit_zoom(world, board);
    View {
        pan_x: (board.0 - world.0 * zoom) / 2.0,
        pan_y: (board.1 - world.1 * zoom) / 2.0,
        zoom,
    }
}

/// The zoom after one step in or out, rounded to hundredths so repeated steps do not drift.
pub fn zoom_by(zoom: f64, step: f64) -> f64 {
    (((zoom + step) * 100.0).round() / 100.0).clamp(ZOOM_MIN, ZOOM_MAX)
}

/// The pan that puts the canvas point `point` at the centre of the board.
pub fn centred_pan(point: (f64, f64), zoom: f64, board: (f64, f64)) -> (f64, f64) {
    (
        board.0 / 2.0 - point.0 * zoom,
        board.1 / 2.0 - point.1 * zoom,
    )
}

/// Whether a card at `origin` is wholly inside the board under `view`.
pub fn card_visible(view: View, origin: (f64, f64), board: (f64, f64)) -> bool {
    let left = view.pan_x + origin.0 * view.zoom;
    let top = view.pan_y + origin.1 * view.zoom;
    left >= 0.0
        && top >= 0.0
        && left + CARD_W * view.zoom <= board.0
        && top + CARD_H * view.zoom <= board.1
}

/// The panes whose edges the person can drag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    Chat,
    List,
    Logs,
}

impl Pane {
    pub fn index(self) -> usize {
        self as usize
    }

    /// (minimum, maximum, default) in pixels. The logs minimum is the header height, so they fold to it.
    pub fn bounds(self) -> (f64, f64, f64) {
        match self {
            Self::Chat => (280.0, 560.0, 360.0),
            Self::List => (160.0, 420.0, 220.0),
            Self::Logs => (44.0, 640.0, 240.0),
        }
    }

    /// Growth per pixel dragged: dragging the logs edge up grows the logs.
    pub(crate) fn sign(self) -> f64 {
        match self {
            Self::Logs => -1.0,
            _ => 1.0,
        }
    }

    pub(crate) fn along_x(self) -> bool {
        self != Self::Logs
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Chat => "Resize chat",
            Self::List => "Resize steps list",
            Self::Logs => "Resize logs",
        }
    }
}

/// A pane size after a pointer drag of `delta` pixels from `origin`, held within the pane's bounds.
pub fn resize_value(origin: f64, delta: f64, sign: f64, min: f64, max: f64) -> f64 {
    (origin + sign * delta).clamp(min, max)
}

/// The size a pane takes from a key press, or `None` when the key does not resize it.
pub fn key_target(pane: Pane, key: &Key, current: f64) -> Option<f64> {
    let (min, max, _) = pane.bounds();
    let (grow, shrink) = if pane == Pane::Logs {
        (Key::ArrowUp, Key::ArrowDown)
    } else {
        (Key::ArrowRight, Key::ArrowLeft)
    };
    if *key == grow {
        Some((current + KEY_STEP).clamp(min, max))
    } else if *key == shrink {
        Some((current - KEY_STEP).clamp(min, max))
    } else if *key == Key::Home {
        Some(min)
    } else if *key == Key::End {
        Some(max)
    } else {
        None
    }
}

/// A command the composer runs on this screen rather than sending to the chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlashCommand {
    Test,
    Publish,
    Fit,
}

pub(crate) const COMMANDS: [(&str, &str, SlashCommand); 3] = [
    (
        "/test",
        "Test the workflow with sample rows",
        SlashCommand::Test,
    ),
    ("/publish", "Publish the workflow", SlashCommand::Publish),
    ("/fit", "Fit the workflow to the canvas", SlashCommand::Fit),
];

/// The slash commands a draft offers: those whose name starts with the word typed after the slash.
pub fn commands_for(draft: &str) -> Vec<(&'static str, &'static str, SlashCommand)> {
    if !draft.starts_with('/') {
        return Vec::new();
    }
    let typed = draft.split_whitespace().next().unwrap_or("/");
    COMMANDS
        .iter()
        .copied()
        .filter(|(name, _, _)| name.starts_with(typed))
        .collect()
}

/// The chats whose title contains the search text, ignoring case. An empty search keeps all of them.
pub fn filter_chats<'a>(chats: &'a [Chat], search: &str) -> Vec<&'a Chat> {
    let needle = search.trim().to_lowercase();
    chats
        .iter()
        .filter(|chat| needle.is_empty() || chat.title.to_lowercase().contains(&needle))
        .collect()
}

/// The tone of the group a step belongs to; a step with no matching group takes the first tone.
pub fn tone_of(groups: &[Group], kind: &str) -> GroupTone {
    groups
        .iter()
        .find(|group| group.name == kind)
        .map_or(GroupTone::One, |group| group.tone)
}

/// Whether a log row opens a new group, so the logs draw its tag.
pub fn log_heads(logs: &[LogRow]) -> Vec<bool> {
    (0..logs.len())
        .map(|index| index == 0 || logs[index - 1].group != logs[index].group)
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PaneDrag {
    pub(crate) pane: Pane,
    pub(crate) start: f64,
    pub(crate) origin: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PanDrag {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) origin_x: f64,
    pub(crate) origin_y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LogSide {
    Input,
    Output,
}

/// Reads the board's size once the browser has laid it out, in an event handler and never during render.
pub(crate) fn with_board(
    mount: Signal<Option<Rc<MountedData>>>,
    f: impl FnOnce((f64, f64)) + 'static,
) {
    let Some(data) = mount() else {
        return;
    };
    spawn(async move {
        if let Ok(rect) = data.get_client_rect().await {
            f((rect.size.width, rect.size.height));
        }
    });
}

pub(crate) fn axis(x: f64, y: f64, along_x: bool) -> f64 {
    if along_x { x } else { y }
}

/// The log side at a tab index: Input is tab 0, Output is tab 1.
pub(crate) fn side_of(index: usize) -> LogSide {
    if index == 0 {
        LogSide::Input
    } else {
        LogSide::Output
    }
}

pub(crate) fn tab_dom(id: &str, index: usize) -> String {
    let side = if index == 0 { "input" } else { "output" };
    format!("{id}-tab-{side}")
}
