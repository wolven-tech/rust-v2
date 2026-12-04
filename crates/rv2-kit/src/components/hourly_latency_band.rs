//! Hourly latency band: how quickly an agent answers across the day. Each hour is one
//! vertical band from its typical response time (p50) up to its slow-tail time (p95),
//! with a target line for the slow-tail limit and a summary column for the current hour
//! and the range across the visible hours.
//!
//! Design choice: the plot is laid out in percent of its width and height, not drawn in
//! an SVG viewBox, so a new hour or a new scale glides through CSS transitions on the
//! hour's `left` and the band's `bottom` and `height`. Hours are keyed by label, so an
//! hour keeps its element while the window moves.
//! Design choice: the scale is 1.2 times the larger of the 90th-percentile p95 and the
//! target. A band whose p95 is above that is cut at the top with a break mark.
//! Design choice: a value that is NaN, infinite or negative is not drawn; its hour keeps
//! its label slot.
//! Design choice: a p95 below its p50 is swapped for drawing. The detail keeps each value
//! in its given role.
//! Design choice: the caption reads "Slow tail" when any visible hour is over the target,
//! not only the current one.
//! Design choice: the plot releases a selected hour when it loses focus. That covers a
//! click outside it and Tab away from it.
//! Not implemented: the oldest band does not fade out at the leading edge; its element is
//! removed at once.
//! Not implemented: the label budget is fixed (12 labels, or 6 when a label is longer than
//! three characters). It is not measured from the container width.
//! Browser checks: growth from the midline on first view, glide on a new hour and on a
//! scale change, the selection fade, Left, Right, Home, End and Escape on the focused plot,
//! popover alignment at both edges, the card at a narrow container width, reduced motion.

use dioxus::prelude::*;

use crate::components::series_trend_chart::group_digits;
use crate::internal::{KIT_CSS, class_list, next_id};

const CSS: Asset = asset!("/assets/hourly-latency-band.css");

/// Scale headroom above the larger of the 90th-percentile p95 and the target.
const CEILING_HEADROOM: f64 = 1.2;
const LABEL_BUDGET: usize = 12;
const LONG_LABEL_BUDGET: usize = 6;
/// Labels longer than this many characters use the smaller budget.
const LONG_LABEL_CHARS: usize = 3;

/// One hour of response times, in milliseconds. A missing value is `f64::NAN`.
#[derive(Clone, Debug, PartialEq)]
pub struct HourPoint {
    /// Unique within `hours`. It keys the band, so the band stays with its hour as the window moves.
    pub label: String,
    /// Typical response time for the hour.
    pub p50_ms: f64,
    /// Slow-tail response time for the hour.
    pub p95_ms: f64,
    /// Runs in the hour, shown in its detail.
    pub runs: Option<u32>,
}

/// A keyboard move through the hours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HourMove {
    Earlier,
    Later,
    Oldest,
    Newest,
}

/// `value` when it is finite and not negative.
pub fn valid_ms(value: f64) -> Option<f64> {
    (value.is_finite() && value >= 0.0).then_some(value)
}

/// `(low, high)` of an hour's band: its p50 and p95, in the order drawn. `None` when either is missing.
pub fn band_bounds(hour: &HourPoint) -> Option<(f64, f64)> {
    let a = valid_ms(hour.p50_ms)?;
    let b = valid_ms(hour.p95_ms)?;
    Some((a.min(b), a.max(b)))
}

/// Top of the scale: the larger of the 90th-percentile high and the target, with headroom.
/// Falls back to 1 ms when there is nothing to scale.
pub fn ceiling_ms(hours: &[HourPoint], target_ms: Option<f64>) -> f64 {
    let mut highs: Vec<f64> = hours
        .iter()
        .filter_map(band_bounds)
        .map(|(_, high)| high)
        .collect();
    highs.sort_by(f64::total_cmp);
    // Nearest rank: the value at 90 percent of the count, rounded up.
    let p90 = if highs.is_empty() {
        0.0
    } else {
        highs[(highs.len() * 9).div_ceil(10) - 1]
    };
    let target = target_ms.and_then(valid_ms).unwrap_or(0.0);
    let base = p90.max(target);
    if base > 0.0 {
        base * CEILING_HEADROOM
    } else {
        1.0
    }
}

/// Share of the plot height for `value`, held inside the plot.
pub fn height_ratio(value: f64, ceiling: f64) -> f64 {
    (value / ceiling).clamp(0.0, 1.0)
}

/// True when the slow tail runs past the scale and is cut.
pub fn is_cut(high: f64, ceiling: f64) -> bool {
    high > ceiling
}

/// True when `value` is above the target. Never true without a target.
pub fn over_target(value: f64, target_ms: Option<f64>) -> bool {
    target_ms.is_some_and(|target| value > target)
}

/// Visible hour label. A plain hour number reads as that hour on the hour: `"9"` is `"09:00"`.
pub fn hour_title(label: &str) -> String {
    let plain = !label.is_empty() && label.len() <= 2 && label.bytes().all(|b| b.is_ascii_digit());
    if plain && let Ok(hour) = label.parse::<u32>() {
        return format!("{hour:02}:00");
    }
    label.to_string()
}

/// Milliseconds below one second, seconds with one decimal from one second up.
pub fn default_format_ms(ms: f64) -> String {
    let rounded = ms.round();
    if rounded < 1000.0 {
        format!("{rounded:.0}ms")
    } else {
        format!("{:.1}s", ms / 1000.0)
    }
}

/// Spelled-out duration for the accessible description. `adjective` gives the singular
/// compound form used before a noun: "2.0 second target".
fn spoken_ms(ms: f64, adjective: bool) -> String {
    let rounded = ms.round();
    let (amount, unit) = if rounded < 1000.0 {
        (format!("{rounded:.0}"), "millisecond")
    } else {
        (format!("{:.1}", ms / 1000.0), "second")
    };
    let plural = if adjective || amount == "1" { "" } else { "s" };
    format!("{amount} {unit}{plural}")
}

/// Accessible description of one hour: label, runs, p95, p50, and a breach in words.
pub fn describe_hour(hour: &HourPoint, target_ms: Option<f64>) -> String {
    let mut parts = vec![hour_title(&hour.label)];
    if let Some(runs) = hour.runs {
        let unit = if runs == 1 { "run" } else { "runs" };
        parts.push(format!("{} {unit}", group_digits(f64::from(runs))));
    }
    if let Some(p95) = valid_ms(hour.p95_ms) {
        parts.push(format!("p95 {}", spoken_ms(p95, false)));
    }
    if let Some(p50) = valid_ms(hour.p50_ms) {
        parts.push(format!("p50 {}", spoken_ms(p50, false)));
    }
    if let Some(target) = target_ms.and_then(valid_ms)
        && breaches(hour, Some(target))
    {
        parts.push(format!("above the {} target", spoken_ms(target, true)));
    }
    parts.join(", ")
}

/// Lowest low and highest high across the hours that have a band.
pub fn headline(hours: &[HourPoint]) -> Option<(f64, f64)> {
    let bounds: Vec<(f64, f64)> = hours.iter().filter_map(band_bounds).collect();
    if bounds.is_empty() {
        return None;
    }
    let low = bounds
        .iter()
        .map(|(low, _)| *low)
        .fold(f64::INFINITY, f64::min);
    let high = bounds
        .iter()
        .map(|(_, high)| *high)
        .fold(f64::NEG_INFINITY, f64::max);
    Some((low, high))
}

/// Status word under the headline range. Empty when no hour has a band.
pub fn caption(hours: &[HourPoint], target_ms: Option<f64>) -> &'static str {
    if headline(hours).is_none() {
        ""
    } else if hours.iter().any(|hour| breaches(hour, target_ms)) {
        "Slow tail"
    } else {
        "Stable range"
    }
}

/// True when the hour's band reaches above the target.
fn breaches(hour: &HourPoint, target_ms: Option<f64>) -> bool {
    band_bounds(hour).is_some_and(|(_, high)| over_target(high, target_ms))
}

/// Hour indices to label along the baseline, counted back from the newest so it always shows.
pub fn label_marks(labels: &[String]) -> Vec<usize> {
    let count = labels.len();
    let long = labels
        .iter()
        .any(|label| label.chars().count() > LONG_LABEL_CHARS);
    let budget = if long {
        LONG_LABEL_BUDGET
    } else {
        LABEL_BUDGET
    };
    if count <= budget {
        return (0..count).collect();
    }
    let step = count.div_ceil(budget);
    (0..count)
        .filter(|i| (count - 1 - i).is_multiple_of(step))
        .collect()
}

/// Keyboard selection. With nothing selected, any arrow key selects the newest hour.
pub fn step_hour(current: Option<usize>, count: usize, movement: HourMove) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let last = count - 1;
    let current = current.map(|i| i.min(last));
    Some(match (movement, current) {
        (HourMove::Oldest, _) => 0,
        (HourMove::Newest, _) => last,
        (HourMove::Earlier, Some(i)) => i.saturating_sub(1),
        (HourMove::Later, Some(i)) => (i + 1).min(last),
        (HourMove::Earlier | HourMove::Later, None) => last,
    })
}

/// Shared scale of every band in one render.
struct Scale {
    count: usize,
    ceiling: f64,
    target: Option<f64>,
    format_ms: fn(f64) -> String,
}

#[derive(Clone)]
struct BandView {
    style: String,
    normal: Option<String>,
    over: Option<String>,
    cut: bool,
}

#[derive(Clone)]
struct Popover {
    align: &'static str,
    bottom: String,
    title: String,
    runs: Option<String>,
    p95: String,
    p50: String,
    over: bool,
}

#[derive(Clone)]
struct HourSlot {
    index: usize,
    key: String,
    left: String,
    band: Option<BandView>,
    picked: bool,
    current: bool,
    popover: Option<Popover>,
}

fn band_view(low: f64, high: f64, scale: &Scale) -> BandView {
    let ceiling = scale.ceiling;
    let low_r = height_ratio(low, ceiling);
    let high_r = height_ratio(high, ceiling);
    let span = high_r - low_r;
    // The midline is where the first-view growth starts, expressed inside the band.
    let origin = if span > 0.0 {
        (high_r - 0.5) / span * 100.0
    } else {
        50.0
    };
    let style = format!(
        "bottom: {:.3}%; height: {:.3}%; transform-origin: 50% {origin:.3}%;",
        low_r * 100.0,
        span.max(0.0) * 100.0
    );
    let mut normal = None;
    let mut over = None;
    if span > 0.0 {
        let part = |from: f64, to: f64| {
            format!(
                "bottom: {:.3}%; height: {:.3}%;",
                (from - low_r) / span * 100.0,
                (to - from) / span * 100.0
            )
        };
        match scale.target.map(|target| height_ratio(target, ceiling)) {
            None => normal = Some(part(low_r, high_r)),
            Some(target_r) => {
                let normal_top = high_r.min(target_r);
                let over_bottom = low_r.max(target_r);
                if normal_top > low_r {
                    normal = Some(part(low_r, normal_top));
                }
                if high_r > over_bottom {
                    over = Some(part(over_bottom, high_r));
                }
            }
        }
    }
    BandView {
        style,
        normal,
        over,
        cut: is_cut(high, ceiling),
    }
}

fn popover_view(index: usize, hour: &HourPoint, scale: &Scale, band_top: f64) -> Popover {
    let position = (index as f64 + 0.5) / scale.count as f64;
    let align = if position < 0.25 {
        "start"
    } else if position > 0.75 {
        "end"
    } else {
        "middle"
    };
    Popover {
        align,
        bottom: format!("calc({band_top:.3}% + 8px)"),
        title: hour_title(&hour.label),
        runs: hour.runs.map(|runs| group_digits(f64::from(runs))),
        p95: valid_ms(hour.p95_ms).map_or("–".to_string(), scale.format_ms),
        p50: valid_ms(hour.p50_ms).map_or("–".to_string(), scale.format_ms),
        over: breaches(hour, scale.target),
    }
}

fn hour_slot(index: usize, hour: &HourPoint, scale: &Scale, shown: bool, picked: bool) -> HourSlot {
    let pct = 100.0 / scale.count.max(1) as f64;
    let band_top =
        band_bounds(hour).map_or(0.0, |(_, high)| height_ratio(high, scale.ceiling) * 100.0);
    HourSlot {
        index,
        key: hour.label.clone(),
        left: format!("left: {:.3}%; width: {pct:.3}%;", index as f64 * pct),
        band: band_bounds(hour).map(|(low, high)| band_view(low, high, scale)),
        picked,
        current: index + 1 == scale.count,
        popover: shown.then(|| popover_view(index, hour, scale, band_top)),
    }
}

fn pulse_mark() -> Element {
    rsx! {
        svg { class: "kit-latency__pulse", view_box: "0 0 16 16", "aria-hidden": "true",
            polyline { points: "1,8 4,8 6,3 9,13 11,8 15,8" }
        }
    }
}

/// Hourly latency band: one band per hour from p50 to p95, a target line, a summary of the
/// current hour and the range, and a keyboard-operable plot.
///
/// Keyboard: Tab enters the plot; Left and Right select an hour; Home and End jump to the
/// oldest and newest; Escape releases the selection. Clicking a band selects it, and a
/// second click releases it.
#[component]
pub fn HourlyLatencyBand(
    hours: Vec<HourPoint>,
    #[props(default)] target_ms: Option<f64>,
    #[props(default = "Latency Range".to_string(), into)] heading: String,
    #[props(default)] title_mark: Option<Element>,
    #[props(default = "Open".to_string(), into)] action_label: String,
    #[props(default)] on_action: Option<EventHandler<()>>,
    #[props(default = default_format_ms as fn(f64) -> String)] format_ms: fn(f64) -> String,
    #[props(default, into)] class_name: String,
) -> Element {
    let mut selected = use_signal(|| None::<usize>);
    let mut hovered = use_signal(|| None::<usize>);
    let ids = use_hook(|| format!("kit-latency-{}", next_id()));
    let description_id = format!("{ids}-desc");

    let count = hours.len();
    let target = target_ms.and_then(valid_ms);
    let ceiling = ceiling_ms(&hours, target);
    let scale = Scale {
        count,
        ceiling,
        target,
        format_ms,
    };
    let chosen = selected().filter(|i| *i < count);
    let detail = hovered().filter(|i| *i < count).or(chosen);

    let slots: Vec<HourSlot> = hours
        .iter()
        .enumerate()
        .map(|(i, hour)| hour_slot(i, hour, &scale, detail == Some(i), chosen == Some(i)))
        .collect();

    let pct = 100.0 / count.max(1) as f64;
    let labels_text: Vec<String> = hours.iter().map(|hour| hour_title(&hour.label)).collect();
    let label_items: Vec<(usize, String, &'static str, String)> = label_marks(&labels_text)
        .into_iter()
        .map(|i| {
            let anchor = if i == 0 {
                "start"
            } else if i + 1 == count {
                "end"
            } else {
                "middle"
            };
            (
                i,
                labels_text[i].clone(),
                anchor,
                format!("left: {:.3}%", (i as f64 + 0.5) * pct),
            )
        })
        .collect();

    let target_line = target.map(|t| {
        (
            format!("bottom: {:.3}%;", height_ratio(t, ceiling) * 100.0),
            format!("Target {}", format_ms(t)),
        )
    });

    let now_p95 = hours.last().and_then(|hour| valid_ms(hour.p95_ms));
    let now_text = now_p95.map_or("–".to_string(), format_ms);
    let now_over = now_p95.is_some_and(|p95| over_target(p95, target));
    let range_text = headline(&hours).map_or("–".to_string(), |(low, high)| {
        format!("{} – {}", format_ms(low), format_ms(high))
    });
    let caption_text = caption(&hours, target);
    let slow = hours.iter().any(|hour| breaches(hour, target));

    let group_label = format!(
        "Latency by hour, {count} hour{}; arrow keys show each one",
        if count == 1 { "" } else { "s" }
    );
    let description = detail
        .map(|i| describe_hour(&hours[i], target))
        .unwrap_or_default();
    let described_by = detail.map(|_| description_id.clone());

    let root_class = class_list(
        if on_action.is_some() {
            "kit-latency kit-latency--action"
        } else {
            "kit-latency"
        },
        &class_name,
    );
    let mark = title_mark.unwrap_or_else(pulse_mark);

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        div { class: "{root_class}", "data-breach": slow.then_some("true"),
            header { class: "kit-latency__head",
                span { class: "kit-latency__mark", {mark} }
                h3 { class: "kit-latency__title", "{heading}" }
            }
            div { class: "kit-latency__body",
                div { class: "kit-latency__summary",
                    div { class: "kit-latency__now", "data-over": now_over.then_some("true"),
                        span { class: "kit-latency__now-tag", "Now" }
                        span { class: "kit-latency__now-value", "{now_text}" }
                    }
                    div { class: "kit-latency__range",
                        span { class: "kit-latency__figure", "{range_text}" }
                        span {
                            class: "kit-latency__caption",
                            "data-state": if slow { "slow" } else { "stable" },
                            "{caption_text}"
                        }
                    }
                }
                div { class: "kit-latency__chart",
                    div {
                        class: "kit-latency__plot",
                        role: "group",
                        tabindex: "0",
                        "aria-label": "{group_label}",
                        "aria-roledescription": "chart",
                        "aria-describedby": described_by,
                        "data-selecting": chosen.map(|_| "true"),
                        onblur: move |_| selected.set(None),
                        onkeydown: move |event: KeyboardEvent| {
                            let movement = match event.key() {
                                Key::ArrowLeft => Some(HourMove::Earlier),
                                Key::ArrowRight => Some(HourMove::Later),
                                Key::Home => Some(HourMove::Oldest),
                                Key::End => Some(HourMove::Newest),
                                Key::Escape => {
                                    selected.set(None);
                                    hovered.set(None);
                                    None
                                }
                                _ => None,
                            };
                            if let Some(movement) = movement {
                                event.prevent_default();
                                hovered.set(None);
                                let next = step_hour(selected().filter(|i| *i < count), count, movement);
                                selected.set(next);
                            }
                        },
                        if let Some((style, text)) = target_line {
                            div { class: "kit-latency__target", style: "{style}",
                                span { class: "kit-latency__target-label", "{text}" }
                            }
                        }
                        for slot in slots {
                            div {
                                key: "{slot.key}",
                                class: "kit-latency__hour",
                                style: "{slot.left}",
                                "data-selected": slot.picked.then_some("true"),
                                "data-current": slot.current.then_some("true"),
                                onmouseenter: move |_| hovered.set(Some(slot.index)),
                                onmouseleave: move |_| hovered.set(None),
                                onclick: move |_| {
                                    let next = if selected() == Some(slot.index) {
                                        None
                                    } else {
                                        Some(slot.index)
                                    };
                                    selected.set(next);
                                },
                                if let Some(band) = slot.band.clone() {
                                    div {
                                        class: "kit-latency__band",
                                        style: "{band.style}",
                                        "data-breach": band.over.as_ref().map(|_| "true"),
                                        if let Some(seg) = band.normal.clone() {
                                            div { class: "kit-latency__seg kit-latency__seg--normal", style: "{seg}" }
                                        }
                                        if let Some(seg) = band.over.clone() {
                                            div { class: "kit-latency__seg kit-latency__seg--over", style: "{seg}" }
                                        }
                                        if band.cut {
                                            div { class: "kit-latency__break", "aria-hidden": "true" }
                                        }
                                    }
                                }
                                if let Some(pop) = slot.popover.clone() {
                                    div {
                                        class: "kit-latency__popover",
                                        "data-align": pop.align,
                                        "aria-hidden": "true",
                                        style: "bottom: {pop.bottom};",
                                        div { class: "kit-latency__pop-title", "{pop.title}" }
                                        if let Some(runs) = pop.runs.clone() {
                                            div { class: "kit-latency__pop-row",
                                                span { "Runs" }
                                                span { class: "kit-latency__pop-value", "{runs}" }
                                            }
                                        }
                                        div { class: "kit-latency__pop-row",
                                            span { "p95" }
                                            span { class: "kit-latency__pop-value", "{pop.p95}" }
                                        }
                                        div { class: "kit-latency__pop-row",
                                            span { "p50" }
                                            span { class: "kit-latency__pop-value", "{pop.p50}" }
                                        }
                                        if pop.over {
                                            div { class: "kit-latency__pop-flag", "Above target" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "kit-latency__labels", "aria-hidden": "true",
                        for (i, text, anchor, style) in label_items {
                            span {
                                key: "{i}",
                                class: "kit-latency__label",
                                "data-anchor": anchor,
                                style: "{style}",
                                "{text}"
                            }
                        }
                    }
                }
            }
            span { id: "{description_id}", class: "kit-sr", "{description}" }
            if let Some(handler) = on_action {
                button {
                    r#type: "button",
                    class: "kit-latency__action",
                    onclick: move |_| handler.call(()),
                    "{action_label}"
                }
            }
        }
    }
}
