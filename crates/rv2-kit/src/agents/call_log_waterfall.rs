//! Call log waterfall: each model completion and tool call an agent run made,
//! one row per call, with a bar on a shared run clock. A viewer sees which call
//! was slow, which failed, which was retried and how calls overlapped. Opening a
//! row shows its request, response and earlier attempts.
//!
//! Design choice: the list is a treegrid with one tab stop, on the active row.
//! Rows are the focus unit, so arrows move between rows, not between cells.
//! Design choice: rows render only inside a window around the scroll offset.
//! Rows have a fixed height (`ROW_H`, mirrored in the stylesheet), so no row is
//! measured.
//! Design choice: with no selection and a live run the bar scale covers the last
//! minute of the run clock; earlier calls leave at the left edge and clip.
//! Design choice: `open_id` controls the open row whenever it is passed; an
//! empty string means controlled and closed.
//! Design choice: the filter is a `SegmentedControl` in radio form. The details
//! tabs are local, so each panel can name the tab that labels it.
//! Not implemented: arrow keys between cells; a name tooltip on keyboard focus
//! (`title` shows on hover only); a quieter announcement for each call's status
//! change (only the failed count is announced).
//! Browser checks: filter counts and footer follow the filter; elapsed figures
//! of running calls grow and stop at `end`; drag and Shift+arrow on the overview
//! pick and resize a range, Escape clears it; Down arrow with details open moves
//! the details to the focused row; Escape returns focus to the open row; the
//! list follows new calls until scrolled up; a 500-call run renders about 20
//! rows; the copy buttons copy the text as shown; the agent column and then the
//! size column leave at their container widths; the footer keeps one line at
//! phone width; reduced motion stops the shimmer, the edge pulse and the slide.

use std::rc::Rc;

use dioxus::prelude::*;
use rv2_affect::segmented_control::{SegmentSize, SegmentedControl};
use rv2_affect::tooltip::Tooltip;

use crate::internal::{
    KIT_CSS, class_list, focus_after_frame, next_id, sleep, use_element_width, use_now_ms,
};

mod details;
mod logic;

use details::CallDetails;
pub use logic::*;

const CSS: Asset = asset!("/assets/call-log-waterfall.css");

/// Row height in px. Mirrors `.kit-cw__row` in the stylesheet.
const ROW_H: f64 = 40.0;
/// Rows rendered beyond the visible height, above and below.
const OVERSCAN: usize = 4;
/// Interval of the component's own run clock.
const CLOCK_TICK_MS: u32 = 250;
/// Distance from the bottom, px, within which the list still follows new calls.
const FOLLOW_SLACK_PX: f64 = 8.0;
/// A drag shorter than this share of the run is a click.
const DRAG_MIN_SHARE: f64 = 0.01;
const LEGEND: &str = "Queued: hatched. Waiting for the first token: violet. Active: blue. A failed call ends in a red mark. Retries are ticks ahead of the final attempt.";

/// Scroll top, client height and scroll height of the element `id`, in px.
fn metrics(id: &str) -> Option<(f64, f64, f64)> {
    #[cfg(target_arch = "wasm32")]
    return element(id).map(|el| {
        (
            f64::from(el.scroll_top()),
            f64::from(el.client_height()),
            f64::from(el.scroll_height()),
        )
    });
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = id;
        None
    }
}

fn set_scroll_top(id: &str, top: f64) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(el) = element(id) {
            el.set_scroll_top(top.round() as i32);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (id, top);
}

/// Scrolls the list so the row at `position` in the visible order is in view.
fn reveal_row(list_id: &str, position: usize) {
    let Some((top, client, _)) = metrics(list_id) else {
        return;
    };
    let row_top = position as f64 * ROW_H;
    if row_top < top {
        set_scroll_top(list_id, row_top);
    } else if row_top + ROW_H > top + client {
        set_scroll_top(list_id, row_top + ROW_H - client);
    }
}

fn scroll_to_end(list_id: &str) {
    if let Some((_, _, height)) = metrics(list_id) {
        set_scroll_top(list_id, height);
    }
}

#[cfg(target_arch = "wasm32")]
fn element(id: &str) -> Option<web_sys::Element> {
    web_sys::window()?.document()?.get_element_by_id(id)
}

/// Shared open state of the list. Uncontrolled, it lives in `local`.
#[derive(Clone, Copy)]
struct OpenCtl {
    local: Signal<String>,
    controlled: bool,
    on_change: Option<EventHandler<OpenChange>>,
}

impl OpenCtl {
    fn set(self, calls: &[Call], id: &str, open: bool) {
        if !self.controlled {
            let mut local = self.local;
            local.set(if open { id.to_string() } else { String::new() });
        }
        if let Some(handler) = self.on_change {
            handler.call(OpenChange {
                id: id.to_string(),
                open,
                call: calls.iter().find(|c| c.id == id).cloned(),
            });
        }
    }
}

fn end_drag(mut drag: Signal<Option<u64>>, mut range: Signal<Option<(u64, u64)>>, total: u64) {
    drag.set(None);
    if let Some((from, to)) = range()
        && (to - from) as f64 <= total as f64 * DRAG_MIN_SHARE
    {
        range.set(None);
    }
}

/// Everything a row needs from the frame it is drawn in.
struct Frame<'a> {
    now: u64,
    domain: (u64, u64),
    base: &'a str,
    mounted: &'a [String],
    tab_stop: Option<usize>,
    open: Option<usize>,
}

/// A row as drawn. Strings are final; the component only places them.
#[derive(Clone)]
struct RowView {
    id: String,
    idx: usize,
    pos: usize,
    row_index: String,
    dom_id: String,
    label: String,
    name: String,
    detail: Option<String>,
    icon: Option<Element>,
    kind_key: &'static str,
    kind_word: &'static str,
    status_key: &'static str,
    glyph: &'static str,
    agent: String,
    agent_style: String,
    agent_active: bool,
    size: String,
    time: String,
    running: bool,
    segments: Vec<(&'static str, String)>,
    fail: Option<String>,
    ticks: Vec<String>,
    edge: Option<String>,
    tab_stop: bool,
    open: bool,
    fresh: bool,
}

fn row_view(calls: &[Call], agents: &[Agent], idx: usize, pos: usize, frame: &Frame) -> RowView {
    let call = &calls[idx];
    let bar = bar_view(call, frame.now, frame.domain);
    let agent = agent_name(agents, &call.agent);
    let segments: Vec<(&'static str, String)> = bar
        .segments
        .iter()
        .map(|s| {
            (
                s.phase.key(),
                format!("left: {:.2}%; width: {:.2}%", s.left, s.width),
            )
        })
        .collect();
    RowView {
        id: call.id.clone(),
        idx,
        pos,
        row_index: (pos + 2).to_string(),
        dom_id: format!("{}-r{idx}", frame.base),
        label: row_label(call, &agent, frame.now),
        name: call.name.clone(),
        detail: call.detail.clone(),
        icon: call.icon.clone(),
        kind_key: kind_key(call.kind),
        kind_word: match call.kind {
            CallKind::Llm => "LLM",
            CallKind::Tool => "Tool",
        },
        status_key: status_word(call.status),
        glyph: status_glyph(call.status),
        agent_active: calls
            .iter()
            .any(|c| c.agent == call.agent && c.status == CallStatus::Running),
        agent_style: agent_style(agents, &call.agent),
        agent,
        size: size_text(call),
        time: elapsed_text(call, frame.now),
        running: call.status == CallStatus::Running,
        segments,
        fail: bar.fail_at.map(|p| format!("left: {p:.2}%")),
        ticks: bar
            .retry_at
            .iter()
            .map(|p| format!("left: {p:.2}%"))
            .collect(),
        edge: bar.edge_at.map(|p| format!("left: {p:.2}%")),
        tab_stop: frame.tab_stop == Some(idx),
        open: frame.open == Some(idx),
        fresh: !frame.mounted.contains(&call.id),
    }
}

/// A list of model and tool calls from one agent run, each with a bar on the
/// run clock, filters, search, sorting, an overview to select a time range, and
/// a details panel for the open call.
#[component]
pub fn CallLogWaterfall(
    calls: Vec<Call>,
    #[props(default)] agents: Vec<Agent>,
    /// The run clock in ms. Without it the run clock comes from `started_at`, else the component's own clock.
    #[props(default)]
    now: Option<u64>,
    /// Epoch ms of the run start. Used only when `now` is absent.
    #[props(default)]
    started_at: Option<u64>,
    /// Defaults to true while any call is queued or running.
    #[props(default)]
    live: Option<bool>,
    #[props(default, into)] open_id: Option<String>,
    #[props(default, into)] default_open_id: Option<String>,
    #[props(default)] on_open_change: Option<EventHandler<OpenChange>>,
    /// Rows visible before the list scrolls.
    #[props(default = 12)]
    rows: usize,
    #[props(default = "Calls".to_string(), into)] title: String,
    #[props(default)] class_name: String,
) -> Element {
    let uid = use_hook(next_id);
    let base = format!("kit-cw-{uid}");
    let list_id = format!("{base}-list");
    let track_id = format!("{base}-track");
    let heading_id = format!("{base}-title");
    let search_id = format!("{base}-search");
    let rows = rows.max(1);
    let list_h = rows as f64 * ROW_H;
    let mounted = use_hook(|| Rc::new(calls.iter().map(|c| c.id.clone()).collect::<Vec<_>>()));

    let wall = use_now_ms(None, CLOCK_TICK_MS);
    let is_live = live.unwrap_or_else(|| calls.iter().any(is_active));
    let own_clock = now.is_none() && started_at.is_none();
    let mut own = use_signal(|| latest_time(&calls));
    let mut live_flag = use_signal(|| is_live);
    use_effect(use_reactive((&is_live,), move |(v,)| live_flag.set(v)));
    use_future(move || async move {
        if !cfg!(target_arch = "wasm32") {
            return;
        }
        loop {
            sleep(CLOCK_TICK_MS).await;
            if own_clock && *live_flag.peek() {
                let next = *own.peek() + u64::from(CLOCK_TICK_MS);
                own.set(next);
            }
        }
    });
    let now = match (now, started_at) {
        (Some(now), _) => now,
        (None, Some(started)) => wall.saturating_sub(started),
        (None, None) => own(),
    };

    let calls = Rc::new(calls);
    let agents = Rc::new(agents);
    let mut range = use_signal(|| None::<(u64, u64)>);
    let mut drag = use_signal(|| None::<u64>);
    let mut filter = use_signal(|| Filter::All);
    let mut query = use_signal(String::new);
    let mut sort = use_signal(|| None::<(SortKey, SortDir)>);
    let mut focus_row = use_signal(|| None::<usize>);
    let local_open = use_signal(|| default_open_id.clone().unwrap_or_default());
    let mut tab = use_signal(|| DetailTab::Request);
    let mut scroll_top = use_signal(|| 0.0_f64);
    let mut following = use_signal(|| true);
    let mut seen_failed = use_signal(|| failed_count(&calls));
    let mut announce = use_signal(String::new);
    let track_w = use_element_width(track_id.clone());

    let controlled = open_id.is_some();
    let open_key = open_id.clone().unwrap_or_else(|| local_open());
    let open_key = (!open_key.is_empty()).then_some(open_key);
    let ctl = OpenCtl {
        local: local_open,
        controlled,
        on_change: on_open_change,
    };
    let dom_row = move |idx: usize| format!("kit-cw-{uid}-r{idx}");

    let cur_range = range();
    let filter_now = filter();
    let sort_now = sort();
    let query_text = query();
    let needle = query_text.trim().to_lowercase();
    let domain = scale_domain(&calls, now, is_live, cur_range);
    let total = run_end(&calls, now).max(1);
    let order = Rc::new(visible_order(
        &calls, &agents, now, filter_now, &needle, cur_range, sort_now,
    ));
    let visible: Vec<&Call> = order.iter().map(|&i| &calls[i]).collect();
    let visible_failed = visible
        .iter()
        .filter(|c| c.status == CallStatus::Failed)
        .count();
    let tokens = total_tokens(visible.iter().copied());
    let failed_total = failed_count(&calls);
    let selected_count = cur_range.map(|r| calls.iter().filter(|c| overlaps(c, now, r)).count());
    let any_running = calls.iter().any(|c| c.status == CallStatus::Running);

    let follow_id = list_id.clone();
    use_effect(use_reactive(
        (&calls.len(), &is_live),
        move |(_, live_now)| {
            if live_now && *following.peek() {
                scroll_to_end(&follow_id);
            }
        },
    ));
    use_effect(use_reactive((&failed_total,), move |(n,)| {
        if *seen_failed.peek() != n {
            seen_failed.set(n);
            announce.set(failed_announcement(n));
        }
    }));

    let first = ((scroll_top() / ROW_H).floor().max(0.0) as usize)
        .saturating_sub(OVERSCAN)
        .min(order.len());
    let last = (first + rows + 2 * OVERSCAN).min(order.len());
    let tab_stop = focus_row()
        .filter(|i| order.contains(i))
        .or_else(|| order.first().copied());
    let open_idx = open_key
        .as_ref()
        .and_then(|key| calls.iter().position(|c| &c.id == key));
    let frame = Frame {
        now,
        domain,
        base: &base,
        mounted: &mounted,
        tab_stop,
        open: open_idx,
    };
    let views: Vec<RowView> = (first..last)
        .map(|pos| row_view(&calls, &agents, order[pos], pos, &frame))
        .collect();

    let (sel_full, sel_style) = match cur_range {
        Some((from, to)) => (
            "false",
            format!(
                "left: {:.3}%; width: {:.3}%",
                from as f64 / total as f64 * 100.0,
                (to - from) as f64 / total as f64 * 100.0
            ),
        ),
        None => ("true", "left: 0%; width: 100%".to_string()),
    };
    let strip_text = match selected_count {
        Some(n) => format!("{n} of {} calls in selection", calls.len()),
        None => format!("{} across the run", plural(calls.len(), "call", "calls")),
    };
    let scale_mid = format_duration(total / 2);
    let scale_end = format_duration(total);
    let run_text = format!("Run {}", format_duration(run_end(&calls, now)));
    let visible_text = plural(order.len(), "call", "calls");
    let failed_text = format!("{visible_failed} failed");
    let failed_class = if visible_failed > 0 {
        "kit-cw__stat kit-cw__stat--fault"
    } else {
        "kit-cw__stat"
    };
    let token_text = tokens.map(|t| format!("{} tokens", abbreviate(t)));
    let sub_text = plural(calls.len(), "call", "calls");
    let row_count_attr = (order.len() + 1).to_string();
    let pad_top = format!("height: {}px", first as f64 * ROW_H);
    let pad_bottom = format!("height: {}px", (order.len() - last) as f64 * ROW_H);
    let glyph_name = sort_glyph(sort_now, SortKey::Name);
    let glyph_size = sort_glyph(sort_now, SortKey::Size);
    let glyph_time = sort_glyph(sort_now, SortKey::Time);
    let details_attr = open_idx.map(|_| "true");
    let details_call = open_idx.map(|idx| calls[idx].clone());
    let details_agent = details_call
        .as_ref()
        .map(|c| agent_name(&agents, &c.agent))
        .unwrap_or_default();
    let details_dom = open_idx.map(dom_row);
    let details_now = now;
    let details_base = format!("{base}-details");
    let list_scroll_id = list_id.clone();
    let list_key_id = list_id.clone();
    let root_calls = calls.clone();
    let root_open = open_key.clone();
    let close_calls = calls.clone();
    let close_key = open_key.clone();
    let close_dom = details_dom.clone();
    let row_count_for_keys = rows;

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class: class_list("kit-cw", &class_name),
            "aria-labelledby": "{heading_id}",
            onkeydown: move |event: KeyboardEvent| {
                if event.key() != Key::Escape {
                    return;
                }
                let Some(key) = root_open.clone() else {
                    return;
                };
                event.prevent_default();
                if let Some(idx) = root_calls.iter().position(|c| c.id == key) {
                    ctl.set(&root_calls, &key, false);
                    focus_after_frame(&dom_row(idx));
                }
            },
            header { class: "kit-cw__head",
                h2 { id: "{heading_id}", class: "kit-cw__heading", "{title}" }
                p { class: "kit-cw__sub", "{sub_text}" }
            }
            div { class: "kit-cw__strip",
                div {
                    id: "{track_id}",
                    class: "kit-cw__strip-track",
                    role: "group",
                    tabindex: "0",
                    "aria-label": "Run overview. Arrow keys pick a time range, Shift with an arrow resizes it, Escape clears it.",
                    onpointerdown: move |event: PointerEvent| {
                        if let Some(width) = track_w {
                            drag.set(Some(x_to_ms(event.element_coordinates().x, width, total)));
                        }
                    },
                    onpointermove: move |event: PointerEvent| {
                        let (Some(width), Some(anchor)) = (track_w, drag()) else {
                            return;
                        };
                        let here = x_to_ms(event.element_coordinates().x, width, total);
                        let (from, to) = ordered(anchor, here);
                        range.set(Some((from, to)));
                    },
                    onpointerup: move |_| end_drag(drag, range, total),
                    onpointerleave: move |_| end_drag(drag, range, total),
                    onkeydown: move |event: KeyboardEvent| match event.key() {
                        Key::ArrowRight | Key::ArrowLeft => {
                            event.prevent_default();
                            let dir = if event.key() == Key::ArrowRight { 1 } else { -1 };
                            let next = step_range(range(), total, dir, event.modifiers().shift());
                            range.set(Some(next));
                        }
                        Key::Escape => {
                            event.stop_propagation();
                            range.set(None);
                        }
                        _ => {}
                    },
                    span { class: "kit-cw__strip-run", "aria-hidden": "true" }
                    span {
                        class: "kit-cw__strip-sel",
                        "aria-hidden": "true",
                        "data-full": sel_full,
                        style: "{sel_style}",
                    }
                }
                div { class: "kit-cw__scale", "aria-hidden": "true",
                    span { "0" }
                    span { "{scale_mid}" }
                    span { "{scale_end}" }
                }
                p { class: "kit-cw__strip-meta", "{strip_text}" }
            }
            div { class: "kit-cw__controls",
                SegmentedControl {
                    aria_label: "Filter calls",
                    size: SegmentSize::Sm,
                    value: filter_now.key().to_string(),
                    on_change: move |key: String| {
                        if let Some(next) = Filter::from_key(&key) {
                            filter.set(next);
                            focus_row.set(None);
                        }
                    },
                    options: filter_options(&calls),
                }
                input {
                    id: "{search_id}",
                    class: "kit-cw__search",
                    r#type: "search",
                    placeholder: "Search name, detail or agent",
                    "aria-label": "Search calls",
                    value: "{query_text}",
                    oninput: move |event: FormEvent| query.set(event.value()),
                }
            }
            div { class: "kit-cw__body", "data-details": details_attr,
                div {
                    class: "kit-cw__table",
                    role: "treegrid",
                    "aria-label": "{title}",
                    "aria-rowcount": "{row_count_attr}",
                    "aria-colcount": "6",
                    div { class: "kit-cw__row kit-cw__row--head", role: "row",
                        span { class: "kit-cw__cell kit-cw__c--status", role: "columnheader", "Status" }
                        span {
                            class: "kit-cw__cell kit-cw__c--name",
                            role: "columnheader",
                            "aria-sort": sort_attr(sort_now, SortKey::Name),
                            button {
                                r#type: "button",
                                class: "kit-cw__sort",
                                onclick: move |_| {
                                    let next = next_sort(sort(), SortKey::Name);
                                    sort.set(next);
                                },
                                "Name"
                                span { "aria-hidden": "true", "{glyph_name}" }
                            }
                        }
                        span { class: "kit-cw__cell kit-cw__c--agent", role: "columnheader", "Agent" }
                        span {
                            class: "kit-cw__cell kit-cw__c--size",
                            role: "columnheader",
                            "aria-sort": sort_attr(sort_now, SortKey::Size),
                            button {
                                r#type: "button",
                                class: "kit-cw__sort",
                                onclick: move |_| {
                                    let next = next_sort(sort(), SortKey::Size);
                                    sort.set(next);
                                },
                                "Size"
                                span { "aria-hidden": "true", "{glyph_size}" }
                            }
                        }
                        span {
                            class: "kit-cw__cell kit-cw__c--time",
                            role: "columnheader",
                            "aria-sort": sort_attr(sort_now, SortKey::Time),
                            button {
                                r#type: "button",
                                class: "kit-cw__sort",
                                onclick: move |_| {
                                    let next = next_sort(sort(), SortKey::Time);
                                    sort.set(next);
                                },
                                "Time"
                                span { "aria-hidden": "true", "{glyph_time}" }
                            }
                        }
                        span { class: "kit-cw__cell kit-cw__c--bar", role: "columnheader",
                            Tooltip { content: LEGEND,
                                span { class: "kit-cw__legend", tabindex: "0", "Waterfall" }
                            }
                        }
                    }
                    div {
                        class: "kit-cw__groups",
                        id: "{list_id}",
                        role: "rowgroup",
                        style: "height: {list_h}px",
                        onscroll: move |_| {
                            if let Some((top, client, height)) = metrics(&list_scroll_id) {
                                scroll_top.set(top);
                                following.set(top + client >= height - FOLLOW_SLACK_PX);
                            }
                        },
                        if order.is_empty() {
                            div { class: "kit-cw__empty",
                                if calls.is_empty() {
                                    p { "No calls yet. Calls appear here as the run makes them." }
                                } else {
                                    p { "No calls match the current filter." }
                                    button {
                                        r#type: "button",
                                        class: "kit-cw__clear",
                                        onclick: move |_| {
                                            filter.set(Filter::All);
                                            query.set(String::new());
                                            range.set(None);
                                        },
                                        "Clear filter"
                                    }
                                }
                            }
                        }
                        div { class: "kit-cw__pad", "aria-hidden": "true", style: "{pad_top}" }
                        for view in views {
                            div {
                                class: "kit-cw__row",
                                id: "{view.dom_id}",
                                role: "row",
                                tabindex: if view.tab_stop { "0" } else { "-1" },
                                "aria-rowindex": "{view.row_index}",
                                "aria-label": "{view.label}",
                                "data-status": view.status_key,
                                "data-open": view.open.then_some("true"),
                                "data-new": view.fresh.then_some("true"),
                                onclick: {
                                    let id = view.id.clone();
                                    let calls = calls.clone();
                                    let idx = view.idx;
                                    move |_| {
                                        focus_row.set(Some(idx));
                                        ctl.set(&calls, &id, true);
                                    }
                                },
                                onfocus: {
                                    let idx = view.idx;
                                    move |_| focus_row.set(Some(idx))
                                },
                                onkeydown: {
                                    let calls = calls.clone();
                                    let order = order.clone();
                                    let list_key_id = list_key_id.clone();
                                    let id = view.id.clone();
                                    let pos = view.pos;
                                    let idx = view.idx;
                                    let details_open = open_key.is_some();
                                    move |event: KeyboardEvent| {
                                        let key = event.key();
                                        let len = order.len();
                                        if key == Key::Enter || key == Key::Character(" ".into()) {
                                            event.prevent_default();
                                            focus_row.set(Some(idx));
                                            ctl.set(&calls, &id, true);
                                            return;
                                        }
                                        let next = match key {
                                            Key::ArrowDown => (pos + 1 < len).then_some(pos + 1),
                                            Key::ArrowUp => pos.checked_sub(1),
                                            Key::Home => Some(0),
                                            Key::End => len.checked_sub(1),
                                            Key::PageDown => len.checked_sub(1).map(|last| (pos + row_count_for_keys).min(last)),
                                            Key::PageUp => Some(pos.saturating_sub(row_count_for_keys)),
                                            _ => None,
                                        };
                                        let Some(next) = next else {
                                            return;
                                        };
                                        event.prevent_default();
                                        let next_idx = order[next];
                                        focus_row.set(Some(next_idx));
                                        reveal_row(&list_key_id, next);
                                        if details_open {
                                            ctl.set(&calls, &calls[next_idx].id, true);
                                        }
                                        focus_after_frame(&dom_row(next_idx));
                                    }
                                },
                                span { class: "kit-cw__cell kit-cw__c--status", role: "gridcell",
                                    span { class: "kit-cw__status", "aria-hidden": "true", "data-status": view.status_key, "{view.glyph}" }
                                }
                                span { class: "kit-cw__cell kit-cw__c--name", role: "gridcell",
                                    span { class: "kit-cw__name-line",
                                        if let Some(icon) = view.icon.clone() {
                                            span { class: "kit-cw__icon", "aria-hidden": "true", {icon} }
                                        }
                                        span { class: "kit-cw__name", title: "{view.name}", "{view.name}" }
                                        span { class: "kit-cw__kind", "data-kind": view.kind_key, "aria-hidden": "true", "{view.kind_word}" }
                                    }
                                    if let Some(detail) = view.detail.clone() {
                                        span { class: "kit-cw__detail", title: "{detail}", "{detail}" }
                                    }
                                }
                                span { class: "kit-cw__cell kit-cw__c--agent", role: "gridcell",
                                    span {
                                        class: "kit-cw__agent-mark",
                                        "aria-hidden": "true",
                                        "data-active": view.agent_active.then_some("true"),
                                        style: "{view.agent_style}",
                                    }
                                    span { class: "kit-cw__agent-name", title: "{view.agent}", "{view.agent}" }
                                }
                                span { class: "kit-cw__cell kit-cw__c--size", role: "gridcell", "{view.size}" }
                                span { class: "kit-cw__cell kit-cw__c--time", role: "gridcell",
                                    span { class: "kit-cw__time", "data-running": view.running.then_some("true"), "{view.time}" }
                                }
                                span { class: "kit-cw__cell kit-cw__c--bar", role: "gridcell",
                                    span { class: "kit-cw__track", "aria-hidden": "true",
                                        for (phase, style) in view.segments.clone() {
                                            span { class: "kit-cw__seg", "data-phase": phase, style: "{style}" }
                                        }
                                        if let Some(style) = view.fail.clone() {
                                            span { class: "kit-cw__fail", style: "{style}" }
                                        }
                                        for style in view.ticks.clone() {
                                            span { class: "kit-cw__tick", style: "{style}" }
                                        }
                                        if let Some(style) = view.edge.clone() {
                                            span { class: "kit-cw__edge", style: "{style}" }
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "kit-cw__pad", "aria-hidden": "true", style: "{pad_bottom}" }
                    }
                }
                if let Some(call) = details_call {
                    CallDetails {
                        call,
                        agent: details_agent,
                        now: details_now,
                        base: details_base,
                        tab: tab(),
                        on_tab: move |next: DetailTab| tab.set(next),
                        on_close: move |_| {
                            if let (Some(key), Some(dom)) = (close_key.clone(), close_dom.clone()) {
                                ctl.set(&close_calls, &key, false);
                                focus_after_frame(&dom);
                            }
                        },
                    }
                }
            }
            footer { class: "kit-cw__foot",
                span { class: "kit-cw__stat", "{visible_text}" }
                span { class: failed_class, "{failed_text}" }
                if let Some(text) = token_text {
                    span { class: "kit-cw__stat", "{text}" }
                }
                span { class: "kit-cw__stat", "{run_text}" }
                if is_live || any_running {
                    span { class: "kit-cw__live",
                        span { class: "kit-cw__live-dot", "aria-hidden": "true" }
                        span { class: "kit-cw__live-word", "Live" }
                    }
                }
            }
            p { class: "kit-cw__sr", role: "status", "aria-live": "polite", "{announce}" }
        }
    }
}
