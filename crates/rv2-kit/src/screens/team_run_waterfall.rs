//! Team run waterfall: every run a team of agents has made, drawn on one shared time axis.
//! Each run is a row; its bar runs from its start to its end, or to `now` while open. A
//! side panel holds the runs in focus, so a person can approve, reject, retry or follow
//! handoffs without leaving the list.
//!
//! Design choice: rows keep the order of `runs`. Bars are placed from the data alone, so
//! a run that changes status keeps its row and only its bar and tag change.
//! Design choice: the panel is a tab list of open runs. Choosing the focused run's row
//! again closes the panel, and closing the last tab does the same.
//! Design choice: the runs list is one tab stop with roving focus. Arrows, Home and End
//! move between rows; Enter or Space opens a row.
//! Design choice: times are shown in UTC. The kit has no timezone source of its own.
//! Not implemented: windowed rendering of long lists; every row is in the DOM.
//! Not implemented: zooming or panning the axis. The window always spans every run, so no
//! run starts outside it today; `bar_geometry` still pins any time that does to an edge.
//! Browser checks: bar growth, sheen and breathing edge on running bars, the now line
//! moving with the clock, the sidebar sheet and the stacked panel at phone width,
//! splitter drag and keys, Escape returning focus to the row, reduced motion.

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, focus_after_frame, focus_id, next_id, use_now_ms};

mod panel;

use panel::RunPanel;

const CSS: Asset = asset!("/assets/team-run-waterfall.css");

/// The shortest axis, so a run that started seconds ago still has room to draw.
const MIN_WINDOW_MS: f64 = 60_000.0;
const COLLAPSED_SIDEBAR_PX: f64 = 56.0;
/// The five sidebar sections, in menu order.
pub const SECTIONS: [&str; 5] = ["Overview", "Agents", "Executions", "Workflows", "Tools"];

/// Allowed width of a resizable pane, in CSS px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WidthRange {
    pub min: f64,
    pub max: f64,
    pub default: f64,
}

pub const SIDEBAR_WIDTH: WidthRange = WidthRange {
    min: 176.0,
    max: 320.0,
    default: 232.0,
};
pub const PANEL_WIDTH: WidthRange = WidthRange {
    min: 300.0,
    max: 560.0,
    default: 380.0,
};

/// The team member that owns runs. `identity` is 1 to 6, picking `--kit-id-N`.
#[derive(Clone, Debug, PartialEq)]
pub struct Agent {
    pub agent_id: String,
    pub agent_name: String,
    pub identity: usize,
    pub model_name: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RunStatus {
    Done,
    Running,
    Waiting,
    Failed,
    #[default]
    Queued,
}

impl RunStatus {
    pub fn word(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Failed => "failed",
            Self::Queued => "queued",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepState {
    Done,
    Active,
    #[default]
    Pending,
}

impl StepState {
    fn word(self) -> &'static str {
        match self {
            Self::Done => "finished",
            Self::Active => "in progress",
            Self::Pending => "pending",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunStep {
    pub step_label: String,
    pub step_state: StepState,
}

/// One run. `end_ms` is absent while the run is open or queued. `progress` is a
/// fraction from 0 to 1 and is shown only while running. `handoffs` holds the run ids
/// this run passes work to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub run_id: String,
    pub run_title: String,
    pub agent_id: String,
    pub trigger: String,
    pub start_ms: f64,
    pub end_ms: Option<f64>,
    pub run_status: RunStatus,
    pub progress: Option<f64>,
    pub blocked_by: Option<String>,
    pub decision_question: Option<String>,
    pub failure_reason: Option<String>,
    pub cost_usd: Option<f64>,
    pub token_count: Option<u64>,
    pub steps: Vec<RunStep>,
    pub handoffs: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatusCounts {
    pub done: usize,
    pub running: usize,
    pub waiting: usize,
    pub failed: usize,
    pub queued: usize,
}

pub fn status_counts(runs: &[Run]) -> StatusCounts {
    let mut counts = StatusCounts::default();
    for run in runs {
        match run.run_status {
            RunStatus::Done => counts.done += 1,
            RunStatus::Running => counts.running += 1,
            RunStatus::Waiting => counts.waiting += 1,
            RunStatus::Failed => counts.failed += 1,
            RunStatus::Queued => counts.queued += 1,
        }
    }
    counts
}

/// Identity index for a `--kit-id-N` register: 1 to 6, clamped.
pub fn identity_index(identity: usize) -> usize {
    identity.clamp(1, 6)
}

/// Start and end of a run in ms. An open run ends at `now`; a queued run has no length.
pub fn run_span(run: &Run, now: f64) -> (f64, f64) {
    let start = run.start_ms;
    let end = match run.end_ms {
        Some(end) => end.max(start),
        None if matches!(run.run_status, RunStatus::Running | RunStatus::Waiting) => now.max(start),
        None => start,
    };
    (start, end)
}

/// The visible axis: the earliest start to the latest of `now`, any end and any
/// queued start, at least `MIN_WINDOW_MS` long.
pub fn axis_window(runs: &[Run], now: f64) -> (f64, f64) {
    let mut start = now;
    let mut end = now;
    for run in runs {
        let (s, e) = run_span(run, now);
        start = start.min(s);
        end = end.max(e);
    }
    if end - start < MIN_WINDOW_MS {
        end = start + MIN_WINDOW_MS;
    }
    (start, end)
}

/// Position of `t` on the axis in percent, pinned to the nearest edge when outside.
pub fn axis_pct(t: f64, window: (f64, f64)) -> f64 {
    let span = (window.1 - window.0).max(1.0);
    ((t - window.0) / span * 100.0).clamp(0.0, 100.0)
}

/// Left edge and width in percent. Both ends are pinned, so a run outside the window
/// keeps its true times in the panel but draws to the nearest edge.
pub fn bar_geometry(start: f64, end: f64, window: (f64, f64)) -> (f64, f64) {
    let left = axis_pct(start, window);
    let right = axis_pct(end, window);
    (left, (right - left).max(0.0))
}

/// Tab list and focused run after choosing a row. Choosing the focused run again
/// closes the panel.
pub fn toggle_run(
    tabs: &[String],
    focused: Option<&str>,
    id: &str,
) -> (Vec<String>, Option<String>) {
    if focused == Some(id) && tabs.iter().any(|t| t == id) {
        return (Vec::new(), None);
    }
    open_tab(tabs, id)
}

/// Tab list and focused run after opening `id` in the panel, adding a tab if none
/// holds it already.
pub fn open_tab(tabs: &[String], id: &str) -> (Vec<String>, Option<String>) {
    let mut next = tabs.to_vec();
    if !next.iter().any(|t| t == id) {
        next.push(id.to_string());
    }
    (next, Some(id.to_string()))
}

/// Tab list and focused run after closing the tab `id`. Focus moves to the tab that
/// took its place, or the last tab; it clears when no tab remains.
pub fn close_tab(
    tabs: &[String],
    focused: Option<&str>,
    id: &str,
) -> (Vec<String>, Option<String>) {
    let Some(at) = tabs.iter().position(|t| t == id) else {
        return (tabs.to_vec(), focused.map(str::to_string));
    };
    let mut next = tabs.to_vec();
    next.remove(at);
    let focus = if focused != Some(id) {
        focused.map(str::to_string)
    } else if next.is_empty() {
        None
    } else {
        Some(next[at.min(next.len() - 1)].clone())
    };
    (next, focus)
}

/// Index after a key on the runs list; `None` for keys the list does not use.
pub fn list_index(len: usize, current: usize, key: &Key) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match key {
        Key::ArrowDown => Some((current + 1).min(len - 1)),
        Key::ArrowUp => Some(current.saturating_sub(1)),
        Key::Home => Some(0),
        Key::End => Some(len - 1),
        _ => None,
    }
}

/// Width after a key on a focused splitter: arrows step 16px (48px with Shift), Home and
/// End jump to the bounds. `grows_on_right` is true for the sidebar, false for the panel.
pub fn resize_width(
    current: f64,
    key: &Key,
    shift: bool,
    grows_on_right: bool,
    range: WidthRange,
) -> Option<f64> {
    let step = if shift { 48.0 } else { 16.0 };
    let next = match key {
        Key::Home => range.min,
        Key::End => range.max,
        Key::ArrowRight if grows_on_right => current + step,
        Key::ArrowRight => current - step,
        Key::ArrowLeft if grows_on_right => current - step,
        Key::ArrowLeft => current + step,
        _ => return None,
    };
    Some(next.clamp(range.min, range.max))
}

/// Width after a pointer drag from `start_x`, which started at `start_width`.
pub fn drag_to(
    start_width: f64,
    start_x: f64,
    x: f64,
    grows_on_right: bool,
    range: WidthRange,
) -> f64 {
    let delta = if grows_on_right {
        x - start_x
    } else {
        start_x - x
    };
    (start_width + delta).clamp(range.min, range.max)
}

/// UTC wall-clock `HH:MM` for an epoch-ms instant.
pub fn clock_text(ms: f64) -> String {
    let secs = (ms / 1000.0).floor().max(0.0) as u64;
    let minute_of_day = (secs / 60) % 1440;
    format!("{:02}:{:02}", minute_of_day / 60, minute_of_day % 60)
}

/// Elapsed time as `38m 5s`, `2h 10m` or `9s`.
pub fn elapsed_text(ms: f64) -> String {
    let total = (ms / 1000.0).round().max(0.0) as u64;
    let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        format!("{h}h {m}m")
    } else if m > 0 {
        format!("{m}m {s}s")
    } else {
        format!("{s}s")
    }
}

pub fn progress_text(fraction: f64) -> String {
    format!("{:.0}%", fraction.clamp(0.0, 1.0) * 100.0)
}

/// Whole count with thousands separators: `6,200`.
pub fn grouped_count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Accessible name of a row: title, owner, status word, progress when running, start
/// time, and what the run is blocked by.
pub fn row_label(run: &Run, agent_name: &str, loading: bool) -> String {
    let mut parts = vec![
        run.run_title.clone(),
        agent_name.to_string(),
        run.run_status.word().to_string(),
    ];
    if run.run_status == RunStatus::Running && !loading {
        if let Some(p) = run.progress {
            parts.push(format!("{} done", progress_text(p)));
        }
    }
    let when = if run.run_status == RunStatus::Queued {
        "starts"
    } else {
        "started"
    };
    parts.push(format!("{when} {} UTC", clock_text(run.start_ms)));
    if let Some(by) = &run.blocked_by {
        parts.push(format!("blocked by {by}"));
    }
    parts.join(", ")
}

/// Whether a run matches the search text, by title or owner name. Empty matches all.
pub fn matches_query(run: &Run, agents: &[Agent], query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let owner = agents
        .iter()
        .find(|a| a.agent_id == run.agent_id)
        .map_or("", |a| a.agent_name.as_str());
    run.run_title.to_lowercase().contains(query) || owner.to_lowercase().contains(query)
}

/// DOM-safe key from a run id.
fn dom_key(id: &str) -> String {
    id.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

fn row_dom(base: &str, run_id: &str) -> String {
    format!("{base}-run-{}", dom_key(run_id))
}

fn tab_dom(base: &str, run_id: &str) -> String {
    format!("{base}-tab-{}", dom_key(run_id))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Splitter {
    Sidebar,
    Panel,
}

/// One row of the runs list, with its strings and geometry resolved.
#[derive(Clone, Debug, PartialEq)]
struct RowView {
    run_id: String,
    dom_id: String,
    title: String,
    word: &'static str,
    status: RunStatus,
    agent_name: String,
    initial: String,
    mark_style: String,
    progress: Option<String>,
    label: String,
    bar_style: String,
    open: bool,
    focused: bool,
    index: usize,
}

#[expect(clippy::too_many_arguments)]
fn row_views(
    base: &str,
    all: &[Run],
    shown: &[Run],
    agents: &[Agent],
    clock: f64,
    loading: bool,
    open: Option<&str>,
    focus_at: usize,
) -> Vec<RowView> {
    let window = axis_window(all, clock);
    shown
        .iter()
        .enumerate()
        .map(|(index, run)| {
            let agent = agents.iter().find(|a| a.agent_id == run.agent_id);
            let agent_name = agent.map_or_else(|| run.agent_id.clone(), |a| a.agent_name.clone());
            let identity = agent.map(|a| identity_index(a.identity));
            let (start, end) = run_span(run, clock);
            let (left, width) = bar_geometry(start, end, window);
            let color = match identity {
                Some(n) => format!("var(--kit-id-{n})"),
                None => "var(--kit-ink-muted)".to_string(),
            };
            let initial = agent_name
                .chars()
                .next()
                .map_or_else(|| "?".to_string(), |c| c.to_uppercase().to_string());
            let progress = (run.run_status == RunStatus::Running && !loading)
                .then(|| run.progress.map(progress_text))
                .flatten();
            RowView {
                run_id: run.run_id.clone(),
                dom_id: row_dom(base, &run.run_id),
                title: run.run_title.clone(),
                word: run.run_status.word(),
                status: run.run_status,
                label: row_label(run, &agent_name, loading),
                agent_name,
                initial,
                mark_style: format!("--kit-twf-mark: {color}"),
                progress,
                bar_style: format!("left: {left:.3}%; width: {width:.3}%; --kit-twf-bar: {color}"),
                open: open == Some(run.run_id.as_str()),
                focused: index == focus_at,
                index,
            }
        })
        .collect()
}

fn status_line(counts: StatusCounts, loading: bool) -> String {
    if loading {
        return "Loading runs".to_string();
    }
    format!(
        "{} running, {} waiting on you, {} failed, {} queued, {} done",
        counts.running, counts.waiting, counts.failed, counts.queued, counts.done
    )
}

fn activate(mut tabs: Signal<Vec<String>>, mut focused: Signal<Option<String>>, id: &str) {
    let current = tabs.read().clone();
    let at = focused.read().clone();
    let (next, focus) = toggle_run(&current, at.as_deref(), id);
    tabs.set(next);
    focused.set(focus);
}

fn open(mut tabs: Signal<Vec<String>>, mut focused: Signal<Option<String>>, id: &str) {
    let current = tabs.read().clone();
    let (next, focus) = open_tab(&current, id);
    tabs.set(next);
    focused.set(focus);
}

fn close(mut tabs: Signal<Vec<String>>, mut focused: Signal<Option<String>>, id: &str) {
    let current = tabs.read().clone();
    let at = focused.read().clone();
    let (next, focus) = close_tab(&current, at.as_deref(), id);
    tabs.set(next);
    focused.set(focus);
}

/// The team's runs on one time axis, with a run panel for the runs in focus.
#[component]
pub fn TeamRunWaterfall(
    #[props(into)] title: String,
    #[props(default)] agents: Vec<Agent>,
    #[props(default)] runs: Vec<Run>,
    #[props(default)] now: Option<f64>,
    #[props(default)] default_open: Option<String>,
    #[props(default)] on_approve: Option<EventHandler<Run>>,
    #[props(default)] on_reject: Option<EventHandler<Run>>,
    #[props(default)] on_retry: Option<EventHandler<Run>>,
    #[props(default)] on_run_now: Option<EventHandler<()>>,
    #[props(default)] loading: bool,
    #[props(default)] empty: bool,
    #[props(default = "Workspace".to_string(), into)] workspace: String,
    #[props(default = "Account".to_string(), into)] account_name: String,
    #[props(default = "Executions".to_string(), into)] current_section: String,
    #[props(default)] on_navigate: Option<EventHandler<String>>,
    #[props(default, into)] class_name: String,
) -> Element {
    let base = use_hook(|| format!("kit-twf-{}", next_id()));
    let clock = use_now_ms(now.map(|n| n.max(0.0) as u64), 1000) as f64;

    let initial: Vec<String> = default_open
        .iter()
        .filter(|id| runs.iter().any(|r| &r.run_id == *id))
        .cloned()
        .collect();
    let tabs = use_signal(|| initial.clone());
    let focused = use_signal(|| initial.first().cloned());
    let mut sidebar_w = use_signal(|| SIDEBAR_WIDTH.default);
    let mut panel_w = use_signal(|| PANEL_WIDTH.default);
    let mut collapsed = use_signal(|| false);
    let mut sheet = use_signal(|| false);
    let mut drag = use_signal(|| None::<(Splitter, f64, f64)>);
    let mut focus_idx = use_signal(|| 0usize);
    let mut search = use_signal(String::new);

    let live_tabs: Vec<String> = tabs()
        .into_iter()
        .filter(|id| runs.iter().any(|r| r.run_id == *id))
        .collect();
    let open_id: Option<String> = focused()
        .filter(|id| live_tabs.contains(id))
        .or_else(|| live_tabs.first().cloned());
    let open_run: Option<Run> = open_id
        .as_ref()
        .and_then(|id| runs.iter().find(|r| &r.run_id == id).cloned());
    let open_agent: Option<Agent> = open_run
        .as_ref()
        .and_then(|r| agents.iter().find(|a| a.agent_id == r.agent_id).cloned());
    let handoffs: Vec<(String, String)> = open_run
        .as_ref()
        .map(|r| {
            r.handoffs
                .iter()
                .filter_map(|id| runs.iter().find(|x| &x.run_id == id))
                .map(|x| (x.run_id.clone(), x.run_title.clone()))
                .collect()
        })
        .unwrap_or_default();

    let query = search().trim().to_lowercase();
    let shown: Vec<Run> = runs
        .iter()
        .filter(|r| matches_query(r, &agents, &query))
        .cloned()
        .collect();
    let focus_at = focus_idx().min(shown.len().saturating_sub(1));
    let rows = row_views(
        &base,
        &runs,
        &shown,
        &agents,
        clock,
        loading,
        open_id.as_deref(),
        focus_at,
    );
    let nav_ids: Vec<(String, String)> = shown
        .iter()
        .map(|r| (r.run_id.clone(), row_dom(&base, &r.run_id)))
        .collect();
    let counts = status_counts(&runs);
    let window = axis_window(&runs, clock);
    let ticks: Vec<(String, String)> = (0..=4)
        .map(|i| {
            let f = i as f64 / 4.0;
            let transform = match i {
                0 => "none",
                4 => "translateX(-100%)",
                _ => "translateX(-50%)",
            };
            (
                format!("left: {:.3}%; transform: {transform}", f * 100.0),
                clock_text(window.0 + (window.1 - window.0) * f),
            )
        })
        .collect();
    let now_style = format!(
        "left: calc(var(--kit-twf-names) + (100% - var(--kit-twf-names)) * {:.5})",
        axis_pct(clock, window) / 100.0
    );
    let tab_views: Vec<(String, String, String, bool)> = live_tabs
        .iter()
        .filter_map(|id| {
            runs.iter().find(|r| &r.run_id == id).map(|r| {
                (
                    r.run_id.clone(),
                    r.run_title.clone(),
                    tab_dom(&base, &r.run_id),
                    open_id.as_deref() == Some(id.as_str()),
                )
            })
        })
        .collect();
    let escape_target: Option<(String, String)> = open_run
        .as_ref()
        .map(|r| (r.run_id.clone(), row_dom(&base, &r.run_id)));
    let panel_dom = format!("{base}-panel");
    let side_width = if collapsed() {
        COLLAPSED_SIDEBAR_PX
    } else {
        sidebar_w()
    };
    let sidebar_style = format!("width: {side_width:.0}px");
    let panel_style = format!("width: {:.0}px", panel_w());
    let root_class = class_list("kit-twf", &class_name);
    let live = !loading && !empty;
    let status = status_line(counts, loading);
    let sidebar_initial = account_name
        .chars()
        .next()
        .map_or_else(|| "?".to_string(), |c| c.to_uppercase().to_string());

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class: root_class,
            "aria-label": "{title}",
            "data-loading": loading.then_some("true"),
            "data-sheet": sheet().then_some("open"),
            onpointermove: move |e: PointerEvent| {
                if let Some((which, start_x, start_w)) = drag() {
                    let x = e.client_coordinates().x;
                    match which {
                        Splitter::Sidebar => {
                            sidebar_w.set(drag_to(start_w, start_x, x, true, SIDEBAR_WIDTH));
                        }
                        Splitter::Panel => {
                            panel_w.set(drag_to(start_w, start_x, x, false, PANEL_WIDTH));
                        }
                    }
                }
            },
            onpointerup: move |_| drag.set(None),
            onpointerleave: move |_| drag.set(None),

            aside {
                class: "kit-twf__side",
                "aria-label": "Sidebar",
                style: sidebar_style,
                "data-collapsed": collapsed().then_some("true"),
                div { class: "kit-twf__side-head",
                    span { class: "kit-twf__workspace kit-twf__label", "{workspace}" }
                    button {
                        r#type: "button",
                        class: "kit-twf__icon-btn",
                        "aria-label": if collapsed() { "Expand sidebar" } else { "Collapse sidebar" },
                        "aria-expanded": if collapsed() { "false" } else { "true" },
                        onclick: move |_| collapsed.set(!collapsed()),
                        if collapsed() { "»" } else { "«" }
                    }
                }
                input {
                    class: "kit-twf__search kit-twf__label",
                    r#type: "search",
                    placeholder: "Search",
                    "aria-label": "Search runs",
                    value: "{search}",
                    oninput: move |e: FormEvent| search.set(e.value()),
                }
                nav { class: "kit-twf__menu", "aria-label": "Main",
                    ul { class: "kit-twf__menu-list",
                        for name in SECTIONS {
                            li { key: "{name}",
                                button {
                                    r#type: "button",
                                    class: "kit-twf__menu-item",
                                    "aria-current": (name == current_section.as_str()).then_some("page"),
                                    onclick: {
                                        let picked = name.to_string();
                                        move |_| {
                                            sheet.set(false);
                                            if let Some(h) = on_navigate {
                                                h.call(picked.clone());
                                            }
                                        }
                                    },
                                    span { class: "kit-twf__label", "{name}" }
                                }
                            }
                        }
                    }
                }
                div { class: "kit-twf__account",
                    span { class: "kit-twf__avatar", "aria-hidden": "true", "{sidebar_initial}" }
                    span { class: "kit-twf__account-name kit-twf__label", "{account_name}" }
                }
            }
            div {
                class: "kit-twf__split kit-twf__split--side",
                role: "separator",
                tabindex: "0",
                "aria-orientation": "vertical",
                "aria-label": "Resize sidebar",
                "aria-valuemin": "{SIDEBAR_WIDTH.min}",
                "aria-valuemax": "{SIDEBAR_WIDTH.max}",
                "aria-valuenow": "{sidebar_w()}",
                hidden: collapsed(),
                onpointerdown: move |e: PointerEvent| {
                    drag.set(Some((Splitter::Sidebar, e.client_coordinates().x, sidebar_w())));
                },
                ondoubleclick: move |_| sidebar_w.set(SIDEBAR_WIDTH.default),
                onkeydown: move |e: KeyboardEvent| {
                    if let Some(next) = resize_width(sidebar_w(), &e.key(), e.modifiers().shift(), true, SIDEBAR_WIDTH) {
                        e.prevent_default();
                        sidebar_w.set(next);
                    }
                },
            }

            div { class: "kit-twf__main",
                header { class: "kit-twf__head",
                    button {
                        r#type: "button",
                        class: "kit-twf__icon-btn kit-twf__menu-btn",
                        "aria-label": "Open menu",
                        "aria-expanded": if sheet() { "true" } else { "false" },
                        onclick: move |_| sheet.set(!sheet()),
                        "☰"
                    }
                    h2 { class: "kit-twf__title", "{title}" }
                    span {
                        class: "kit-twf__live",
                        "data-on": live.then_some("true"),
                        "Live"
                    }
                    button {
                        r#type: "button",
                        class: "kit-twf__run-now",
                        disabled: loading,
                        onclick: move |_| {
                            if let Some(h) = on_run_now {
                                h.call(());
                            }
                        },
                        "Run now"
                    }
                }
                div { class: "kit-twf__content",
                    div { class: "kit-twf__board-wrap",
                        if empty {
                            p { class: "kit-twf__empty", "Nothing has run yet. Runs appear here once the team starts work." }
                        } else {
                            div { class: "kit-twf__scroll",
                                div { class: "kit-twf__board",
                                    div { class: "kit-twf__axis", "aria-hidden": "true",
                                        span { class: "kit-twf__axis-head", "Run" }
                                        div { class: "kit-twf__ticks",
                                            for (pos, text) in ticks {
                                                span { class: "kit-twf__axis-tick", style: pos, "{text}" }
                                            }
                                        }
                                    }
                                    ul {
                                        class: "kit-twf__list",
                                        role: "list",
                                        "aria-label": "Runs",
                                        onkeydown: move |e: KeyboardEvent| {
                                            let count = nav_ids.len();
                                            if let Some(next) = list_index(count, focus_at, &e.key()) {
                                                e.prevent_default();
                                                focus_idx.set(next);
                                                if let Some((_, dom)) = nav_ids.get(next) {
                                                    focus_id(dom);
                                                }
                                            }
                                        },
                                        for row in rows {
                                            li { key: "{row.dom_id}", role: "listitem", class: "kit-twf__item",
                                                div {
                                                    id: "{row.dom_id}",
                                                    class: "kit-twf__row",
                                                    role: "button",
                                                    tabindex: if row.focused { "0" } else { "-1" },
                                                    "aria-label": "{row.label}",
                                                    "aria-pressed": row.open.then_some("true"),
                                                    "data-status": row.word,
                                                    "data-open": row.open.then_some("true"),
                                                    onfocus: {
                                                        let index = row.index;
                                                        move |_| focus_idx.set(index)
                                                    },
                                                    onclick: {
                                                        let id = row.run_id.clone();
                                                        move |_| {
                                                            focus_idx.set(row.index);
                                                            activate(tabs, focused, &id);
                                                        }
                                                    },
                                                    onkeydown: {
                                                        let id = row.run_id.clone();
                                                        move |e: KeyboardEvent| {
                                                            let key = e.key();
                                                            let activates = key == Key::Enter
                                                                || matches!(&key, Key::Character(c) if c == " ");
                                                            if activates {
                                                                e.prevent_default();
                                                                activate(tabs, focused, &id);
                                                            }
                                                        }
                                                    },
                                                    div { class: "kit-twf__names",
                                                        span {
                                                            class: "kit-twf__mark",
                                                            "aria-hidden": "true",
                                                            style: row.mark_style,
                                                            "data-running": (row.status == RunStatus::Running).then_some("true"),
                                                            "{row.initial}"
                                                        }
                                                        div { class: "kit-twf__text",
                                                            div { class: "kit-twf__title-line",
                                                                span { class: "kit-twf__name", "{row.title}" }
                                                                if row.status == RunStatus::Waiting {
                                                                    span { class: "kit-twf__tag", "data-tag": "needs", "needs you" }
                                                                }
                                                                if row.status == RunStatus::Failed {
                                                                    span { class: "kit-twf__tag", "data-tag": "failed", "failed" }
                                                                }
                                                            }
                                                            div { class: "kit-twf__sub",
                                                                span { class: "kit-twf__agent", "{row.agent_name}" }
                                                                span { class: "kit-twf__word", "{row.word}" }
                                                                if let Some(p) = row.progress.clone() {
                                                                    span { class: "kit-twf__figure", "{p}" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    div { class: "kit-twf__track", "aria-hidden": "true",
                                                        span {
                                                            class: "kit-twf__bar",
                                                            "data-status": row.word,
                                                            style: row.bar_style,
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    div { class: "kit-twf__now", "aria-hidden": "true", style: now_style }
                                }
                            }
                        }
                        p { class: "kit-twf__status-line", role: "status", "aria-live": "polite", "{status}" }
                    }

                    if let Some(run) = open_run {
                        div {
                            class: "kit-twf__split kit-twf__split--panel",
                            role: "separator",
                            tabindex: "0",
                            "aria-orientation": "vertical",
                            "aria-label": "Resize run panel",
                            "aria-valuemin": "{PANEL_WIDTH.min}",
                            "aria-valuemax": "{PANEL_WIDTH.max}",
                            "aria-valuenow": "{panel_w()}",
                            onpointerdown: move |e: PointerEvent| {
                                drag.set(Some((Splitter::Panel, e.client_coordinates().x, panel_w())));
                            },
                            ondoubleclick: move |_| panel_w.set(PANEL_WIDTH.default),
                            onkeydown: move |e: KeyboardEvent| {
                                if let Some(next) = resize_width(panel_w(), &e.key(), e.modifiers().shift(), false, PANEL_WIDTH) {
                                    e.prevent_default();
                                    panel_w.set(next);
                                }
                            },
                        }
                        aside {
                            class: "kit-twf__panel",
                            "aria-label": "Run panel",
                            style: panel_style,
                            onkeydown: {
                                let target = escape_target.clone();
                                move |e: KeyboardEvent| {
                                    if e.key() == Key::Escape {
                                        e.prevent_default();
                                        if let Some((id, row)) = &target {
                                            close(tabs, focused, id);
                                            focus_after_frame(row);
                                        }
                                    }
                                }
                            },
                            div { class: "kit-twf__tabs", role: "tablist", "aria-label": "Open runs",
                                for (id, tab_title, dom, selected) in tab_views {
                                    div { key: "{dom}", class: "kit-twf__tab-wrap",
                                        button {
                                            r#type: "button",
                                            class: "kit-twf__tab",
                                            role: "tab",
                                            id: "{dom}",
                                            "aria-label": "{tab_title}",
                                            "aria-selected": if selected { "true" } else { "false" },
                                            "aria-controls": "{panel_dom}",
                                            tabindex: if selected { "0" } else { "-1" },
                                            onclick: {
                                                let target = id.clone();
                                                move |_| open(tabs, focused, &target)
                                            },
                                            "{tab_title}"
                                        }
                                        button {
                                            r#type: "button",
                                            class: "kit-twf__tab-close",
                                            "aria-label": "Close {tab_title}",
                                            onclick: {
                                                let target = id.clone();
                                                move |_| close(tabs, focused, &target)
                                            },
                                            "×"
                                        }
                                    }
                                }
                            }
                            RunPanel {
                                run: run,
                                agent: open_agent,
                                clock: clock,
                                loading: loading,
                                handoffs: handoffs,
                                tab_id: tab_dom(&base, open_id.as_deref().unwrap_or_default()),
                                panel_id: panel_dom.clone(),
                                on_approve: on_approve,
                                on_reject: on_reject,
                                on_retry: on_retry,
                                on_open_handoff: move |target: String| open(tabs, focused, &target),
                            }
                        }
                    }
                }
            }
        }
    }
}
