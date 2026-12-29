//! Parallel work grid: one agent fans a job out to many workers, one cell per task, filling in as they complete.
//!
//! Design choice: remaining time needs `concurrency` and at least three finished items. The estimate is the mean
//! duration of finished items times the items still to do, divided by `concurrency`.
//! Design choice: `start_offset`/`end_offset` are job-clock offsets, used only for their difference.
//! Design choice: the grid is a roving-focus group; focus moves with the arrow keys, and details follow focus.
//! Browser checks: the wave on first render, sweep highlight on in-progress cells, pop on landing, details window scale.

use dioxus::prelude::*;

use crate::internal::*;

const CSS: Asset = asset!("/assets/parallel-work-grid.css");

/// Finished items needed before the remaining-time estimate appears.
pub const ESTIMATE_MIN_DONE: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemState {
    Queued,
    InProgress,
    Retrying,
    Done,
    Failed,
}

impl ItemState {
    pub fn word(self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::InProgress => "In progress",
            Self::Retrying => "Retrying",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateFilter {
    Done,
    InProgress,
    Retrying,
    Failed,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Item {
    pub item_id: String,
    pub item_label: String,
    pub item_state: ItemState,
    pub worker_name: Option<String>,
    pub start_offset: Option<f64>,
    pub end_offset: Option<f64>,
    pub item_cost: Option<f64>,
    pub attempt_count: u32,
    pub output_value: Option<String>,
    pub error_text: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub done: usize,
    pub in_progress: usize,
    pub retrying: usize,
    pub failed: usize,
    pub queued: usize,
}

pub fn counts(items: &[Item]) -> Counts {
    let mut c = Counts::default();
    for item in items {
        match item.item_state {
            ItemState::Queued => c.queued += 1,
            ItemState::InProgress => c.in_progress += 1,
            ItemState::Retrying => c.retrying += 1,
            ItemState::Done => c.done += 1,
            ItemState::Failed => c.failed += 1,
        }
    }
    c
}

pub fn total_cost(items: &[Item]) -> f64 {
    items.iter().filter_map(|i| i.item_cost).sum()
}

/// Seconds left, or `None` while hidden: no concurrency, too few finished, or nothing left to do.
pub fn remaining_secs(items: &[Item], concurrency: Option<u32>) -> Option<f64> {
    let workers = concurrency.filter(|c| *c > 0)? as f64;
    let durations: Vec<f64> = items
        .iter()
        .filter(|i| i.item_state == ItemState::Done)
        .filter_map(|i| Some(i.end_offset? - i.start_offset?))
        .collect();
    if durations.len() < ESTIMATE_MIN_DONE {
        return None;
    }
    let left = items
        .iter()
        .filter(|i| {
            matches!(
                i.item_state,
                ItemState::Queued | ItemState::InProgress | ItemState::Retrying
            )
        })
        .count();
    if left == 0 {
        return None;
    }
    let mean = durations.iter().sum::<f64>() / durations.len() as f64;
    Some(mean * left as f64 / workers)
}

/// Ids of failed items, in cell order, for "Retry failed".
pub fn retry_ids(items: &[Item]) -> Vec<String> {
    items
        .iter()
        .filter(|i| i.item_state == ItemState::Failed)
        .map(|i| i.item_id.clone())
        .collect()
}

/// Progress tenths reached: finished plus failed, out of the total.
pub fn progress_tenths(items: &[Item]) -> usize {
    if items.is_empty() {
        return 0;
    }
    let settled = items
        .iter()
        .filter(|i| matches!(i.item_state, ItemState::Done | ItemState::Failed))
        .count();
    settled * 10 / items.len()
}

impl StateFilter {
    /// The one item state this filter selects.
    pub fn state(self) -> ItemState {
        match self {
            Self::Done => ItemState::Done,
            Self::InProgress => ItemState::InProgress,
            Self::Retrying => ItemState::Retrying,
            Self::Failed => ItemState::Failed,
        }
    }
}

pub fn matches_filter(item: &Item, filter: Option<StateFilter>) -> bool {
    filter.is_none_or(|f| item.item_state == f.state())
}

/// A roving-focus key on the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridMove {
    Prev,
    Next,
    Up,
    Down,
    First,
    Last,
}

/// The cell focus lands on. Up and Down move one row of `columns` cells; the grid auto-fills, so
/// the caller measures `columns` from the rendered row, and 0 (unmeasured) steps one cell.
pub fn cell_after(index: usize, step: GridMove, columns: usize, total: usize) -> usize {
    let last = total.saturating_sub(1);
    let row = columns.max(1);
    match step {
        GridMove::Prev => index.saturating_sub(1),
        GridMove::Next => (index + 1).min(last),
        GridMove::Up => index.checked_sub(row).unwrap_or(index),
        GridMove::Down => (index + row).min(last),
        GridMove::First => 0,
        GridMove::Last => last,
    }
}

/// Cells in the grid's first row: those sharing the first cell's top edge. 0 with no browser.
fn grid_columns(base: &str, total: usize) -> usize {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            return 0;
        };
        let top = |i: usize| {
            document
                .get_element_by_id(&format!("{base}-cell-{i}"))
                .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
                .map(|el| el.offset_top())
        };
        let Some(first) = top(0) else {
            return 0;
        };
        (1..total).take_while(|&i| top(i) == Some(first)).count() + 1
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (base, total);
        0
    }
}

/// Duration of a finished or running item, in seconds, when both offsets are known.
pub fn item_duration(item: &Item) -> Option<f64> {
    Some(item.end_offset? - item.start_offset?)
}

/// Fan-out grid of job items. Hovering or focusing a cell shows its details; a click pins them.
#[component]
pub fn ParallelWorkGrid(
    job_items: Vec<Item>,
    #[props(default)] job_name: String,
    #[props(default)] concurrency: Option<u32>,
    #[props(default)] clock_offset: f64,
    #[props(default)] on_retry: Option<EventHandler<Vec<String>>>,
    #[props(default)] on_pick: Option<EventHandler<Option<Item>>>,
    #[props(default)] format_money: Option<Callback<f64, String>>,
    #[props(default = "Fan-out".to_string(), into)] heading_text: String,
    #[props(default)] heading_icon: Option<String>,
    #[props(default)] extra_class: String,
) -> Element {
    let base = use_hook(|| format!("kit-pwg-{}", next_id()));
    let mut picked = use_signal(|| None::<usize>);
    let mut focused = use_signal(|| 0usize);
    let mut filter = use_signal(|| None::<StateFilter>);
    let mut dismissed = use_signal(|| false);
    let mut engaged = use_signal(|| false);

    let c = counts(&job_items);
    let total = job_items.len();
    let complete = c.done + c.failed == total && total > 0;
    let cost = total_cost(&job_items);
    let remaining = remaining_secs(&job_items, concurrency).filter(|_| !complete);
    let retry = retry_ids(&job_items);
    let class = class_list("kit-pwg", &extra_class);
    let money = |v: f64| match format_money {
        Some(f) => f.call(v),
        None => format!("${v:.2}"),
    };
    let cost_text = money(cost);
    let remaining_text = remaining.map(|s| format!("~{:.0}s left", s));
    let counts_line = format!("{} of {total} done", c.done);
    let progress = progress_tenths(&job_items);
    let announce = format!("{progress} of 10 tenths complete");
    let detail_index = if dismissed() {
        None
    } else {
        picked().or(engaged().then(|| focused()))
    }
    .filter(|i| *i < total);
    let detail = detail_index.and_then(|i| job_items.get(i).cloned());
    let width_hint = format!("{} cells", total);
    let icon = heading_icon.clone();

    if total == 0 {
        return rsx! {
            document::Link { rel: "stylesheet", href: KIT_CSS }
            document::Link { rel: "stylesheet", href: CSS }
            section { class: "{class}", "aria-label": "{heading_text}", h2 { class: "kit-pwg__title", "{heading_text}" } }
        };
    }

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section { class: "{class}", "aria-labelledby": "{base}-title",
            header { class: "kit-pwg__head",
                if let Some(i) = icon { span { class: "kit-pwg__icon", "aria-hidden": "true", "{i}" } }
                h2 { id: "{base}-title", class: "kit-pwg__title", "{heading_text}" }
                if !job_name.is_empty() { p { class: "kit-pwg__job", "{job_name}" } }
            }
            dl { class: "kit-pwg__stats",
                div { dt { "Done" } dd { "{c.done}" } }
                div { dt { "In progress" } dd { "{c.in_progress}" } }
                div { dt { "Retrying" } dd { "{c.retrying}" } }
                if c.failed > 0 { div { dt { "Failed" } dd { "{c.failed}" } } }
                div { dt { "Cost" } dd { "{cost_text}" } }
                if let Some(r) = remaining_text.clone() { div { dt { "Remaining" } dd { "{r}" } } }
            }
            div { class: "kit-pwg__grid", role: "grid", "aria-label": "{heading_text} cells, {width_hint}",
                for (i, item) in job_items.iter().enumerate() {
                    {
                        let dim = filter().is_some_and(|f| !matches_filter(item, Some(f)));
                        let is_pick = picked() == Some(i);
                        let label = format!("{}, {}", item.item_label, item.item_state.word());
                        let dom_id = format!("{base}-cell-{i}");
                        let tab = if focused() == i { "0" } else { "-1" };
                        let delay = format!("--pwg-wave: {}ms;", (i % 40) * 12);
                        let state_attr = format!("{:?}", item.item_state);
                        let key_base = base.clone();
                        let item_click = item.clone();
                        let item_enter = item.clone();
                        rsx! {
                            button {
                                key: "{item.item_id}", id: "{dom_id}", r#type: "button", role: "gridcell",
                                class: "kit-pwg__cell", style: "{delay}", "data-state": "{state_attr}",
                                "data-dim": dim.then_some("true"), "aria-pressed": "{is_pick}", "aria-label": "{label}",
                                tabindex: "{tab}",
                                onfocus: move |_| {
                                    focused.set(i);
                                    engaged.set(true);
                                    dismissed.set(false);
                                },
                                onmouseenter: move |_| {
                                    focused.set(i);
                                    engaged.set(true);
                                    dismissed.set(false);
                                },
                                onclick: move |_| {
                                    let next = if picked() == Some(i) { None } else { Some(i) };
                                    picked.set(next);
                                    focused.set(i);
                                    dismissed.set(false);
                                    if let Some(h) = on_pick {
                                        h.call(next.map(|_| item_click.clone()));
                                    }
                                },
                                onkeydown: move |event| {
                                    let step = match event.key() {
                                        Key::ArrowRight => GridMove::Next,
                                        Key::ArrowLeft => GridMove::Prev,
                                        Key::ArrowDown => GridMove::Down,
                                        Key::ArrowUp => GridMove::Up,
                                        Key::Home => GridMove::First,
                                        Key::End => GridMove::Last,
                                        Key::Enter => {
                                            event.prevent_default();
                                            let next = if picked() == Some(i) { None } else { Some(i) };
                                            picked.set(next);
                                            dismissed.set(false);
                                            if let Some(h) = on_pick {
                                                h.call(next.map(|_| item_enter.clone()));
                                            }
                                            return;
                                        }
                                        Key::Escape => {
                                            picked.set(None);
                                            dismissed.set(true);
                                            return;
                                        }
                                        _ => return,
                                    };
                                    let next = cell_after(i, step, grid_columns(&key_base, total), total);
                                    event.prevent_default();
                                    focused.set(next);
                                    engaged.set(true);
                                    dismissed.set(false);
                                    crate::internal::focus_id(&format!("{key_base}-cell-{next}"));
                                },
                                span { class: "kit-pwg__dot", "aria-hidden": "true" }
                            }
                        }
                    }
                }
            }
            if let Some(item) = detail {
                {
                    let duration = item_duration(&item).map(|d| format!("{d:.0}s")).unwrap_or_else(|| "–".to_string());
                    let item_cost_text = item.item_cost.map(money).unwrap_or_else(|| "–".to_string());
                    let worker = item.worker_name.clone().unwrap_or_else(|| "–".to_string());
                    let attempts = (item.attempt_count >= 2).then(|| format!("Attempts: {}", item.attempt_count));
                    let outcome = item.error_text.clone().or(item.output_value.clone()).unwrap_or_default();
                    let state = item.item_state.word();
                    rsx! {
                        aside { class: "kit-pwg__details", "aria-label": "Details", "aria-live": "polite",
                            h3 { class: "kit-pwg__item", "{item.item_label}" }
                            p { class: "kit-pwg__line", "{state} · worker {worker}" }
                            p { class: "kit-pwg__line", "{duration} · {item_cost_text}" }
                            if let Some(a) = attempts { p { class: "kit-pwg__line", "{a}" } }
                            if !outcome.is_empty() { pre { class: "kit-pwg__outcome", "{outcome}" } }
                        }
                    }
                }
            }
            footer { class: "kit-pwg__foot",
                div { class: "kit-pwg__filters", role: "group", "aria-label": "Filter by state",
                    for f in [StateFilter::Done, StateFilter::InProgress, StateFilter::Retrying, StateFilter::Failed] {
                        {
                            let active = filter() == Some(f);
                            let label = f.state().word();
                            // The cells' own `data-state`, so the swatch reuses their colour.
                            let swatch = format!("{:?}", f.state());
                            rsx! {
                                button { key: "{label}", r#type: "button", class: "kit-pwg__filter", "aria-pressed": "{active}",
                                    onclick: move |_| filter.set(if active { None } else { Some(f) }),
                                    span { class: "kit-pwg__swatch", "data-state": "{swatch}", "aria-hidden": "true" }
                                    "{label}"
                                }
                            }
                        }
                    }
                }
                p { class: "kit-pwg__count", role: "status", "aria-live": "polite", "{counts_line}" }
                if !retry.is_empty() {
                    button {
                        r#type: "button", class: "kit-pwg__retry",
                        onclick: move |_| {
                            if let Some(h) = on_retry {
                                h.call(retry.clone());
                            }
                        },
                        "Retry failed"
                    }
                }
            }
            p { class: "kit-pwg__live", role: "status", "aria-live": "polite", "{announce}" }
        }
    }
}
