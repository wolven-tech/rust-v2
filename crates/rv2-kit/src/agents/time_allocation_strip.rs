//! Time allocation strip: where an agent's elapsed time went over a period, split into
//! named parts. A row of ticks gives the proportions at a glance; each part's duration
//! and share sit beneath it in cells, which are the accessible carriers of the breakdown.
//!
//! Design choice: shares use largest-remainder rounding over the parts that are at least
//! one percent, so the printed whole percents sum to 100. A smaller part prints `<1%` and
//! contributes nothing to that sum.
//! Design choice: with more than four timed parts, the three largest keep their names, in
//! slice order, and the rest merge into a neutral `Other (n)` part.
//! Design choice: emphasis is one signal, set by hovering or focusing a part's cell, legend
//! item or tick, and cleared when the pointer leaves the component. The action button comes
//! after the part cells in the DOM so Tab reaches it last; the grid places it at the
//! trailing edge of the header.
//! Design choice: the wave runs once after mount, then its attribute is cleared, so a change
//! in tick count does not replay it. The live shimmer runs only while `is_live`.
//! Not implemented: the spoken durations and share words are English and ignore
//! `format_duration`; a localised spoken form needs its own callback.
//! Browser checks: the wave on first view; the live shimmer on the last tick of the first
//! part; hover and Tab emphasis across cells, legend items and ticks; Enter and Space on the
//! action button; the legend hides and names show below the narrow container width; phone
//! width without sideways scroll; reduced motion removes the wave and the shimmer.

use dioxus::prelude::*;

use crate::components::series_trend_chart::{SeriesTone, non_negative};
use crate::internal::{KIT_CSS, class_list, next_id, sleep};

const CSS: Asset = asset!("/assets/time-allocation-strip.css");

/// Ticks drawn when the host gives no `tick_count`.
pub const DEFAULT_TICK_COUNT: u32 = 60;
/// Bounds of `tick_count`; out-of-range values are clamped to them.
pub const MIN_TICK_COUNT: u32 = 12;
pub const MAX_TICK_COUNT: u32 = 160;

/// Up to this many timed parts are all shown by name.
const MAX_NAMED_PARTS: usize = 4;
/// Above `MAX_NAMED_PARTS`, this many of the largest parts keep their names.
const LARGEST_KEPT: usize = 3;
/// The legend hides when one name is longer than this, or the names together exceed the total.
const LEGEND_NAME_CHARS: usize = 24;
const LEGEND_TOTAL_CHARS: usize = 48;

const MINUTE_MS: u64 = 60_000;
const HOUR_MS: u64 = 60 * MINUTE_MS;
/// Durations above this many hours read in days and hours.
const DAY_FORMAT_ABOVE_MS: u64 = 100 * HOUR_MS;

/// Delay between the first and the next tick of the wave, and the time the last tick takes to finish.
const WAVE_STEP_MS: u32 = 4;
const WAVE_TAIL_MS: u32 = 320;

/// One part of the breakdown as the host supplies it. A `ms` that is missing, negative or
/// not finite counts as zero, and such a part is not drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct TimeSlice {
    pub id: String,
    pub label: String,
    pub ms: Option<f64>,
    /// Tone of the part; `None` takes the next palette tone in part order.
    pub color: Option<SeriesTone>,
}

/// A part as drawn: a timed slice, or the merged `Other (n)` part.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub label: String,
    pub ms: f64,
    pub tone: SeriesTone,
    pub merged: bool,
}

/// A part's share of the total, as a whole percent or as `<1%`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Share {
    Percent(u32),
    UnderOne,
}

impl Share {
    /// The printed form: `24%`, or `<1%` for a part under one percent.
    pub fn text(self) -> String {
        match self {
            Self::Percent(p) => format!("{p}%"),
            Self::UnderOne => "<1%".to_string(),
        }
    }

    /// The accessible form: `24 percent`, or `less than 1 percent`.
    pub fn spoken(self) -> String {
        match self {
            Self::Percent(p) => format!("{p} percent"),
            Self::UnderOne => "less than 1 percent".to_string(),
        }
    }
}

/// A part's ms, with missing, negative and non-finite values reading as zero.
pub fn valid_ms(ms: Option<f64>) -> f64 {
    non_negative(ms.unwrap_or(0.0))
}

/// Sum of every slice's valid time.
pub fn total_ms(slices: &[TimeSlice]) -> f64 {
    slices.iter().map(|slice| valid_ms(slice.ms)).sum()
}

/// Tone for the `rank`th named part without its own colour: the series tones in order,
/// then the neutral tone.
fn palette_tone(rank: usize) -> SeriesTone {
    match rank {
        0 => SeriesTone::Series1,
        1 => SeriesTone::Series2,
        2 => SeriesTone::Series3,
        3 => SeriesTone::Series4,
        4 => SeriesTone::Series5,
        5 => SeriesTone::Series6,
        _ => SeriesTone::Muted,
    }
}

/// The parts to draw, in reading order. Only slices with time are drawn. With more than
/// four, the three largest keep their names in slice order and one `Other (n)` part takes
/// the rest.
pub fn displayed_parts(slices: &[TimeSlice]) -> Vec<Part> {
    let timed: Vec<(usize, &TimeSlice, f64)> = slices
        .iter()
        .enumerate()
        .filter_map(|(index, slice)| {
            let ms = valid_ms(slice.ms);
            (ms > 0.0).then_some((index, slice, ms))
        })
        .collect();
    if timed.len() <= MAX_NAMED_PARTS {
        return timed
            .iter()
            .enumerate()
            .map(|(rank, (_, slice, ms))| named_part(rank, slice, *ms))
            .collect();
    }
    let mut by_size = timed.clone();
    by_size.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
    let (largest, merged) = by_size.split_at(LARGEST_KEPT);
    let mut largest = largest.to_vec();
    largest.sort_by_key(|(index, _, _)| *index);
    let mut parts: Vec<Part> = largest
        .iter()
        .enumerate()
        .map(|(rank, (_, slice, ms))| named_part(rank, slice, *ms))
        .collect();
    parts.push(Part {
        label: format!("Other ({})", merged.len()),
        ms: merged.iter().map(|(_, _, ms)| ms).sum(),
        tone: SeriesTone::Muted,
        merged: true,
    });
    parts
}

fn named_part(rank: usize, slice: &TimeSlice, ms: f64) -> Part {
    Part {
        label: slice.label.clone(),
        ms,
        tone: slice.color.unwrap_or_else(|| palette_tone(rank)),
        merged: false,
    }
}

/// Whether the legend cannot hold these names, so each part cell shows its own.
pub fn names_too_long(parts: &[Part]) -> bool {
    let lengths: Vec<usize> = parts.iter().map(|p| p.label.chars().count()).collect();
    lengths.iter().any(|n| *n > LEGEND_NAME_CHARS)
        || lengths.iter().sum::<usize>() > LEGEND_TOTAL_CHARS
}

/// Each part's share of the total. Parts at least one percent of the total are rounded
/// by largest remainder so their whole percents sum to 100; the rest read `<1%`.
pub fn shares(ms: &[f64]) -> Vec<Share> {
    let total: f64 = ms.iter().sum();
    if total <= 0.0 {
        return vec![Share::Percent(0); ms.len()];
    }
    let exact: Vec<f64> = ms.iter().map(|m| m / total * 100.0).collect();
    let open: Vec<usize> = (0..ms.len()).filter(|i| exact[*i] >= 1.0).collect();
    let open_sum: f64 = open.iter().map(|i| exact[*i]).sum();
    let mut out = vec![Share::UnderOne; ms.len()];
    if open.is_empty() {
        return out;
    }
    let scaled: Vec<f64> = open.iter().map(|i| exact[*i] * 100.0 / open_sum).collect();
    let mut floors: Vec<u32> = scaled.iter().map(|v| v.floor() as u32).collect();
    let mut left = 100u32.saturating_sub(floors.iter().sum::<u32>());
    let mut order: Vec<usize> = (0..open.len()).collect();
    order.sort_by(|a, b| {
        scaled[*b]
            .fract()
            .total_cmp(&scaled[*a].fract())
            .then(a.cmp(b))
    });
    for slot in order {
        if left == 0 {
            break;
        }
        floors[slot] += 1;
        left -= 1;
    }
    for (slot, index) in open.iter().enumerate() {
        out[*index] = Share::Percent(floors[slot]);
    }
    out
}

/// Tick count after clamping to `MIN_TICK_COUNT..=MAX_TICK_COUNT`.
pub fn clamp_ticks(tick_count: u32) -> usize {
    tick_count.clamp(MIN_TICK_COUNT, MAX_TICK_COUNT) as usize
}

/// The part that owns each tick, by index into `ms`; `None` on every tick when no part has
/// time. Each part gets at least one tick and the rest split in proportion to its time.
/// `ms` holds the displayed parts, at most four, so every part fits in the clamped count.
pub fn tick_owners(ms: &[f64], tick_count: u32) -> Vec<Option<usize>> {
    let n = clamp_ticks(tick_count);
    let total: f64 = ms.iter().sum();
    if ms.is_empty() || total <= 0.0 {
        return vec![None; n];
    }
    let spare = n.saturating_sub(ms.len());
    let exact: Vec<f64> = ms.iter().map(|m| m / total * spare as f64).collect();
    let mut counts: Vec<usize> = exact.iter().map(|e| e.floor() as usize + 1).collect();
    let left = n.saturating_sub(counts.iter().sum::<usize>());
    let mut order: Vec<usize> = (0..ms.len()).collect();
    order.sort_by(|a, b| {
        exact[*b]
            .fract()
            .total_cmp(&exact[*a].fract())
            .then(a.cmp(b))
    });
    for index in order.into_iter().take(left) {
        counts[index] += 1;
    }
    counts
        .iter()
        .enumerate()
        .flat_map(|(index, count)| std::iter::repeat_n(Some(index), *count))
        .collect()
}

/// The tick that shimmers while live: the last tick of the first part.
pub fn live_tick(owners: &[Option<usize>]) -> Option<usize> {
    owners.iter().rposition(|owner| *owner == Some(0))
}

/// Hours and minutes, e.g. `38h 48m`; above 100 hours, days and hours, e.g. `4d 12h`.
pub fn default_format_duration(ms: u64) -> String {
    let minutes = ms / MINUTE_MS;
    if ms > DAY_FORMAT_ABOVE_MS {
        let hours = minutes / 60;
        format!("{}d {}h", hours / 24, hours % 24)
    } else {
        format!("{}h {}m", minutes / 60, minutes % 60)
    }
}

/// The spoken form for the accessible name, e.g. `10 hours 41 minutes`.
pub fn spoken_duration(ms: u64) -> String {
    let minutes = ms / MINUTE_MS;
    let (hours, rest) = (minutes / 60, minutes % 60);
    let unit = |n: u64, word: &str| format!("{n} {word}{}", if n == 1 { "" } else { "s" });
    match (hours, rest) {
        (0, m) => unit(m, "minute"),
        (h, 0) => unit(h, "hour"),
        (h, m) => format!("{} {}", unit(h, "hour"), unit(m, "minute")),
    }
}

fn duration_text(format: Option<Callback<u64, String>>, ms: f64) -> String {
    let ms = non_negative(ms) as u64;
    match format {
        Some(format) => format.call(ms),
        None => default_format_duration(ms),
    }
}

fn flag(on: bool) -> &'static str {
    if on { "true" } else { "false" }
}

fn default_icon() -> Element {
    rsx! {
        svg {
            view_box: "0 0 16 16",
            width: "16",
            height: "16",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.5",
            stroke_linecap: "round",
            circle { cx: "8", cy: "9", r: "5.5" }
            path { d: "M8 6.5V9l1.5 1.5M6.5 1.5h3" }
        }
    }
}

#[derive(Clone, PartialEq)]
struct TickView {
    index: usize,
    tone: &'static str,
    part: Option<usize>,
    muted: bool,
    live: bool,
}

#[derive(Clone, PartialEq)]
struct CellView {
    index: usize,
    tone: &'static str,
    name: String,
    duration: String,
    share: String,
    aria: String,
    muted: bool,
}

#[derive(Clone, PartialEq)]
struct LegendView {
    index: usize,
    tone: &'static str,
    label: String,
    muted: bool,
}

/// A total of timed parts as a tile: the total figure, a legend, a strip of ticks in
/// part order, and one cell per part with its duration and share.
#[component]
pub fn TimeAllocationStrip(
    #[props(default)] slices: Vec<TimeSlice>,
    #[props(default = DEFAULT_TICK_COUNT)] tick_count: u32,
    #[props(default)] is_live: bool,
    #[props(default = "Time Allocation".to_string(), into)] title: String,
    #[props(default)] icon: Option<Element>,
    #[props(default = "Open".to_string(), into)] action_label: String,
    #[props(default)] on_action: Option<EventHandler<()>>,
    #[props(default)] format_duration: Option<Callback<u64, String>>,
    #[props(default, into)] class_name: String,
) -> Element {
    let id = use_hook(|| format!("kit-tas-{}", next_id()));
    let title_id = format!("{id}-title");
    let mut emphasis = use_signal(|| None::<usize>);
    let mut wave = use_signal(|| true);

    let parts = displayed_parts(&slices);
    let ms: Vec<f64> = parts.iter().map(|part| part.ms).collect();
    let total = total_ms(&slices);
    let share_list = shares(&ms);
    let owners = tick_owners(&ms, tick_count);
    let tick_total = owners.len();
    let live = if is_live { live_tick(&owners) } else { None };
    let focused = emphasis().filter(|index| *index < parts.len());

    use_hook(move || {
        if cfg!(target_arch = "wasm32") {
            let wave_ms = WAVE_TAIL_MS + tick_total as u32 * WAVE_STEP_MS;
            spawn(async move {
                sleep(wave_ms).await;
                wave.set(false);
            });
        }
    });

    let ticks: Vec<TickView> = owners
        .iter()
        .enumerate()
        .map(|(index, owner)| {
            let (tone, muted) = match owner {
                Some(part) => (
                    parts[*part].tone.as_str(),
                    focused.is_some_and(|f| f != *part),
                ),
                None => ("empty", false),
            };
            TickView {
                index,
                tone,
                part: *owner,
                muted,
                live: live == Some(index),
            }
        })
        .collect();
    let cells: Vec<CellView> = parts
        .iter()
        .zip(&share_list)
        .enumerate()
        .map(|(index, (part, share))| CellView {
            index,
            tone: part.tone.as_str(),
            name: part.label.clone(),
            duration: duration_text(format_duration, part.ms),
            share: share.text(),
            aria: format!(
                "{}, {}, {}",
                part.label,
                spoken_duration(non_negative(part.ms) as u64),
                share.spoken()
            ),
            muted: focused.is_some_and(|f| f != index),
        })
        .collect();
    let legend: Vec<LegendView> = parts
        .iter()
        .enumerate()
        .map(|(index, part)| LegendView {
            index,
            tone: part.tone.as_str(),
            label: part.label.clone(),
            muted: focused.is_some_and(|f| f != index),
        })
        .collect();

    let total_text = duration_text(format_duration, total);
    let mark = icon.unwrap_or_else(default_icon);
    let names_long = names_too_long(&parts);
    let style = format!(
        "--kit-tas-n: {tick_total}; --kit-tas-cols: {}",
        parts.len().max(1)
    );
    let class = class_list("kit-tas", &class_name);
    let wave_attr = flag(wave());
    let action_handler = on_action;

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class,
            style: "{style}",
            "aria-labelledby": "{title_id}",
            "data-live": flag(live.is_some()),
            "data-names-long": flag(names_long),
            onmouseleave: move |_| emphasis.set(None),
            div { class: "kit-tas__head",
                span { class: "kit-tas__icon", "aria-hidden": "true", {mark} }
                h3 { class: "kit-tas__title", id: "{title_id}", "{title}" }
            }
            div { class: "kit-tas__summary",
                p { class: "kit-tas__total",
                    span { class: "kit-tas__total-label", "Total" }
                    span { class: "kit-tas__total-value", "{total_text}" }
                }
                ul { class: "kit-tas__legend",
                    for item in legend.clone() {
                        li {
                            key: "{item.index}",
                            class: "kit-tas__legend-item",
                            "data-tone": item.tone,
                            "data-muted": flag(item.muted),
                            onmouseenter: move |_| emphasis.set(Some(item.index)),
                            span { class: "kit-tas__swatch", "aria-hidden": "true" }
                            span { class: "kit-tas__legend-name", "{item.label}" }
                        }
                    }
                }
            }
            div {
                class: "kit-tas__strip",
                "aria-hidden": "true",
                "data-wave": wave_attr,
                for tick in ticks.clone() {
                    span {
                        key: "{tick.index}",
                        class: "kit-tas__tick",
                        "data-tone": tick.tone,
                        "data-muted": flag(tick.muted),
                        "data-live": flag(tick.live),
                        style: "--kit-tas-i: {tick.index}",
                        onmouseenter: move |_| {
                            if let Some(part) = tick.part {
                                emphasis.set(Some(part));
                            }
                        },
                    }
                }
            }
            if !cells.is_empty() {
                div { class: "kit-tas__cells",
                    for cell in cells.clone() {
                        div {
                            key: "{cell.index}",
                            class: "kit-tas__cell",
                            role: "group",
                            tabindex: "0",
                            "aria-label": "{cell.aria}",
                            "data-tone": cell.tone,
                            "data-muted": flag(cell.muted),
                            onmouseenter: move |_| emphasis.set(Some(cell.index)),
                            onfocus: move |_| emphasis.set(Some(cell.index)),
                            onblur: move |_| emphasis.set(None),
                            span { class: "kit-tas__marker", "aria-hidden": "true" }
                            span { class: "kit-tas__cell-name", "{cell.name}" }
                            span { class: "kit-tas__cell-time", "{cell.duration}" }
                            span { class: "kit-tas__cell-share", "{cell.share}" }
                        }
                    }
                }
            }
            if let Some(handler) = action_handler {
                button {
                    class: "kit-tas__action",
                    r#type: "button",
                    onclick: move |_| handler.call(()),
                    "{action_label}"
                }
            }
        }
    }
}
