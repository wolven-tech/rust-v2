//! Run call flame graph: one multi-agent run drawn as a call stack. The run spans
//! the width at the top; each agent sits under the stretch of the timeline it was
//! active, and its model and tool calls sit below it. Any block zooms to fill the
//! width, and the breadcrumb path zooms back out.
//!
//! Design choice: time mode places a block at its start, with its extent as the
//! width. Token and cost modes lay each parent's children end to end in start
//! order, so the width is the metric and no time is implied.
//! Design choice: siblings that overlap in time take parallel lanes inside their
//! depth row; the row height is shared between the lanes.
//! Design choice: a block whose value is zero keeps a 4px sliver, so it stays
//! reachable by keyboard. A run of zero length draws its root as a sliver and no axis.
//! Design choice: the clock is `now` when given, else the browser clock from
//! `started_at`. Without either, an open block is drawn to the latest time the tree
//! records, and the run is not shown as live.
//! Design choice: search counts matches over the whole run, not the zoomed subtree.
//! Design choice: the card follows focus and clicks; it does not open on hover.
//! Design choice: Retry only calls `on_retry`; the component adds no node.
//! Design choice: the card closes when focus leaves the stage. The check runs one
//! task later, so focus moving into the card does not count as leaving.
//! Browser checks: zoom, metric change and axis rescale glide; the sheen and the
//! leading-edge pulse run only on a live run and stop under reduced motion; arrows,
//! Home, Enter, Space, Escape, Backspace and R; labels appear from 56 px and pills
//! from 120 px; ten rows show and deeper trees scroll inside the graph; no
//! horizontal overflow at phone width.
//! Not implemented: tap-elsewhere dismissal on engines that do not focus a button on
//! tap (Safari), so the card there stays until focus moves; the search field does not
//! collapse to a button at narrow width.

use dioxus::prelude::*;
use rv2_affect::segmented_control::{
    SegmentKind, SegmentOption, SegmentSize, SegmentVariant, SegmentedControl,
};
use rv2_affect::text_field::TextField;

use crate::agents::single_run_status_card::format_mm_ss;
use crate::internal::{
    KIT_CSS, class_list, focus_id, next_id, sleep, use_element_width, use_now_ms,
};

const CSS: Asset = asset!("/assets/run-call-flame-graph.css");

/// Blocks narrower than this many px show no label.
const LABEL_MIN_PX: f64 = 56.0;
/// Blocks at least this many px wide show their value pill.
const PILL_MIN_PX: f64 = 120.0;
/// Plot width assumed until the graph is measured (SSR and the first frame).
const ASSUMED_PLOT_PX: f64 = 960.0;

mod model;

pub use model::*;

/// Stable id for a block's DOM element, so focus can be moved to it by block id.
fn block_dom(prefix: &str, block: &str) -> String {
    let hash = block.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{prefix}-b{hash:x}")
}

fn commit<T: Clone + 'static>(
    mut inner: Signal<T>,
    controlled: bool,
    handler: Option<EventHandler<T>>,
    next: T,
) {
    if !controlled {
        inner.set(next.clone());
    }
    if let Some(handler) = handler {
        handler.call(next);
    }
}

fn focus_block(
    mut focused: Signal<Option<String>>,
    mut open: Signal<Option<String>>,
    dom_id: &str,
    block: &str,
) {
    focused.set(Some(block.to_string()));
    open.set(Some(block.to_string()));
    focus_id(dom_id);
}

fn spend_text(own: f64, total: f64, fmt: impl Fn(f64) -> String) -> String {
    if (total - own).abs() < 0.5 {
        fmt(total)
    } else {
        format!("{} total, {} own", fmt(total), fmt(own))
    }
}

fn metric_option(metric: Metric, label: &'static str) -> SegmentOption {
    SegmentOption {
        value: metric.key().to_string(),
        label: Some(rsx! { "{label}" }),
        ..Default::default()
    }
}

/// Whether DOM focus is inside the element `id`. Reads the focused element, so it
/// runs in the browser only.
#[cfg(target_arch = "wasm32")]
fn focus_within(id: &str) -> bool {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.active_element())
        .and_then(|element| element.closest(&format!("#{id}")).ok().flatten())
        .is_some()
}

#[cfg(not(target_arch = "wasm32"))]
fn focus_within(_id: &str) -> bool {
    false
}

struct BlockView {
    key: String,
    focus_key: String,
    /// The zoom a click selects: the parent level for the zoomed block.
    pick: Option<String>,
    dom_id: String,
    style: String,
    aria: String,
    label: Option<String>,
    pill: Option<String>,
    mark: Option<Element>,
    level: String,
    posinset: String,
    setsize: String,
    kind: &'static str,
    status: &'static str,
    data_match: Option<&'static str>,
    running: bool,
    zoomed: bool,
    failed: bool,
    tab: &'static str,
}

struct CrumbView {
    key: String,
    label: String,
    icon: Option<Element>,
    pick: Option<String>,
    current: bool,
    middle: bool,
    ellipsis: bool,
}

struct CardView {
    name: String,
    kind: &'static str,
    status: &'static str,
    started: String,
    duration: String,
    tokens: String,
    cost: String,
    spec: Option<(&'static str, String)>,
    detail: Option<String>,
    error: Option<String>,
    icon: Option<Element>,
    retry: Option<FlameNode>,
}

/// A run as a flame graph: blocks sized by time, tokens or cost, zoomable, searchable.
///
/// `metric`, `zoom_id` and `query` are controlled when given; `default_*` seed the
/// internal state otherwise. `zoom_id` takes `Some(None)` for the whole run.
#[component]
pub fn RunCallFlameGraph(
    root: FlameNode,
    #[props(default)] metric: Option<Metric>,
    #[props(default)] default_metric: Metric,
    #[props(default)] on_metric_change: Option<EventHandler<Metric>>,
    #[props(default)] zoom_id: Option<Option<String>>,
    #[props(default)] default_zoom_id: Option<String>,
    #[props(default)] on_zoom_change: Option<EventHandler<Option<String>>>,
    #[props(default)] query: Option<String>,
    #[props(default)] default_query: String,
    #[props(default)] on_query_change: Option<EventHandler<String>>,
    /// The clock in ms from run start, for a live run the host supplies.
    #[props(default)]
    now: Option<f64>,
    /// Epoch ms of run start, for a clock the component reads itself.
    #[props(default)]
    started_at: Option<f64>,
    #[props(default)] on_retry: Option<EventHandler<FlameNode>>,
    #[props(default = "Run call graph".to_string(), into)] title: String,
    #[props(default = "Run".to_string(), into)] root_label: String,
    #[props(default)] format_cost: Option<Callback<f64, String>>,
    #[props(default)] class_name: String,
) -> Element {
    let id = use_hook(|| format!("kit-rfg-{}", next_id()));
    let graph_id = format!("{id}-graph");
    let stage_id = format!("{id}-stage");

    let wall = use_now_ms(
        if started_at.is_some() && now.is_none() {
            None
        } else {
            Some(0)
        },
        1000,
    );
    let clock = match (now, started_at) {
        (Some(ms), _) => Some(sane(ms)),
        (None, Some(start)) if wall > 0 => Some((wall as f64 - start).max(0.0)),
        _ => None,
    };
    let plot_px = use_element_width(graph_id.clone()).unwrap_or(ASSUMED_PLOT_PX);

    let metric_controlled = metric.is_some();
    let metric_inner = use_signal(|| default_metric);
    let metric_now = metric.unwrap_or_else(|| metric_inner());

    let zoom_controlled = zoom_id.is_some();
    let zoom_inner = use_signal(|| default_zoom_id.clone());
    let zoom_raw = match zoom_id {
        Some(value) => value,
        None => zoom_inner(),
    };
    let zoom_now = zoom_raw.filter(|z| find_node(&root, z).is_some_and(|n| n.id != root.id));

    let query_controlled = query.is_some();
    let query_inner = use_signal(|| default_query.clone());
    let query_now = query.unwrap_or_else(|| query_inner());
    let query_active = !query_now.trim().is_empty();

    let mut focused = use_signal(|| None::<String>);
    let mut open = use_signal(|| None::<String>);

    let set_metric =
        move |next: Metric| commit(metric_inner, metric_controlled, on_metric_change, next);
    let set_zoom =
        move |next: Option<String>| commit(zoom_inner, zoom_controlled, on_zoom_change, next);
    let set_query =
        move |next: String| commit(query_inner, query_controlled, on_query_change, next);

    let fmt_cost = move |amount: f64| match format_cost {
        Some(format) => format.call(amount),
        None => format_dollars(amount),
    };

    let blocks = layout_blocks(&root, zoom_now.as_deref(), metric_now, clock, &query_now);
    let whole = flatten(&root, clock);
    let live = clock.is_some() && whole.iter().any(|f| f.running());
    let summary = format!(
        "Elapsed {} · {} tokens · {}",
        format_duration(whole[0].end - whole[0].start),
        format_tokens(whole[0].total_tokens),
        fmt_cost(whole[0].total_cost)
    );
    let matches = match_count(&root, &query_now);
    let match_text = match (query_active, matches) {
        (false, _) => String::new(),
        (true, 0) => "No matches".to_string(),
        (true, 1) => "1 match".to_string(),
        (true, n) => format!("{n} matches"),
    };

    let zoomed_id = blocks.first().map(|b| b.id.clone()).unwrap_or_default();
    let out_of_zoom = zoom_out(&root, zoom_now.as_deref());
    let chain = zoom_chain(&root, zoom_now.as_deref());
    let rows = blocks.iter().map(|b| b.row + 1).max().unwrap_or(1);
    let focus_now = focused().filter(|f| blocks.iter().any(|b| &b.id == f));
    let tab_id = focus_now.unwrap_or_else(|| zoomed_id.clone());
    let open_now = open().filter(|o| blocks.iter().any(|b| &b.id == o));

    let (axis_from, axis_to) = match blocks.first() {
        Some(zoomed) if metric_now == Metric::Time => (zoomed.start, zoomed.end),
        Some(zoomed) => (0.0, zoomed.value),
        None => (0.0, 0.0),
    };
    let ticks: Vec<(String, String)> = axis_ticks(axis_from, axis_to)
        .into_iter()
        .map(|at| {
            let pos = format!("{:.4}%", (at - axis_from) / (axis_to - axis_from) * 100.0);
            let text = match metric_now {
                Metric::Time => format_mm_ss(at.max(0.0) as u64),
                Metric::Tokens => format_tokens(at),
                Metric::Cost => fmt_cost(at),
            };
            (pos, text)
        })
        .collect();

    let views: Vec<BlockView> = blocks
        .iter()
        .map(|b| {
            let node = find_node(&root, &b.id);
            let px = plot_px * b.width / 100.0;
            let siblings: Vec<&Block> = blocks
                .iter()
                .filter(|s| s.parent_id == b.parent_id)
                .collect();
            let posinset = siblings.iter().position(|s| s.id == b.id).unwrap_or(0) + 1;
            let value_text = match metric_now {
                Metric::Time => format_duration(b.end - b.start),
                Metric::Tokens => format_tokens(b.total_tokens),
                Metric::Cost => fmt_cost(b.total_cost),
            };
            let label = (px >= LABEL_MIN_PX).then(|| b.name.clone());
            let label_shown = label.is_some();
            let letter = initial(&b.name);
            let mark = match node.and_then(|n| n.icon.clone()) {
                Some(icon) => Some(icon),
                None if b.kind == FlameKind::Agent => Some(rsx! { "{letter}" }),
                None => None,
            };
            BlockView {
                key: b.id.clone(),
                focus_key: b.id.clone(),
                pick: if b.id == zoomed_id {
                    out_of_zoom.clone()
                } else {
                    zoom_into(&root.id, &b.id)
                },
                dom_id: block_dom(&id, &b.id),
                style: format!(
                    "left: {:.4}%; width: {:.4}%; top: calc(var(--kit-rfg-row-h) * {} + var(--kit-rfg-row-h) * {} / {}); height: calc(var(--kit-rfg-row-h) / {} - 2px); --kit-rfg-row: {};",
                    b.left, b.width, b.row, b.lane, b.lanes, b.lanes, b.row
                ),
                aria: describe_block(b, &fmt_cost(b.total_cost)),
                label,
                pill: (px >= PILL_MIN_PX).then_some(value_text),
                mark: if label_shown { mark } else { None },
                level: (b.row + 1).to_string(),
                posinset: posinset.to_string(),
                setsize: siblings.len().to_string(),
                kind: b.kind.attr(),
                status: b.status.word(),
                data_match: query_active.then_some(if b.matched { "lit" } else { "recede" }),
                running: b.status == FlameStatus::Running,
                zoomed: b.id == zoomed_id,
                failed: b.status == FlameStatus::Failed,
                tab: if b.id == tab_id { "0" } else { "-1" },
            }
        })
        .collect();

    let card_view = open_now.as_deref().and_then(|cid| {
        let block = blocks.iter().find(|b| b.id == cid)?;
        let node = find_node(&root, cid)?;
        Some(CardView {
            name: block.name.clone(),
            kind: block.kind.word(),
            status: block.status.word(),
            started: format_mm_ss(block.start.max(0.0) as u64),
            duration: format_duration(block.end - block.start),
            tokens: spend_text(block.own_tokens, block.total_tokens, format_tokens),
            cost: spend_text(block.own_cost, block.total_cost, fmt_cost),
            spec: node
                .model
                .clone()
                .map(|m| ("Model", m))
                .or_else(|| node.tool.clone().map(|t| ("Tool", t))),
            detail: node.detail.clone(),
            error: node.error.clone(),
            icon: node.icon.clone(),
            retry: (block.status == FlameStatus::Failed && on_retry.is_some())
                .then(|| node.clone()),
        })
    });
    let card_back = open_now.clone().unwrap_or_default();

    let crumbs: Vec<CrumbView> = {
        let last = chain.len() - 1;
        let mut items = Vec::new();
        for (i, node) in chain.iter().enumerate() {
            if i == 1 && last > 1 {
                items.push(CrumbView {
                    key: "ellipsis".to_string(),
                    label: String::new(),
                    icon: None,
                    pick: None,
                    current: false,
                    middle: false,
                    ellipsis: true,
                });
            }
            items.push(CrumbView {
                key: format!("c{i}"),
                label: if i == 0 {
                    root_label.clone()
                } else {
                    node.name.clone()
                },
                icon: node.icon.clone(),
                pick: if i == 0 { None } else { Some(node.id.clone()) },
                current: i == last,
                middle: i > 0 && i < last,
                ellipsis: false,
            });
        }
        items
    };

    let nav = blocks.clone();
    let nav_zoomed = zoomed_id.clone();
    let nav_out = out_of_zoom.clone();
    let nav_root = root.id.clone();
    let nav_tree = root.clone();
    let nav_prefix = id.clone();
    let on_graph_key = move |event: KeyboardEvent| {
        let key = event.key();
        let current = focused()
            .filter(|f| nav.iter().any(|b| &b.id == f))
            .unwrap_or_else(|| nav_zoomed.clone());
        let arrow = match &key {
            Key::ArrowLeft => Some("ArrowLeft"),
            Key::ArrowRight => Some("ArrowRight"),
            Key::ArrowUp => Some("ArrowUp"),
            Key::ArrowDown => Some("ArrowDown"),
            Key::Home => Some("Home"),
            _ => None,
        };
        if let Some(name) = arrow {
            event.prevent_default();
            if let Some(next) = next_focus(&nav, &current, name) {
                focus_block(focused, open, &block_dom(&nav_prefix, &next), &next);
            }
            return;
        }
        let activate = key == Key::Enter || matches!(&key, Key::Character(t) if t.as_str() == " ");
        if activate {
            event.prevent_default();
            let next = if current == nav_zoomed {
                nav_out.clone()
            } else {
                zoom_into(&nav_root, &current)
            };
            set_zoom(next);
            return;
        }
        if matches!(&key, Key::Character(t) if matches!(t.as_str(), "r" | "R")) {
            let failed = nav
                .iter()
                .any(|b| b.id == current && b.status == FlameStatus::Failed);
            if let (Some(retry), true, Some(node)) =
                (on_retry, failed, find_node(&nav_tree, &current))
            {
                retry.call(node.clone());
            }
        }
    };

    let root_out = out_of_zoom.clone();
    let root_zoomed = zoom_now.is_some();
    let on_root_key = move |event: KeyboardEvent| {
        if root_zoomed && matches!(event.key(), Key::Escape | Key::Backspace) {
            event.prevent_default();
            set_zoom(root_out.clone());
        }
    };

    let card_prefix = id.clone();
    let card_block = card_back.clone();
    let on_card_key = move |event: KeyboardEvent| {
        if event.key() == Key::Escape {
            event.stop_propagation();
            event.prevent_default();
            focus_block(
                focused,
                open,
                &block_dom(&card_prefix, &card_block),
                &card_block,
            );
        }
    };

    let stage_key = stage_id.clone();
    let on_leave = move |_: FocusEvent| {
        let stage = stage_key.clone();
        spawn(async move {
            sleep(0).await;
            if !focus_within(&stage) {
                open.set(None);
            }
        });
    };

    let on_search_key = move |event: KeyboardEvent| {
        if matches!(event.key(), Key::Escape | Key::Backspace) {
            event.stop_propagation();
        }
    };

    let metric_value = metric_now.key().to_string();
    let class = class_list("kit-rfg", &class_name);
    let title_id = format!("{id}-title");

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class: "{class}",
            id: "{id}",
            "aria-labelledby": "{title_id}",
            "data-live": live.then_some("true"),
            onkeydown: on_root_key,
            header { class: "kit-rfg__bar",
                div { class: "kit-rfg__head",
                    h3 { id: "{title_id}", class: "kit-rfg__title", {title} }
                    if live {
                        span { class: "kit-rfg__live", "Live" }
                    }
                    p { class: "kit-rfg__summary", {summary} }
                }
                div { class: "kit-rfg__tools",
                    SegmentedControl {
                        aria_label: "Size blocks by",
                        value: metric_value,
                        on_change: move |value: String| {
                            if let Some(next) = Metric::parse(&value) {
                                set_metric(next);
                            }
                        },
                        options: vec![
                            metric_option(Metric::Time, "Time"),
                            metric_option(Metric::Tokens, "Tokens"),
                            metric_option(Metric::Cost, "Cost"),
                        ],
                        size: SegmentSize::Sm,
                        variant: SegmentVariant::Tray,
                        full_width: true,
                        kind: SegmentKind::Radio,
                    }
                    TextField {
                        id: format!("{id}-search"),
                        class: "kit-rfg__search".to_string(),
                        label: rsx! { span { class: "kit-sr", "Search the run" } },
                        r#type: "search",
                        placeholder: "Search agents, models and tools",
                        value: query_now.clone(),
                        on_input: move |event: FormEvent| set_query(event.value()),
                        onkeydown: on_search_key,
                    }
                }
                span { class: "kit-rfg__status", role: "status", "aria-live": "polite", {match_text} }
            }
            nav { class: "kit-rfg__path", "aria-label": "Zoom path",
                ol { class: "kit-rfg__crumbs",
                    for crumb in crumbs {
                        if crumb.ellipsis {
                            li { key: "{crumb.key}", class: "kit-rfg__ellipsis", "aria-hidden": "true", "…" }
                        } else {
                            li {
                                key: "{crumb.key}",
                                class: if crumb.middle { "kit-rfg__crumb-item kit-rfg__crumb-mid" } else { "kit-rfg__crumb-item" },
                                if crumb.current {
                                    span { class: "kit-rfg__crumb kit-rfg__crumb--current", "aria-current": "location",
                                        if let Some(icon) = crumb.icon {
                                            span { class: "kit-rfg__crumb-icon", "aria-hidden": "true", {icon} }
                                        }
                                        {crumb.label}
                                    }
                                } else {
                                    button {
                                        class: "kit-rfg__crumb",
                                        r#type: "button",
                                        onclick: move |_| set_zoom(crumb.pick.clone()),
                                        if let Some(icon) = crumb.icon {
                                            span { class: "kit-rfg__crumb-icon", "aria-hidden": "true", {icon} }
                                        }
                                        {crumb.label}
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "kit-rfg__stage", id: "{stage_id}", onfocusout: on_leave,
                div { class: "kit-rfg__axis", "aria-hidden": "true",
                    for (pos, text) in ticks {
                        span { key: "{pos}", class: "kit-rfg__tick", style: "left: {pos}", {text} }
                    }
                }
                div {
                    id: "{graph_id}",
                    class: "kit-rfg__graph",
                    role: "tree",
                    "aria-label": "Run call graph",
                    onkeydown: on_graph_key,
                    div {
                        class: "kit-rfg__canvas",
                        role: "none",
                        style: "height: calc(var(--kit-rfg-row-h) * {rows});",
                        for view in views {
                            div {
                                key: "{view.key}",
                                id: "{view.dom_id}",
                                class: "kit-rfg__block",
                                role: "treeitem",
                                tabindex: view.tab,
                                "aria-label": view.aria.clone(),
                                "aria-level": view.level.clone(),
                                "aria-posinset": view.posinset.clone(),
                                "aria-setsize": view.setsize.clone(),
                                "aria-current": view.zoomed.then_some("true"),
                                "data-kind": view.kind,
                                "data-status": view.status,
                                "data-match": view.data_match,
                                "data-zoomed": view.zoomed.then_some("true"),
                                "data-running": view.running.then_some("true"),
                                style: view.style.clone(),
                                onfocus: move |_| {
                                    focus_block(focused, open, &view.dom_id, &view.focus_key);
                                },
                                onclick: move |_| {
                                    focused.set(Some(view.key.clone()));
                                    open.set(Some(view.key.clone()));
                                    set_zoom(view.pick.clone());
                                },
                                if let Some(mark) = view.mark {
                                    span { class: "kit-rfg__mark", "aria-hidden": "true", {mark} }
                                }
                                if let Some(text) = view.label {
                                    span { class: "kit-rfg__label", {text} }
                                }
                                if view.failed {
                                    span { class: "kit-rfg__flag", "aria-hidden": "true", "!" }
                                }
                                if let Some(text) = view.pill {
                                    span { class: "kit-rfg__pill", {text} }
                                }
                            }
                        }
                    }
                }
                if let Some(details) = card_view {
                    div {
                        class: "kit-rfg__card",
                        id: "{id}-card",
                        role: "group",
                        "aria-label": "Block details",
                        onkeydown: on_card_key,
                        header { class: "kit-rfg__card-head",
                            if let Some(icon) = details.icon {
                                span { class: "kit-rfg__card-icon", "aria-hidden": "true", {icon} }
                            }
                            div { class: "kit-rfg__card-title",
                                h4 { class: "kit-rfg__card-name", {details.name} }
                                span { class: "kit-rfg__card-kind", {details.kind} }
                            }
                        }
                        dl { class: "kit-rfg__facts",
                            div { dt { "Status" } dd { {details.status} } }
                            div { dt { "Started" } dd { {details.started} } }
                            div { dt { "Duration" } dd { {details.duration} } }
                            div { dt { "Tokens" } dd { {details.tokens} } }
                            div { dt { "Cost" } dd { {details.cost} } }
                            if let Some((label, value)) = details.spec {
                                div { dt { {label} } dd { {value} } }
                            }
                        }
                        if let Some(detail) = details.detail {
                            p { class: "kit-rfg__detail", {detail} }
                        }
                        if let Some(error) = details.error {
                            p { class: "kit-rfg__error", strong { "Error: " } {error} }
                        }
                        if let Some(node) = details.retry {
                            button {
                                class: "kit-rfg__retry",
                                r#type: "button",
                                onclick: move |_| {
                                    if let Some(retry) = on_retry {
                                        retry.call(node.clone());
                                    }
                                },
                                "Retry"
                            }
                        }
                    }
                }
            }
        }
    }
}
