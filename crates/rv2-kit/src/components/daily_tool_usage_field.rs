//! Daily tool usage field: a dot grid of tool calls per day, beside a summary of the window.
//!
//! Design choice: a dot's strength is scaled against its own tool's busiest day, so a rarely
//! used tool still shows variation.
//! Design choice: one positioned tooltip follows the shown dot. A pick wins over keyboard focus,
//! and keyboard focus wins over a pointer hover.
//! Design choice: roving tabindex makes the grid one tab stop. The resting position is the
//! today column of the first tool row, and Escape returns focus there.
//! Design choice: the eight-entry palette is the six identity registers followed by the first two
//! chart series, so every colour stays an rv2 token.
//! Design choice: a dot pops only the first time it lights. The keys seen by earlier renders are
//! kept in a signal, and the first render after mount does not pop.
//! Design choice: a custom `color` must pass `is_safe_colour`; a value that does not is ignored and
//! the tool takes a palette entry.
//! Not implemented: tool names beside the grid rows. The spec places names only in the tooltip and
//! the accessible description, so a viewer identifies a row by its colour and the tooltip.
//! Browser checks: diagonal wave on first view, fade on pick, one pop on a dot's first lit day,
//! stacked summary and smaller dots under 520px container width, arrow / Home / End movement with
//! the tooltip following focus, Escape releasing the pick and returning focus, reduced motion.

use std::collections::{BTreeMap, BTreeSet};

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, focus_id, next_id};

const CSS: Asset = asset!("/assets/daily-tool-usage-field.css");

/// The fixed colour sequence for tools without a `color`, wrapping after eight.
pub const PALETTE: [&str; 8] = [
    "var(--kit-id-1)",
    "var(--kit-id-2)",
    "var(--kit-id-3)",
    "var(--kit-id-4)",
    "var(--kit-id-5)",
    "var(--kit-id-6)",
    "var(--kit-series-1)",
    "var(--kit-series-2)",
];

/// A grid position: `(tool row, day column)`.
pub type Pos = (usize, usize);

/// One row of the grid. `color` is a CSS colour; `None` takes the next palette entry.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolUsage {
    pub id: String,
    pub name: String,
    pub color: Option<String>,
}

/// One column of the grid. `counts` maps a tool id to its calls on this day.
#[derive(Clone, Debug, PartialEq)]
pub struct DayUsage {
    pub label: String,
    pub counts: BTreeMap<String, u64>,
}

/// A movement between cells, from an arrow key, Home or End.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellMove {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
}

/// Whole number with thousands separators: `1,284`.
pub fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Full digits below 100,000; then rounded thousands (`482k`); then one decimal of millions (`1.2M`).
pub fn short_total(value: u64) -> String {
    if value < 100_000 {
        return grouped(value);
    }
    let thousands = (value as f64 / 1_000.0).round() as u64;
    if thousands < 1_000 {
        return format!("{thousands}k");
    }
    let millions = value as f64 / 1_000_000.0;
    let text = format!("{millions:.1}");
    let text = text.strip_suffix(".0").unwrap_or(&text);
    format!("{text}M")
}

/// Calls the tool made on the day, zero when the day does not name it.
pub fn count_of(day: &DayUsage, tool_id: &str) -> u64 {
    day.counts.get(tool_id).copied().unwrap_or(0)
}

/// The busiest day for one tool across the window.
pub fn tool_max(days: &[DayUsage], tool_id: &str) -> u64 {
    days.iter()
        .map(|day| count_of(day, tool_id))
        .max()
        .unwrap_or(0)
}

/// A count's share of its tool's busiest day, from 0 to 1.
pub fn strength(count: u64, max: u64) -> f64 {
    if count == 0 || max == 0 {
        0.0
    } else {
        (count as f64 / max as f64).min(1.0)
    }
}

/// The colour-mix percentage of a used dot: 30% at the faintest used level, 100% at full strength.
pub fn mix_percent(strength: f64) -> u32 {
    (30.0 + 70.0 * strength.clamp(0.0, 1.0)).round() as u32
}

/// Sum of the last day's counts across all tools.
pub fn today_total(tools: &[ToolUsage], days: &[DayUsage]) -> u64 {
    days.last().map_or(0, |day| {
        tools.iter().map(|tool| count_of(day, &tool.id)).sum()
    })
}

/// Sum of every count across every day and tool.
pub fn window_total(tools: &[ToolUsage], days: &[DayUsage]) -> u64 {
    days.iter()
        .map(|day| {
            tools
                .iter()
                .map(|tool| count_of(day, &tool.id))
                .sum::<u64>()
        })
        .sum()
}

/// True for a colour value that can go into a style attribute without reaching outside a colour.
/// Rejects anything that could end a declaration or load a resource.
pub fn is_safe_colour(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && !value.to_ascii_lowercase().contains("url")
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "#(),.%-_ ".contains(c))
}

/// The colour of each tool, in input order. A valid `color` is kept; every other tool takes the
/// next palette entry, and only those tools advance the palette.
pub fn tool_colours(tools: &[ToolUsage]) -> Vec<String> {
    let mut next = 0usize;
    tools
        .iter()
        .map(
            |tool| match tool.color.as_deref().filter(|c| is_safe_colour(c)) {
                Some(colour) => colour.to_string(),
                None => {
                    let colour = PALETTE[next % PALETTE.len()].to_string();
                    next += 1;
                    colour
                }
            },
        )
        .collect()
}

/// Stable identity of a dot across renders: tool id and day label.
pub fn cell_key(tool_id: &str, day_label: &str) -> String {
    format!("{tool_id}\u{1f}{day_label}")
}

/// Keys of every dot with at least one call.
pub fn used_keys(tools: &[ToolUsage], days: &[DayUsage]) -> Vec<String> {
    days.iter()
        .flat_map(|day| {
            tools
                .iter()
                .filter(|tool| count_of(day, &tool.id) > 0)
                .map(|tool| cell_key(&tool.id, &day.label))
        })
        .collect()
}

/// The accessible description of a dot: `Code runner, day 23, 47 calls`.
pub fn describe(tool_name: &str, day_label: &str, count: u64, unit: &str) -> String {
    format!("{tool_name}, day {day_label}, {} {unit}", grouped(count))
}

/// The most label characters a day column can hold: fewer labels for longer text.
pub fn label_budget(max_label_chars: usize) -> usize {
    (24 / max_label_chars.max(3)).clamp(2, 12)
}

/// Longest day label, in characters.
pub fn max_label_len(days: &[DayUsage]) -> usize {
    days.iter()
        .map(|day| day.label.chars().count())
        .max()
        .unwrap_or(0)
}

/// Which day columns carry a label: at most `budget`, always including the first and last.
pub fn label_indices(count: usize, budget: usize) -> Vec<usize> {
    if count == 0 {
        return Vec::new();
    }
    if count <= budget {
        return (0..count).collect();
    }
    let last = count - 1;
    let step = last.div_ceil(budget.max(2) - 1).max(1);
    let mut out: Vec<usize> = (0..last).step_by(step).collect();
    out.push(last);
    out
}

/// Horizontal anchor of a day label, so the first and last labels stay inside the grid.
pub fn label_anchor(index: usize, count: usize) -> &'static str {
    if index == 0 {
        "start"
    } else if index + 1 == count {
        "end"
    } else {
        "middle"
    }
}

/// Where a movement lands. Left and right stay in the row, up and down stay in the column,
/// Home and End go to the first and last day of the row.
pub fn resolve_move(cell: Pos, movement: CellMove, rows: usize, cols: usize) -> Pos {
    let (row, col) = cell;
    let last_row = rows.saturating_sub(1);
    let last_col = cols.saturating_sub(1);
    match movement {
        CellMove::Left => (row, col.saturating_sub(1)),
        CellMove::Right => (row, (col + 1).min(last_col)),
        CellMove::Up => (row.saturating_sub(1), col),
        CellMove::Down => ((row + 1).min(last_row), col),
        CellMove::Home => (row, 0),
        CellMove::End => (row, last_col),
    }
}

/// A dot is faded when a pick is held and the dot shares neither its tool nor its day.
pub fn is_faded(picked: Option<Pos>, cell: Pos) -> bool {
    match picked {
        Some((tool, day)) => tool != cell.0 && day != cell.1,
        None => false,
    }
}

/// The tooltip sits below a dot in the top row and above every other dot.
pub fn tooltip_side(tool_index: usize) -> &'static str {
    if tool_index == 0 { "below" } else { "above" }
}

/// The tooltip aligns to the dot's leading edge in the first column, its trailing edge in the
/// last column, and is centred elsewhere, so it stays inside the field.
pub fn tooltip_align(day_index: usize, day_count: usize) -> &'static str {
    if day_index == 0 {
        "start"
    } else if day_index + 1 == day_count {
        "end"
    } else {
        "center"
    }
}

/// DOM id of the dot at `cell`.
pub fn cell_dom_id(root_id: &str, cell: Pos) -> String {
    format!("{root_id}-{}-{}", cell.0, cell.1)
}

/// Picks `cell`, or releases it when it is already the pick, and says which in the live region.
fn toggle_pick(
    mut picked: Signal<Option<Pos>>,
    mut announce: Signal<String>,
    cell: Pos,
    text: &str,
) {
    if picked() == Some(cell) {
        picked.set(None);
        announce.set("Released. Back to overview.".to_string());
    } else {
        picked.set(Some(cell));
        announce.set(format!("Picked {text}."));
    }
}

fn default_bolt() -> Element {
    rsx! {
        svg { class: "kit-tuf__bolt", view_box: "0 0 16 16", "aria-hidden": "true",
            path { d: "M9 1L3 9h4l-1 6 6-8H8l1-6z", fill: "currentColor" }
        }
    }
}

#[derive(Clone)]
struct CellView {
    ti: usize,
    di: usize,
    key: String,
    dom_id: String,
    aria: String,
    aria_click: String,
    colour: String,
    mix: u32,
    used: bool,
    faded: bool,
    picked_here: bool,
    focus_here: bool,
    tip_here: bool,
    fresh: bool,
    wave: usize,
}

#[derive(Clone)]
struct TipView {
    x: f64,
    y: f64,
    side: &'static str,
    align: &'static str,
    colour: String,
    name: String,
    line: String,
}

/// The daily tool usage field: tools as rows, days as columns, a dot per cell, and a summary.
#[component]
pub fn DailyToolUsageField(
    tools: Vec<ToolUsage>,
    days: Vec<DayUsage>,
    #[props(default = "calls".to_string(), into)] unit: String,
    #[props(default = "Tool Usage".to_string(), into)] title: String,
    #[props(default)] icon: Option<Element>,
    #[props(default)] on_action: Option<EventHandler<()>>,
    #[props(default = "Open".to_string(), into)] action_label: String,
    #[props(default, into)] class_name: String,
) -> Element {
    let uid = use_hook(next_id);
    let root_id = format!("tuf-{uid}");
    let tip_id = format!("{root_id}-tip");

    let mut picked = use_signal(|| None::<Pos>);
    let mut hover = use_signal(|| None::<Pos>);
    let mut focused = use_signal(|| None::<Pos>);
    let mut keyboard = use_signal(|| false);
    let mut announce = use_signal(String::new);
    let mut lit = use_signal(BTreeSet::<String>::new);
    let mut primed = use_signal(|| false);

    // Runs after each render that changed the data. The first run only records what is
    // already lit, so the initial view does not pop.
    use_effect(use_reactive((&tools, &days), move |(tools, days)| {
        let fresh: Vec<String> = used_keys(&tools, &days)
            .into_iter()
            .filter(|key| !lit.peek().contains(key))
            .collect();
        if !fresh.is_empty() {
            lit.write().extend(fresh);
        }
        if !*primed.peek() {
            primed.set(true);
        }
    }));

    let n_tools = tools.len();
    let n_days = days.len();
    let has_grid = n_tools > 0 && n_days > 0;
    let colours = tool_colours(&tools);
    let maxes: Vec<u64> = tools.iter().map(|tool| tool_max(&days, &tool.id)).collect();
    let rest: Option<Pos> = has_grid.then(|| (0, n_days - 1));

    let in_range = |p: Option<Pos>| p.filter(|(row, col)| *row < n_tools && *col < n_days);
    let picked_now = in_range(picked());
    let hover_now = in_range(hover());
    let focus_now = in_range(focused()).or(rest);
    let keyboard_now = keyboard() && has_grid;
    let shown = if picked_now.is_some() {
        picked_now
    } else if keyboard_now {
        focus_now
    } else {
        hover_now
    };

    let lit_now = lit.read().clone();
    let is_primed = *primed.read();
    let mut rows: Vec<(usize, String, Vec<CellView>)> = Vec::new();
    let mut aria_grid: Vec<Vec<String>> = Vec::new();
    for (ti, tool) in tools.iter().enumerate() {
        let mut row = Vec::with_capacity(n_days);
        let mut aria_row = Vec::with_capacity(n_days);
        for (di, day) in days.iter().enumerate() {
            let count = count_of(day, &tool.id);
            let used = count > 0;
            let aria = describe(&tool.name, &day.label, count, &unit);
            let key = cell_key(&tool.id, &day.label);
            row.push(CellView {
                ti,
                di,
                dom_id: cell_dom_id(&root_id, (ti, di)),
                aria_click: aria.clone(),
                aria: aria.clone(),
                colour: colours[ti].clone(),
                mix: mix_percent(strength(count, maxes[ti])),
                used,
                faded: is_faded(picked_now, (ti, di)),
                picked_here: picked_now == Some((ti, di)),
                focus_here: focus_now == Some((ti, di)),
                tip_here: shown == Some((ti, di)),
                fresh: is_primed && used && !lit_now.contains(&key),
                wave: ti + di,
                key,
            });
            aria_row.push(aria);
        }
        rows.push((ti, tool.name.clone(), row));
        aria_grid.push(aria_row);
    }

    let tip = shown.map(|(ti, di)| TipView {
        x: (di as f64 + 0.5) / n_days as f64 * 100.0,
        y: (ti as f64 + 0.5) / n_tools as f64 * 100.0,
        side: tooltip_side(ti),
        align: tooltip_align(di, n_days),
        colour: colours[ti].clone(),
        name: tools[ti].name.clone(),
        line: format!(
            "{}: {} {unit}",
            days[di].label,
            grouped(count_of(&days[di], &tools[ti].id))
        ),
    });

    let budget = label_budget(max_label_len(&days));
    let label_cells: Vec<(usize, String, &'static str)> = label_indices(n_days, budget)
        .into_iter()
        .map(|di| (di, days[di].label.clone(), label_anchor(di, n_days)))
        .collect();

    let today = today_total(&tools, &days);
    let window = window_total(&tools, &days);
    let today_text = grouped(today);
    let window_text = grouped(window);
    let window_short = short_total(window);
    let meta = format!("{n_days} days · {n_tools} tools");
    let grid_label = format!("{title} by tool and day");
    let announce_text = announce();
    let class = class_list("kit-tuf", &class_name);
    let key_root = root_id.clone();
    let aria_keys = aria_grid;

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class: class,
            "aria-label": title.clone(),
            "data-empty": (!has_grid).then_some("true"),
            header { class: "kit-tuf__head",
                span { class: "kit-tuf__icon", "aria-hidden": "true",
                    {icon.clone().unwrap_or_else(default_bolt)}
                }
                h3 { class: "kit-tuf__title", "{title}" }
                if let Some(handler) = on_action {
                    button {
                        class: "kit-tuf__action",
                        r#type: "button",
                        onclick: move |_| handler.call(()),
                        "{action_label}"
                    }
                }
            }
            div { class: "kit-tuf__body",
                div { class: "kit-tuf__summary",
                    span { class: "kit-tuf__today",
                        "Today"
                        span { class: "kit-tuf__today-count", "{today_text}" }
                    }
                    p { class: "kit-tuf__total",
                        span { class: "kit-tuf__total-value", title: "{window_text}", "{window_short}" }
                        span { class: "kit-tuf__unit", "{unit}" }
                    }
                    p { class: "kit-tuf__meta", "{meta}" }
                }
                div { class: "kit-tuf__field",
                    if !has_grid {
                        p { class: "kit-tuf__empty", "No tool activity to show." }
                    } else {
                        div {
                            class: "kit-tuf__plot",
                            onmouseleave: move |_| hover.set(None),
                            div { class: "kit-tuf__grid-wrap", style: "--tuf-cols: {n_days}",
                                div {
                                    class: "kit-tuf__grid",
                                    role: "grid",
                                    "aria-label": "{grid_label}",
                                    onfocusout: move |_| keyboard.set(false),
                                    onkeydown: move |event: KeyboardEvent| {
                                        let Some(cur) = focus_now else {
                                            return;
                                        };
                                        let movement = match event.key() {
                                            Key::ArrowLeft => Some(CellMove::Left),
                                            Key::ArrowRight => Some(CellMove::Right),
                                            Key::ArrowUp => Some(CellMove::Up),
                                            Key::ArrowDown => Some(CellMove::Down),
                                            Key::Home => Some(CellMove::Home),
                                            Key::End => Some(CellMove::End),
                                            _ => None,
                                        };
                                        if let Some(movement) = movement {
                                            event.prevent_default();
                                            let to = resolve_move(cur, movement, n_tools, n_days);
                                            focused.set(Some(to));
                                            focus_id(&cell_dom_id(&key_root, to));
                                            if picked_now.is_some() {
                                                picked.set(Some(to));
                                            }
                                            keyboard.set(true);
                                            return;
                                        }
                                        match event.key() {
                                            Key::Escape => {
                                                event.prevent_default();
                                                picked.set(None);
                                                announce.set("Released. Back to overview.".to_string());
                                                let rest_cell = rest.unwrap_or(cur);
                                                focused.set(None);
                                                focus_id(&cell_dom_id(&key_root, rest_cell));
                                                keyboard.set(true);
                                            }
                                            Key::Enter => {
                                                event.prevent_default();
                                                toggle_pick(picked, announce, cur, &aria_keys[cur.0][cur.1]);
                                            }
                                            Key::Character(c) if c == " " => {
                                                event.prevent_default();
                                                toggle_pick(picked, announce, cur, &aria_keys[cur.0][cur.1]);
                                            }
                                            _ => {}
                                        }
                                    },
                                    for (ti, row_name, row) in rows.clone() {
                                        div {
                                            key: "{ti}",
                                            class: "kit-tuf__row",
                                            role: "row",
                                            "aria-label": "{row_name}",
                                            for CellView {
                                                ti,
                                                di,
                                                key,
                                                dom_id,
                                                aria,
                                                aria_click,
                                                colour,
                                                mix,
                                                used,
                                                faded,
                                                picked_here,
                                                focus_here,
                                                tip_here,
                                                fresh,
                                                wave,
                                            } in row {
                                                div {
                                                    key: "{key}",
                                                    id: "{dom_id}",
                                                    class: "kit-tuf__dot",
                                                    role: "gridcell",
                                                    tabindex: if focus_here { "0" } else { "-1" },
                                                    "data-used": if used { "true" } else { "false" },
                                                    "data-faded": if faded { "true" } else { "false" },
                                                    "data-picked": if picked_here { "true" } else { "false" },
                                                    "data-fresh": if fresh { "true" } else { "false" },
                                                    "aria-label": "{aria}",
                                                    "aria-selected": if picked_here { "true" } else { "false" },
                                                    "aria-describedby": tip_here.then_some(tip_id.clone()),
                                                    style: "--tuf-tool: {colour}; --tuf-mix: {mix}%; --tuf-i: {wave}",
                                                    onmouseenter: move |_| {
                                                        hover.set(Some((ti, di)));
                                                        keyboard.set(false);
                                                    },
                                                    onfocus: move |_| focused.set(Some((ti, di))),
                                                    onclick: move |_| toggle_pick(picked, announce, (ti, di), &aria_click),
                                                }
                                            }
                                        }
                                    }
                                }
                                if let Some(tip) = tip.clone() {
                                    span {
                                        id: "{tip_id}",
                                        role: "tooltip",
                                        class: "kit-tuf__tip",
                                        "data-side": tip.side,
                                        "data-align": tip.align,
                                        style: "left: {tip.x}%; top: {tip.y}%",
                                        span { class: "kit-tuf__tip-name",
                                            span {
                                                class: "kit-tuf__swatch",
                                                "aria-hidden": "true",
                                                style: "background: {tip.colour}",
                                            }
                                            "{tip.name}"
                                        }
                                        span { class: "kit-tuf__tip-line", "{tip.line}" }
                                    }
                                }
                            }
                            div { class: "kit-tuf__days", "aria-hidden": "true", style: "--tuf-cols: {n_days}",
                                for (di, text, anchor) in label_cells.clone() {
                                    span {
                                        key: "{di}",
                                        class: "kit-tuf__day kit-tuf__day--{anchor}",
                                        style: "grid-column: {di + 1}",
                                        "{text}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "kit-sr", role: "status", "aria-live": "polite", "{announce_text}" }
        }
    }
}
