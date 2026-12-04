//! Step item review: opens one step of an agent run and reads it item by item. For each item the reader sees what came
//! in, what the agent did, what it produced and what went wrong, without re-running the workflow.
//!
//! Design choice: the steps are a tab list and the items a listbox. Each is one Tab stop with roving focus; arrows,
//! Home, End and Page keys move inside. The detail's controls follow in reading order, then the ask field.
//! Design choice: a separator sets the list width (pointer drag, or arrows; Shift for larger steps). The component owns
//! its sizes and clamps the list so the detail keeps a minimum width.
//! Design choice: the layout breakpoint is a container query on the root, so the component adapts to the width it is
//! given rather than the viewport. Below it the list and detail take turns.
//! Design choice: activity bars share one axis per step, scaled to the step's longest activity.
//! Design choice: the comparison diffs words. Removed words are struck through, added words marked, and each changed
//! field is announced with its old and new values.
//! Design choice: a re-run replays the step's activity rows in order when motion is allowed. The output changes when
//! the host passes new props, not when the replay ends.
//! Design choice: a streamed answer reveals a word at a time, is announced once complete, and clears the question field.
//! Design choice: "Run step" on an empty run calls `on_rerun` with no item, the same call as the header's Re-run step.
//! Not implemented: windowed rendering of long lists; every row is in the DOM.
//! Not implemented: a note for re-runs; `on_rerun` always receives `None` as the note.
//! Not implemented: the stream runs when `answer` changes; an identical answer text for a later question does not stream.
//! Browser checks: tab order (tabs, list, detail controls, ask field); arrow, Home, End and Page keys in the list;
//! separator drag and keys; phone width with no horizontal page scroll; reduced-motion replay skipped; compare diff.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::internal::{
    KIT_CSS, class_list, focus_after_frame, focus_id, next_id, sleep, use_element_width,
};

const CSS: Asset = asset!("/assets/step-item-review.css");

/// The list column's width until the reader resizes it, in CSS px.
pub const DEFAULT_LIST_WIDTH: f64 = 300.0;
/// The narrowest the list column may be.
pub const LIST_MIN_WIDTH: f64 = 220.0;
/// The narrowest the detail column may be, which bounds how wide the list can grow.
pub const DETAIL_MIN_WIDTH: f64 = 360.0;
/// The component width below which the list and detail take turns.
pub const NARROW_BELOW: f64 = 768.0;
/// The question the "Ask why" control sends for an item.
pub const WHY_QUESTION: &str = "Why did this item come out this way?";

const KEY_STEP: f64 = 16.0;
const KEY_STEP_LARGE: f64 = 64.0;
const PAGE_ROWS: isize = 5;
const WORD_MS: u32 = 90;
const REPLAY_MS: u32 = 420;
const DEFAULT_MENU: [&str; 4] = ["Runs", "Workflows", "Sheets", "Settings"];

/// Whether a step is clean or has items that need a fix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepStatus {
    Done,
    NeedsFix,
}

/// One named input value, e.g. the brief an item came in with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub value: String,
}

/// What a step produced for one item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub body: String,
    /// A size measure shown beside the body, e.g. "312 characters".
    pub size_label: String,
    /// A reason the output is not acceptable, shown as text under the body.
    pub flag: Option<String>,
}

/// One row of a step's item list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub key: String,
    pub title: String,
    pub size_label: Option<String>,
    /// When present the item needs a fix, and this text says why.
    pub flag: Option<String>,
    pub input: Vec<Field>,
    pub output: Output,
    pub previous_output: Option<Output>,
}

/// One thing the agent did during a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activity {
    pub label: String,
    pub duration_ms: u64,
    pub source: Option<String>,
    pub note: Option<String>,
    /// The reasoning behind the action; a "Why" button reveals it when present.
    pub why: Option<String>,
}

/// One tab of the run: a step, its items and what the agent did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub key: String,
    pub label: String,
    pub status: StepStatus,
    pub items: Vec<Item>,
    pub model_tag: Option<String>,
    pub activity: Vec<Activity>,
}

/// One word-level piece of a comparison.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiffPart {
    Same(String),
    Removed(String),
    Added(String),
}

/// "999 ms" below one second, "2.3 s" from one second up.
pub fn format_duration(ms: u64) -> String {
    if ms < 1_000 {
        format!("{ms} ms")
    } else {
        format!("{:.1} s", ms as f64 / 1_000.0)
    }
}

/// A bar's width in percent of the step's longest activity.
pub fn bar_percent(duration_ms: u64, longest_ms: u64) -> f64 {
    if longest_ms == 0 {
        return 0.0;
    }
    (duration_ms as f64 / longest_ms as f64 * 100.0).clamp(0.0, 100.0)
}

/// The status word a tab and a summary show.
pub fn step_status_word(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Done => "done",
        StepStatus::NeedsFix => "needs a fix",
    }
}

/// The first item that needs a fix, else the first item; the list opens on it.
pub fn default_item_key(items: &[Item]) -> Option<String> {
    items
        .iter()
        .find(|item| item.flag.is_some())
        .or_else(|| items.first())
        .map(|item| item.key.clone())
}

/// The requested step when it exists, else the first step.
pub fn resolve_step_key(steps: &[Step], requested: Option<&str>) -> Option<String> {
    requested
        .and_then(|key| steps.iter().find(|step| step.key == key))
        .or_else(|| steps.first())
        .map(|step| step.key.clone())
}

/// The accessible name of a list row: title, size, then the needs-a-fix word when flagged.
pub fn row_name(item: &Item) -> String {
    let mut name = item.title.clone();
    if let Some(size) = &item.size_label {
        name.push_str(", ");
        name.push_str(size);
    }
    if item.flag.is_some() {
        name.push_str(", needs a fix");
    }
    name
}

/// The index `delta` steps from `current`, kept inside `0..len`.
pub fn move_index(len: usize, current: usize, delta: isize) -> usize {
    if len == 0 {
        return 0;
    }
    let target = current as isize + delta;
    target.clamp(0, len as isize - 1) as usize
}

/// The list width bounds for a component of `root_width` px: the minimum, and the largest width that keeps the detail
/// at its minimum. Unmeasured (SSR, tests) the maximum is the default width plus the detail minimum.
pub fn list_width_bounds(root_width: Option<f64>) -> (f64, f64) {
    let max = match root_width {
        Some(width) => (width - DETAIL_MIN_WIDTH).max(LIST_MIN_WIDTH),
        None => DEFAULT_LIST_WIDTH + DETAIL_MIN_WIDTH,
    };
    (LIST_MIN_WIDTH, max)
}

/// `width` held inside the bounds for `root_width`.
pub fn clamp_list_width(width: f64, root_width: Option<f64>) -> f64 {
    let (min, max) = list_width_bounds(root_width);
    width.clamp(min, max)
}

/// True when the measured component is below the tablet breakpoint.
pub fn is_narrow(root_width: Option<f64>) -> bool {
    root_width.is_some_and(|width| width < NARROW_BELOW)
}

/// Names the open item's row number, so the field says which item the question is about.
pub fn ask_placeholder(row: usize, title: &str) -> String {
    format!("Ask about row {row}, {title}")
}

/// Word-level diff of two texts, in reading order. A removal is listed before the addition that replaces it.
pub fn word_diff(old: &str, new: &str) -> Vec<DiffPart> {
    let a: Vec<&str> = old.split_whitespace().collect();
    let b: Vec<&str> = new.split_whitespace().collect();
    let (n, m) = (a.len(), b.len());
    let mut lcs = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i][j] = if a[i] == b[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let mut parts = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            parts.push(DiffPart::Same(a[i].to_string()));
            i += 1;
            j += 1;
        } else if j < m && (i == n || lcs[i][j + 1] > lcs[i + 1][j]) {
            parts.push(DiffPart::Added(b[j].to_string()));
            j += 1;
        } else {
            parts.push(DiffPart::Removed(a[i].to_string()));
            i += 1;
        }
    }
    parts
}

/// The changed runs of a comparison as (old, new) pairs, for the announcement.
pub fn changed_runs(parts: &[DiffPart]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut removed: Vec<String> = Vec::new();
    let mut added: Vec<String> = Vec::new();
    for part in parts {
        match part {
            DiffPart::Same(_) => push_run(&mut out, &mut removed, &mut added),
            DiffPart::Removed(word) => removed.push(word.clone()),
            DiffPart::Added(word) => added.push(word.clone()),
        }
    }
    push_run(&mut out, &mut removed, &mut added);
    out
}

fn push_run(out: &mut Vec<(String, String)>, removed: &mut Vec<String>, added: &mut Vec<String>) {
    if !removed.is_empty() || !added.is_empty() {
        out.push((removed.join(" "), added.join(" ")));
        removed.clear();
        added.clear();
    }
}

/// The inline style that sizes an activity bar against the step's longest activity.
pub fn bar_style(duration_ms: u64, longest_ms: u64) -> String {
    format!("width: {:.1}%;", bar_percent(duration_ms, longest_ms))
}

/// Whether the viewer allows motion. Off wasm there is no media query, so motion is allowed.
fn motion_allowed() -> bool {
    #[cfg(target_arch = "wasm32")]
    return web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_none_or(|query| !query.matches());
    #[cfg(not(target_arch = "wasm32"))]
    true
}

fn item_key_now(selected: Signal<Option<String>>) -> Option<String> {
    selected.peek().clone()
}

fn step_at<'a>(data: &'a [Step], key: &str) -> Option<&'a Step> {
    data.iter().find(|step| step.key == key)
}

fn item_keys(data: &[Step], step_key: &str) -> Vec<String> {
    step_at(data, step_key)
        .map(|step| step.items.iter().map(|item| item.key.clone()).collect())
        .unwrap_or_default()
}

fn row_id(base: &str, index: usize) -> String {
    format!("{base}-row-{index}")
}

fn tab_id(base: &str, index: usize) -> String {
    format!("{base}-tab-{index}")
}

fn choose_item(
    mut selected: Signal<Option<String>>,
    mut why_open: Signal<Option<usize>>,
    mut compare: Signal<bool>,
    key: String,
) {
    selected.set(Some(key));
    why_open.set(None);
    compare.set(false);
}

/// Opens the step at `index`. The item list keeps the reader's item when the new step has one, else it opens on the
/// new step's first item.
#[allow(clippy::too_many_arguments)]
fn open_step(
    data: &[Step],
    index: usize,
    current_item: Option<String>,
    mut active: Signal<String>,
    selected: Signal<Option<String>>,
    why_open: Signal<Option<usize>>,
    compare: Signal<bool>,
) -> Option<String> {
    let step = data.get(index)?;
    active.set(step.key.clone());
    let keep = current_item.filter(|key| step.items.iter().any(|item| &item.key == key));
    let next = keep.or_else(|| step.items.first().map(|item| item.key.clone()));
    if let Some(key) = next {
        choose_item(selected, why_open, compare, key);
    }
    Some(step.key.clone())
}

/// Replays the activity rows: for each item in `plan`, each row lights in turn. `follow` moves the detail to each item.
fn start_replay(
    plan: Vec<String>,
    rows: usize,
    follow: bool,
    mut selected: Signal<Option<String>>,
    mut replay: Signal<Option<usize>>,
    mut running: Signal<bool>,
) {
    running.set(true);
    spawn(async move {
        for key in plan {
            if follow {
                selected.set(Some(key));
            }
            for row in 0..rows {
                replay.set(Some(row));
                sleep(REPLAY_MS).await;
            }
        }
        replay.set(None);
        running.set(false);
    });
}

/// Sends one question about an item and records it as the open question.
fn send_question(
    on_ask: EventHandler<(String, String, String)>,
    step_key: &str,
    item_key: Option<&str>,
    text: &str,
    mut asked: Signal<Option<(String, String)>>,
    mut revealed: Signal<usize>,
) {
    let text = text.trim();
    let Some(item_key) = item_key else {
        return;
    };
    if text.is_empty() {
        return;
    }
    on_ask.call((step_key.to_string(), item_key.to_string(), text.to_string()));
    asked.set(Some((item_key.to_string(), text.to_string())));
    revealed.set(0);
}

/// The run's step inspector: a heading, step tabs, and a two-pane panel of items and the open item's detail.
#[component]
pub fn StepItemReview(
    #[props(default = "Run".to_string(), into)] run_title: String,
    #[props(default, into)] run_stamp: String,
    #[props(default)] run_number: u32,
    #[props(default)] steps: Vec<Step>,
    #[props(default)] default_step: Option<String>,
    #[props(default)] loading: bool,
    #[props(default)] empty: bool,
    #[props(default = "Workspace".to_string(), into)] workspace: String,
    #[props(default = DEFAULT_MENU.iter().map(|s| s.to_string()).collect())] menu_entries: Vec<
        String,
    >,
    #[props(default = "Account".to_string(), into)] account_name: String,
    /// The streamed answer to the last question asked. Words reveal in order as it changes.
    #[props(default)]
    answer: Option<String>,
    #[props(default)] on_rerun: EventHandler<(String, Option<String>, Option<String>)>,
    #[props(default)] on_ask: EventHandler<(String, String, String)>,
    #[props(default)] on_navigate: EventHandler<String>,
    #[props(default, into)] class_name: String,
) -> Element {
    let base = use_hook(|| format!("kit-sir-{}", next_id()));
    let data = Rc::new(steps);
    let initial_step = resolve_step_key(&data, default_step.as_deref()).unwrap_or_default();

    let active = use_signal(move || initial_step.clone());
    let selected = use_signal(|| None::<String>);
    let mut width = use_signal(|| None::<f64>);
    let mut drag = use_signal(|| None::<(f64, f64)>);
    let mut mobile_detail = use_signal(|| false);
    let mut sidebar_open = use_signal(|| false);
    let mut why_open = use_signal(|| None::<usize>);
    let mut compare = use_signal(|| false);
    let mut draft = use_signal(String::new);
    let asked = use_signal(|| None::<(String, String)>);
    let mut revealed = use_signal(|| usize::MAX);
    let replay = use_signal(|| None::<usize>);
    let running = use_signal(|| false);
    let motion = use_signal(motion_allowed);
    let mut announce = use_signal(String::new);

    let root_width = use_element_width(base.clone());

    use_effect(use_reactive((&answer,), move |(text,)| {
        let Some(text) = text else {
            return;
        };
        if asked.peek().is_none() {
            return;
        }
        if !*motion.peek() {
            revealed.set(usize::MAX);
            draft.set(String::new());
            announce.set(format!("Answer: {text}"));
            return;
        }
        let words = text.split_whitespace().count();
        revealed.set(0);
        spawn(async move {
            for word in 1..=words {
                revealed.set(word);
                sleep(WORD_MS).await;
            }
            draft.set(String::new());
            announce.set(format!("Answer: {text}"));
        });
    }));

    let narrow = is_narrow(root_width);
    let list_width = clamp_list_width(width().unwrap_or(DEFAULT_LIST_WIDTH), root_width);
    let (list_min, list_max) = list_width_bounds(root_width);

    let step_key = resolve_step_key(&data, Some(&active())).unwrap_or_default();
    let step = step_at(&data, &step_key).cloned();
    let items: Vec<Item> = step.as_ref().map(|s| s.items.clone()).unwrap_or_default();
    let activity: Vec<Activity> = step
        .as_ref()
        .map(|s| s.activity.clone())
        .unwrap_or_default();
    let longest_ms = activity.iter().map(|a| a.duration_ms).max().unwrap_or(0);
    let keys: Vec<String> = items.iter().map(|i| i.key.clone()).collect();
    let item_key = selected()
        .filter(|key| keys.contains(key))
        .or_else(|| default_item_key(&items));
    let item_index = item_key
        .as_ref()
        .and_then(|key| keys.iter().position(|k| k == key));
    let item = item_index.map(|i| items[i].clone());
    let step_label = step.as_ref().map(|s| s.label.clone()).unwrap_or_default();
    let detail_title = item.as_ref().map(|i| i.title.clone()).unwrap_or_default();
    let active_index = data.iter().position(|s| s.key == step_key).unwrap_or(0);
    let previous_run = run_number.saturating_sub(1);
    let has_previous = item.as_ref().is_some_and(|i| i.previous_output.is_some());
    let comparing = compare() && has_previous;
    let working = replay();
    let busy = running();
    let reason = item
        .as_ref()
        .and_then(|i| i.flag.clone().or_else(|| i.output.flag.clone()));
    let root_class = class_list("kit-sir", &class_name);
    let panel_class = if narrow && mobile_detail() {
        "kit-sir__panel is-detail"
    } else {
        "kit-sir__panel"
    };
    let panel_style = format!("--kit-sir-list: {list_width}px;");
    let ask_label = item
        .as_ref()
        .map(|i| ask_placeholder(item_index.map_or(0, |n| n + 1), &i.title))
        .unwrap_or_else(|| "Ask about this item".to_string());
    let shown_answer = match (asked(), answer.as_ref()) {
        (Some((asked_item, question)), Some(text)) if Some(&asked_item) == item_key.as_ref() => {
            let count = revealed();
            let shown: Vec<&str> = text.split_whitespace().take(count).collect();
            Some((question, shown.join(" ")))
        }
        _ => None,
    };

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            id: "{base}",
            class: "{root_class}",
            "aria-labelledby": "{base}-title",
            onkeydown: {
                let base = base.clone();
                move |e: KeyboardEvent| {
                    if matches!(e.key(), Key::Escape) && narrow && mobile_detail() {
                        e.prevent_default();
                        mobile_detail.set(false);
                        if let Some(index) = item_index {
                            focus_after_frame(&row_id(&base, index));
                        }
                    }
                }
            },
            onpointermove: move |e: PointerEvent| {
                if let Some((start_x, start_width)) = drag() {
                    let x = e.client_coordinates().x;
                    width.set(Some(clamp_list_width(start_width + x - start_x, root_width)));
                }
            },
            onpointerup: move |_| drag.set(None),
            onpointercancel: move |_| drag.set(None),

            div { class: "kit-sir__shell",
                aside {
                    class: "kit-sir__side",
                    "data-open": "{sidebar_open()}",
                    button {
                        class: "kit-sir__side-toggle",
                        r#type: "button",
                        "aria-expanded": "{sidebar_open()}",
                        "aria-controls": "{base}-side",
                        onclick: move |_| sidebar_open.set(!sidebar_open()),
                        if sidebar_open() { "Fold sidebar" } else { "Open sidebar" }
                    }
                    if sidebar_open() {
                        div { id: "{base}-side", class: "kit-sir__side-body",
                            p { class: "kit-sir__workspace", dir: "auto", "{workspace}" }
                            button {
                                class: "kit-sir__menu-item",
                                r#type: "button",
                                onclick: move |_| on_navigate.call("Search".to_string()),
                                "Search"
                            }
                            nav { "aria-label": "Main menu", class: "kit-sir__menu",
                                for entry in menu_entries.iter() {
                                    button {
                                        key: "{entry}",
                                        class: "kit-sir__menu-item",
                                        r#type: "button",
                                        onclick: {
                                            let label = entry.clone();
                                            move |_| on_navigate.call(label.clone())
                                        },
                                        "{entry}"
                                    }
                                }
                            }
                            button {
                                class: "kit-sir__menu-item kit-sir__account",
                                r#type: "button",
                                onclick: {
                                    let label = account_name.clone();
                                    move |_| on_navigate.call(label.clone())
                                },
                                "{account_name}"
                            }
                        }
                    }
                }

                main { class: "kit-sir__main",
                    header { class: "kit-sir__head",
                        div { class: "kit-sir__titles",
                            h2 { id: "{base}-title", class: "kit-sir__title", dir: "auto", "{run_title}" }
                            p { class: "kit-sir__stamp", dir: "auto", "{run_stamp}" }
                        }
                        button {
                            class: "kit-sir__btn",
                            r#type: "button",
                            disabled: empty || busy || step.is_none(),
                            onclick: {
                                let key = step_key.clone();
                                let plan = item_keys(&data, &key);
                                let rows = activity.len();
                                move |_| {
                                    on_rerun.call((key.clone(), None, None));
                                    if motion() {
                                        start_replay(plan.clone(), rows, true, selected, replay, running);
                                    }
                                    announce.set("Re-run started for every item".to_string());
                                }
                            },
                            if busy { "Re-running" } else { "Re-run step" }
                        }
                    }

                    div {
                        class: "kit-sir__tabs",
                        role: "tablist",
                        "aria-label": "Steps",
                        for (index, tab) in data.iter().enumerate() {
                            button {
                                key: "{tab.key}",
                                id: "{tab_id(&base, index)}",
                                class: if tab.key == step_key { "kit-sir__tab is-open" } else { "kit-sir__tab" },
                                r#type: "button",
                                role: "tab",
                                "aria-selected": if tab.key == step_key { "true" } else { "false" },
                                "aria-controls": "{base}-panel",
                                tabindex: if tab.key == step_key { "0" } else { "-1" },
                                "aria-label": if tab.status == StepStatus::NeedsFix {
                                    format!("{}, needs a fix", tab.label)
                                } else {
                                    tab.label.clone()
                                },
                                onclick: {
                                    let data = data.clone();
                                    move |_| {
                                        open_step(&data, index, item_key_now(selected), active, selected, why_open, compare);
                                        mobile_detail.set(false);
                                    }
                                },
                                onkeydown: {
                                    let data = data.clone();
                                    let base = base.clone();
                                    move |e: KeyboardEvent| {
                                        let target = match e.key() {
                                            Key::ArrowRight => Some(index + 1),
                                            Key::ArrowLeft => Some(index.saturating_sub(1)),
                                            Key::Home => Some(0),
                                            Key::End => Some(data.len().saturating_sub(1)),
                                            _ => None,
                                        };
                                        if let Some(target) = target {
                                            e.prevent_default();
                                            let target = target.min(data.len().saturating_sub(1));
                                            open_step(&data, target, item_key_now(selected), active, selected, why_open, compare);
                                            focus_after_frame(&tab_id(&base, target));
                                        }
                                    }
                                },
                                span { dir: "auto", "{tab.label}" }
                                span { class: "kit-sir__tab-status",
                                    if tab.status == StepStatus::NeedsFix { "needs a fix" } else { "done" }
                                }
                            }
                        }
                    }

                    div {
                        id: "{base}-panel",
                        class: "{panel_class}",
                        role: "tabpanel",
                        "aria-labelledby": "{tab_id(&base, active_index)}",
                        style: "{panel_style}",
                        if step.is_none() {
                            p { class: "kit-sir__empty", "No steps in this run." }
                        } else if empty {
                            div { class: "kit-sir__empty",
                                p { "This run has not happened yet." }
                                button {
                                    class: "kit-sir__btn kit-sir__btn--primary",
                                    r#type: "button",
                                    onclick: {
                                        let key = step_key.clone();
                                        move |_| on_rerun.call((key.clone(), None, None))
                                    },
                                    "Run step"
                                }
                            }
                        } else {
                            section { class: "kit-sir__list-col", "aria-labelledby": "{base}-list-title",
                                h3 { id: "{base}-list-title", class: "kit-sir__h", dir: "auto", "{step_label}" }
                                ul {
                                    class: "kit-sir__rows",
                                    role: "listbox",
                                    "aria-labelledby": "{base}-list-title",
                                    onkeydown: {
                                        let data = data.clone();
                                        let step_key = step_key.clone();
                                        let base = base.clone();
                                        let current = item_key.clone();
                                        move |e: KeyboardEvent| {
                                            let keys = item_keys(&data, &step_key);
                                            let current_index = current
                                                .as_ref()
                                                .and_then(|c| keys.iter().position(|k| k == c))
                                                .unwrap_or(0);
                                            let target = match e.key() {
                                                Key::ArrowDown => Some(move_index(keys.len(), current_index, 1)),
                                                Key::ArrowUp => Some(move_index(keys.len(), current_index, -1)),
                                                Key::PageDown => Some(move_index(keys.len(), current_index, PAGE_ROWS)),
                                                Key::PageUp => Some(move_index(keys.len(), current_index, -PAGE_ROWS)),
                                                Key::Home => Some(0),
                                                Key::End => Some(keys.len().saturating_sub(1)),
                                                _ => None,
                                            };
                                            if let Some(target) = target {
                                                e.prevent_default();
                                                if let Some(key) = keys.get(target) {
                                                    choose_item(selected, why_open, compare, key.clone());
                                                    focus_id(&row_id(&base, target));
                                                }
                                            }
                                            let opens = matches!(e.key(), Key::Enter)
                                                || matches!(e.key(), Key::Character(ref c) if c == " ");
                                            if opens && narrow {
                                                e.prevent_default();
                                                mobile_detail.set(true);
                                                focus_after_frame(&format!("{base}-back"));
                                            }
                                        }
                                    },
                                    if loading {
                                        for n in 0..4 {
                                            li { key: "{n}", class: "kit-sir__ph kit-sir__ph--row", "aria-hidden": "true" }
                                        }
                                    } else {
                                        for (index, row) in items.iter().enumerate() {
                                            li {
                                                key: "{row.key}",
                                                id: "{row_id(&base, index)}",
                                                class: if Some(&row.key) == item_key.as_ref() { "kit-sir__row is-selected" } else { "kit-sir__row" },
                                                role: "option",
                                                "aria-selected": if Some(&row.key) == item_key.as_ref() { "true" } else { "false" },
                                                "aria-label": "{row_name(row)}",
                                                tabindex: if Some(&row.key) == item_key.as_ref() { "0" } else { "-1" },
                                                title: "{row.title}",
                                                onclick: {
                                                    let key = row.key.clone();
                                                    let base = base.clone();
                                                    move |_| {
                                                        choose_item(selected, why_open, compare, key.clone());
                                                        if narrow {
                                                            mobile_detail.set(true);
                                                            focus_after_frame(&format!("{base}-back"));
                                                        }
                                                    }
                                                },
                                                span { class: "kit-sir__row-title", dir: "auto", "{row.title}" }
                                                if let Some(size) = &row.size_label {
                                                    span { class: "kit-sir__row-size", "{size}" }
                                                }
                                                if row.flag.is_some() {
                                                    span { class: "kit-sir__badge", "Needs a fix" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            div {
                                id: "{base}-sep",
                                class: "kit-sir__sep",
                                role: "separator",
                                tabindex: "0",
                                "aria-orientation": "vertical",
                                "aria-label": "Resize item list",
                                "aria-valuemin": "{list_min}",
                                "aria-valuemax": "{list_max}",
                                "aria-valuenow": "{list_width}",
                                onpointerdown: move |e: PointerEvent| {
                                    drag.set(Some((e.client_coordinates().x, list_width)));
                                },
                                ondoubleclick: move |_| width.set(None),
                                onkeydown: move |e: KeyboardEvent| {
                                    let step_size = if e.modifiers().shift() { KEY_STEP_LARGE } else { KEY_STEP };
                                    let next = match e.key() {
                                        Key::ArrowLeft => Some(list_width - step_size),
                                        Key::ArrowRight => Some(list_width + step_size),
                                        Key::Home => Some(list_min),
                                        Key::End => Some(list_max),
                                        _ => None,
                                    };
                                    if let Some(next) = next {
                                        e.prevent_default();
                                        width.set(Some(clamp_list_width(next, root_width)));
                                    }
                                },
                            }

                            section { class: "kit-sir__detail", "aria-labelledby": "{base}-detail-title",
                                div { class: "kit-sir__detail-head",
                                    if narrow {
                                        button {
                                            id: "{base}-back",
                                            class: "kit-sir__btn kit-sir__back",
                                            r#type: "button",
                                            onclick: {
                                                let base = base.clone();
                                                move |_| {
                                                    mobile_detail.set(false);
                                                    if let Some(index) = item_index {
                                                        focus_after_frame(&row_id(&base, index));
                                                    }
                                                }
                                            },
                                            "Back to items"
                                        }
                                    }
                                    h3 { id: "{base}-detail-title", class: "kit-sir__h", dir: "auto",
                                        if loading { "Loading" } else { "{detail_title}" }
                                    }
                                }

                                if let Some(item) = item.clone() {
                                    section { class: "kit-sir__region", "aria-labelledby": "{base}-in",
                                        h4 { id: "{base}-in", class: "kit-sir__sub", "Input" }
                                        if loading {
                                            div { class: "kit-sir__ph kit-sir__ph--line", "aria-hidden": "true" }
                                            div { class: "kit-sir__ph kit-sir__ph--line kit-sir__ph--short", "aria-hidden": "true" }
                                        } else {
                                            dl { class: "kit-sir__fields",
                                                for field in item.input.iter() {
                                                    div { key: "{field.name}", class: "kit-sir__field",
                                                        dt { "{field.name}" }
                                                        dd {
                                                            dir: "auto",
                                                            if field.value.is_empty() { span { class: "kit-sir__empty-value", "Empty" } } else { "{field.value}" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    section { class: "kit-sir__region", "aria-labelledby": "{base}-did",
                                        div { class: "kit-sir__sub-row",
                                            h4 { id: "{base}-did", class: "kit-sir__sub", "What the agent did" }
                                            if let Some(tag) = step.as_ref().and_then(|s| s.model_tag.clone()) {
                                                span { class: "kit-sir__model", "{tag}" }
                                            }
                                        }
                                        if loading {
                                            for n in 0..3 {
                                                div { key: "{n}", class: "kit-sir__ph kit-sir__ph--line", "aria-hidden": "true" }
                                            }
                                        } else {
                                            ol { class: "kit-sir__acts",
                                                for (row, act) in activity.iter().enumerate() {
                                                    li {
                                                        key: "{row}",
                                                        class: if working == Some(row) { "kit-sir__act is-working" } else { "kit-sir__act" },
                                                        div { class: "kit-sir__act-top",
                                                            span { class: "kit-sir__act-label", dir: "auto", "{act.label}" }
                                                            span { class: "kit-sir__act-dur", "{format_duration(act.duration_ms)}" }
                                                            if working == Some(row) {
                                                                span { class: "kit-sir__live", "aria-hidden": "true" }
                                                            }
                                                        }
                                                        span {
                                                            class: "kit-sir__bar",
                                                            "aria-hidden": "true",
                                                            span {
                                                                class: "kit-sir__bar-fill",
                                                                style: "{bar_style(act.duration_ms, longest_ms)}",
                                                            }
                                                        }
                                                        if let Some(source) = &act.source {
                                                            p { class: "kit-sir__act-src", dir: "auto", "{source}" }
                                                        }
                                                        if let Some(note) = &act.note {
                                                            p { class: "kit-sir__act-note", dir: "auto", "{note}" }
                                                        }
                                                        if act.why.is_some() {
                                                            button {
                                                                id: "{base}-why-{row}",
                                                                class: "kit-sir__why",
                                                                r#type: "button",
                                                                "aria-expanded": if why_open() == Some(row) { "true" } else { "false" },
                                                                "aria-controls": "{base}-why-text-{row}",
                                                                "aria-label": "Why: {act.label}",
                                                                onclick: move |_| {
                                                                    if why_open() == Some(row) {
                                                                        why_open.set(None);
                                                                    } else {
                                                                        why_open.set(Some(row));
                                                                    }
                                                                },
                                                                "Why"
                                                            }
                                                            if why_open() == Some(row) {
                                                                if let Some(reason) = &act.why {
                                                                    p { id: "{base}-why-text-{row}", class: "kit-sir__why-text", dir: "auto", "{reason}" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    section { class: "kit-sir__region", "aria-labelledby": "{base}-out",
                                        div { class: "kit-sir__sub-row",
                                            h4 { id: "{base}-out", class: "kit-sir__sub", "Output" }
                                            button {
                                                class: "kit-sir__btn kit-sir__btn--quiet",
                                                r#type: "button",
                                                disabled: !has_previous || loading,
                                                "aria-pressed": "{comparing}",
                                                onclick: move |_| compare.set(!compare()),
                                                if comparing { "Current output" } else { "Compare with run {previous_run}" }
                                            }
                                        }
                                        if loading {
                                            div { class: "kit-sir__ph kit-sir__ph--block", "aria-hidden": "true" }
                                        } else if comparing {
                                            if let Some(previous) = item.previous_output.clone() {
                                                div { class: "kit-sir__compare",
                                                    p { class: "kit-sir__body", dir: "auto",
                                                        for part in word_diff(&previous.body, &item.output.body) {
                                                            match part {
                                                                DiffPart::Same(word) => rsx! { span { "{word} " } },
                                                                DiffPart::Removed(word) => rsx! { del { class: "kit-sir__del", "{word} " } },
                                                                DiffPart::Added(word) => rsx! { ins { class: "kit-sir__ins", "{word} " } },
                                                            }
                                                        }
                                                    }
                                                    p { class: "kit-sir__size", "Previous run {previous_run}: {previous.size_label}; now {item.output.size_label}" }
                                                    for (old, new) in changed_runs(&word_diff(&previous.body, &item.output.body)) {
                                                        p { class: "kit-sr", "Changed from {old} to {new}" }
                                                    }
                                                }
                                            }
                                        } else {
                                            p { class: "kit-sir__body", dir: "auto", "{item.output.body}" }
                                            p { class: "kit-sir__size", "{item.output.size_label}" }
                                        }
                                        if let Some(reason) = reason.clone() {
                                            if !loading {
                                                p { class: "kit-sir__flag", dir: "auto", "Needs a fix: {reason}" }
                                            }
                                        }
                                        div { class: "kit-sir__actions",
                                            button {
                                                class: "kit-sir__btn",
                                                r#type: "button",
                                                disabled: loading,
                                                onclick: {
                                                    let key = step_key.clone();
                                                    let item_key = item_key.clone();
                                                    move |_| {
                                                        draft.set(WHY_QUESTION.to_string());
                                                        send_question(on_ask, &key, item_key.as_deref(), WHY_QUESTION, asked, revealed);
                                                    }
                                                },
                                                "Ask why"
                                            }
                                            button {
                                                class: "kit-sir__btn",
                                                r#type: "button",
                                                disabled: loading || busy,
                                                onclick: {
                                                    let key = step_key.clone();
                                                    let item_key = item_key.clone();
                                                    let rows = activity.len();
                                                    move |_| {
                                                        if let Some(item_key) = item_key.clone() {
                                                            on_rerun.call((key.clone(), Some(item_key.clone()), None));
                                                            if motion() {
                                                                start_replay(vec![item_key], rows, false, selected, replay, running);
                                                            }
                                                            announce.set("Re-run started for this item".to_string());
                                                        }
                                                    }
                                                },
                                                "Re-run"
                                            }
                                        }
                                    }

                                    form {
                                        class: "kit-sir__ask",
                                        onsubmit: {
                                            let key = step_key.clone();
                                            let item_key = item_key.clone();
                                            move |e: FormEvent| {
                                                e.prevent_default();
                                                let text = draft();
                                                send_question(on_ask, &key, item_key.as_deref(), &text, asked, revealed);
                                            }
                                        },
                                        label { class: "kit-sr", r#for: "{base}-ask", "Question about this item" }
                                        input {
                                            id: "{base}-ask",
                                            class: "kit-sir__field-input",
                                            r#type: "text",
                                            placeholder: "{ask_label}",
                                            value: "{draft}",
                                            oninput: move |e| draft.set(e.value()),
                                        }
                                        button { class: "kit-sir__btn kit-sir__btn--primary", r#type: "submit", "Ask" }
                                    }

                                    if let Some((question, text)) = shown_answer.clone() {
                                        div { class: "kit-sir__qa",
                                            p { class: "kit-sir__q", dir: "auto", "{question}" }
                                            p { class: "kit-sir__a", dir: "auto",
                                                span { class: "kit-sir__mark", "aria-hidden": "true" }
                                                "{text}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p { class: "kit-sr", role: "status", "aria-live": "polite", "{announce}" }
        }
    }
}
