//! Per-run token ceiling: the tokens an agent's recent runs consumed, one bar per run,
//! against a per-run limit. The average leads the card, runs over the limit are counted
//! in words, and the part of a bar above the limit is marked.
//!
//! Design choice: the scale comes from the bulk of the runs. Its top is 115% of the larger
//! of the 90th percentile and the limit, so one outlier does not flatten the rest. A bar
//! taller than the top is cut and carries a break mark.
//! Design choice: runs sit at the trailing edge of the strip, so a new run pushes the
//! others one slot toward the leading edge. Past `VISIBLE_SLOTS` the strip widens and its
//! leading edge fades; the readout is placed by percentage, so it follows its bar without
//! measuring the DOM.
//! Design choice: a model without `color` takes the next of five chart-series swatches in
//! list order; a model with `color` takes none. A run with no listed model is muted.
//! Design choice: no script. Hover, focus and keys are Dioxus events and motion is CSS, so
//! the reduced-motion query covers every transition and the glide.
//! Not implemented: scale labels between zero and the limit. Only the base and the limit
//! are labelled.
//! Not implemented: dragging across the bars. A press selects a run; the arrow keys step.
//! Browser checks: first-view rise, the glide when a run is pushed in, the cut outlier and
//! its break mark, the hover readout and selection fade, Left/Right/Home/End/Escape on the
//! focused chart, the legend's "+n more" entry, the limit pill hiding in a narrow card,
//! no horizontal page scroll at phone width, and reduced motion removing the glide.

use dioxus::prelude::*;

use crate::components::series_trend_chart::{IndexMove, SeriesTone, compact_number, step_index};
use crate::internal::{KIT_CSS, class_list, next_id};

const CSS: Asset = asset!("/assets/per-run-token-ceiling.css");

/// Slots shown at full width. Past this the strip widens and its leading edge fades.
pub const VISIBLE_SLOTS: usize = 30;
/// viewBox units per slot. The viewBox is `slots * SLOT_WIDTH` wide and 100 units tall.
const SLOT_WIDTH: f64 = 20.0;
const BAR_WIDTH: f64 = 12.0;
/// Units kept clear above the scale top, so a cut bar still shows its break mark.
const PLOT_TOP: f64 = 8.0;
const PLOT_BOTTOM: f64 = 100.0;
const HEADROOM: f64 = 1.15;
const PERCENTILE: f64 = 0.9;
/// With more models than this, the legend shows `LEGEND_SHOWN` and a "+n more" entry.
const LEGEND_MAX: usize = 4;
const LEGEND_SHOWN: usize = 3;
const ROTATION: [SeriesTone; 5] = [
    SeriesTone::Series1,
    SeriesTone::Series2,
    SeriesTone::Series3,
    SeriesTone::Series4,
    SeriesTone::Series5,
];

/// One agent run. `id` keeps its bar in place as new runs arrive.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub id: String,
    pub tokens: f64,
    /// Id of the model that served the run.
    pub model: Option<String>,
    /// Short caption; the readout shows it in place of `id` when present.
    pub label: Option<String>,
}

/// A model that served runs. `color` is a chart-series tone; without it the model takes a
/// rotation swatch.
#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub color: Option<SeriesTone>,
}

/// Geometry of one bar in viewBox units. `body` is the in-budget part, or the whole bar;
/// `over` is the part above the limit, as (y, height).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarGeometry {
    pub slot_x: f64,
    pub body: (f64, f64),
    pub over: Option<(f64, f64)>,
    pub cut: bool,
}

/// A token count the chart plots: finite and not negative. Anything else is left out.
pub fn usable_tokens(value: f64) -> Option<f64> {
    (value.is_finite() && value >= 0.0).then_some(value)
}

fn usable_limit(limit: f64) -> f64 {
    if limit.is_finite() && limit >= 0.0 {
        limit
    } else {
        0.0
    }
}

/// The runs that are plotted, averaged and counted, in their given order.
pub fn valid_runs(runs: &[Run]) -> Vec<Run> {
    runs.iter()
        .filter(|run| usable_tokens(run.tokens).is_some())
        .cloned()
        .collect()
}

/// Mean of the counts; zero when there are none.
pub fn average_tokens(tokens: &[f64]) -> f64 {
    if tokens.is_empty() {
        0.0
    } else {
        tokens.iter().sum::<f64>() / tokens.len() as f64
    }
}

/// Tokens above the limit; zero when the run is within it.
pub fn over_by(tokens: f64, limit: f64) -> f64 {
    (tokens - limit).max(0.0)
}

/// Runs strictly above the limit. A run exactly at the limit is within budget.
pub fn over_budget_count(tokens: &[f64], limit: f64) -> usize {
    tokens.iter().filter(|value| **value > limit).count()
}

/// "none over budget", "1 over budget", "3 over budget".
pub fn over_budget_text(count: usize) -> String {
    match count {
        0 => "none over budget".to_string(),
        n => format!("{n} over budget"),
    }
}

/// The same count, worded for the chart's accessible name.
pub fn over_limit_words(count: usize) -> String {
    match count {
        0 => "none over the limit".to_string(),
        n => format!("{n} over the limit"),
    }
}

/// "1 run", "26 runs".
pub fn runs_words(count: usize) -> String {
    if count == 1 {
        "1 run".to_string()
    } else {
        format!("{count} runs")
    }
}

/// Nearest-rank percentile of `tokens`; zero when empty.
pub fn percentile(tokens: &[f64], p: f64) -> f64 {
    if tokens.is_empty() {
        return 0.0;
    }
    let mut sorted = tokens.to_vec();
    sorted.sort_by(f64::total_cmp);
    let rank = ((p * sorted.len() as f64).ceil() as usize).clamp(1, sorted.len());
    sorted[rank - 1]
}

/// Top of the scale: headroom above the larger of the 90th percentile and the limit.
pub fn ceiling_for(tokens: &[f64], limit: f64) -> f64 {
    let base = percentile(tokens, PERCENTILE).max(limit);
    if base > 0.0 { base * HEADROOM } else { 1.0 }
}

/// Height of `value` in viewBox units on a scale topped at `ceiling`, clamped to the plot.
fn value_y(value: f64, ceiling: f64) -> f64 {
    PLOT_BOTTOM - (value / ceiling).clamp(0.0, 1.0) * (PLOT_BOTTOM - PLOT_TOP)
}

/// Geometry of a bar for `tokens` in the slot whose left edge is `slot_x`.
pub fn bar_geometry(tokens: f64, limit: f64, ceiling: f64, slot_x: f64) -> BarGeometry {
    let top = value_y(tokens, ceiling);
    let limit_y = value_y(limit, ceiling);
    let cut = tokens > ceiling;
    if tokens > limit {
        BarGeometry {
            slot_x,
            body: (limit_y, PLOT_BOTTOM - limit_y),
            over: Some((top, limit_y - top)),
            cut,
        }
    } else {
        BarGeometry {
            slot_x,
            body: (top, PLOT_BOTTOM - top),
            over: None,
            cut,
        }
    }
}

/// Horizontal anchor of the readout for run `index` of `count`, as a fraction of the chart
/// area. Clamped so the readout stays inside the card at phone width.
pub fn readout_fraction(index: usize, count: usize) -> f64 {
    let from_trailing = count.saturating_sub(index) as f64 - 0.5;
    (1.0 - from_trailing / VISIBLE_SLOTS as f64).clamp(0.2, 0.65)
}

/// Run the readout describes: hover wins, then the selection, then (with focus) the latest.
pub fn readout_index(
    hovered: Option<usize>,
    selected: Option<usize>,
    focused: bool,
    count: usize,
) -> Option<usize> {
    let latest = count.checked_sub(1);
    let picked = hovered
        .or(selected)
        .or(if focused { latest } else { None })?;
    (picked < count).then_some(picked)
}

/// Selection after a key on the focused chart, or `None` when the key does nothing.
/// Arrows step from the selected run, or from the latest run when none is selected.
/// The outer `Option` is "handled"; the inner one is the new selection.
pub fn key_selection(selected: Option<usize>, count: usize, key: &Key) -> Option<Option<usize>> {
    if count == 0 {
        return None;
    }
    let cursor = selected.unwrap_or(count - 1);
    match key {
        Key::ArrowLeft => step_index(Some(cursor), count, IndexMove::Prev).map(Some),
        Key::ArrowRight => step_index(Some(cursor), count, IndexMove::Next).map(Some),
        Key::Home => Some(Some(0)),
        Key::End => Some(Some(count - 1)),
        Key::Escape => Some(None),
        _ => None,
    }
}

/// How many legend entries are drawn, and how many are folded into "+n more".
pub fn legend_split(model_count: usize) -> (usize, usize) {
    if model_count > LEGEND_MAX {
        (LEGEND_SHOWN, model_count - LEGEND_SHOWN)
    } else {
        (model_count, 0)
    }
}

/// Tone of each model, in list order: its own `color`, or the next rotation swatch.
pub fn model_tones(models: &[Model]) -> Vec<SeriesTone> {
    let mut rotation = 0;
    models
        .iter()
        .map(|model| match model.color {
            Some(tone) => tone,
            None => {
                let tone = ROTATION[rotation % ROTATION.len()];
                rotation += 1;
                tone
            }
        })
        .collect()
}

/// Index into `models` of the run's model, when the run names a listed one.
pub fn model_index(run: &Run, models: &[Model]) -> Option<usize> {
    let id = run.model.as_deref()?;
    models.iter().position(|model| model.id == id)
}

fn run_tone(run: &Run, models: &[Model], tones: &[SeriesTone]) -> SeriesTone {
    model_index(run, models).map_or(SeriesTone::Muted, |index| tones[index])
}

/// Accessible name of the chart group.
pub fn chart_name(average_text: &str, count: usize, over: usize) -> String {
    format!(
        "Tokens per run, average {average_text}, {}, {} – arrow keys show each one",
        runs_words(count),
        over_limit_words(over)
    )
}

/// The break mark across a cut bar whose left edge is `bar_x`.
fn break_mark(bar_x: f64) -> String {
    let x0 = bar_x - 2.0;
    let x1 = bar_x + BAR_WIDTH + 2.0;
    let y = PLOT_TOP + 6.0;
    format!(
        "M{x0} {} L{x1} {} M{x0} {} L{x1} {}",
        y + 2.0,
        y - 2.0,
        y + 5.0,
        y + 1.0
    )
}

/// One run's bar, as the inline styles the SVG and the CSS glide use.
#[derive(Clone, Debug, PartialEq)]
struct BarView {
    slot_style: String,
    body_style: String,
    over_style: Option<String>,
    cut_path: Option<String>,
    over: bool,
    tone: &'static str,
}

/// The readout for the run it describes.
#[derive(Clone, Debug, PartialEq)]
struct ReadoutView {
    identity: String,
    model: Option<String>,
    tokens_text: String,
    over_amount: Option<String>,
    tone: &'static str,
    style: String,
}

/// A card of the tokens each recent run used against a per-run limit. Left and Right step
/// through the runs, Home and End jump to the ends, Escape releases the selection.
#[component]
pub fn PerRunTokenCeiling(
    #[props(default = "Token Budget".to_string(), into)] title: String,
    runs: Vec<Run>,
    limit: f64,
    models: Vec<Model>,
    #[props(default)] icon: Option<Element>,
    #[props(default)] on_open: Option<EventHandler<()>>,
    #[props(default = "Open".to_string(), into)] action_label: String,
    #[props(default = compact_number as fn(f64) -> String)] format_tokens: fn(f64) -> String,
    #[props(default, into)] class_name: String,
) -> Element {
    let uid = use_hook(next_id);
    let mut selected = use_signal(|| None::<usize>);
    let mut hovered = use_signal(|| None::<usize>);
    let mut focused = use_signal(|| false);

    let limit = usable_limit(limit);
    let plotted = valid_runs(&runs);
    let tokens: Vec<f64> = plotted.iter().map(|run| run.tokens).collect();
    let count = plotted.len();
    let over = over_budget_count(&tokens, limit);
    let ceiling = ceiling_for(&tokens, limit);
    let slots = count.max(VISIBLE_SLOTS);
    let width = slots as f64 * SLOT_WIDTH;
    let area_percent = slots as f64 / VISIBLE_SLOTS as f64 * 100.0;
    let scrolled = count > VISIBLE_SLOTS;
    let average_text = format_tokens(average_tokens(&tokens));
    let limit_text = format_tokens(limit);
    let zero_text = format_tokens(0.0);
    let limit_y = value_y(limit, ceiling);
    let tones = model_tones(&models);
    let current = selected().filter(|index| *index < count);
    let readout = readout_index(hovered(), current, focused(), count);
    let readout_id = format!("kit-ceiling-readout-{uid}");

    let pad = (SLOT_WIDTH - BAR_WIDTH) / 2.0;
    let bars: Vec<(usize, String, BarView)> = plotted
        .iter()
        .enumerate()
        .map(|(index, run)| {
            let position = slots - count + index;
            let slot_x = position as f64 * SLOT_WIDTH;
            let geometry = bar_geometry(run.tokens, limit, ceiling, slot_x);
            let (body_y, body_height) = geometry.body;
            let view = BarView {
                slot_style: format!("transform: translateX({slot_x}px)"),
                body_style: format!("y: {body_y}px; height: {body_height}px; --kit-i: {position}"),
                over_style: geometry
                    .over
                    .map(|(y, height)| format!("y: {y}px; height: {height}px")),
                cut_path: geometry.cut.then(|| break_mark(slot_x + pad)),
                over: geometry.over.is_some(),
                tone: run_tone(run, &models, &tones).as_str(),
            };
            (index, run.id.clone(), view)
        })
        .collect();

    let readout_view = readout.map(|index| {
        let run = &plotted[index];
        ReadoutView {
            identity: run.label.clone().unwrap_or_else(|| run.id.clone()),
            model: model_index(run, &models).map(|i| models[i].name.clone()),
            tokens_text: format_tokens(run.tokens),
            over_amount: (run.tokens > limit).then(|| format_tokens(over_by(run.tokens, limit))),
            tone: run_tone(run, &models, &tones).as_str(),
            style: format!(
                "left: calc(var(--kit-ceiling-axis) + (100% - var(--kit-ceiling-axis)) * {:.4})",
                readout_fraction(index, count)
            ),
        }
    });
    let described_by = readout_view.as_ref().map(|_| readout_id.clone());

    let (shown, more) = legend_split(models.len());
    let legend: Vec<(String, String, &'static str)> = models
        .iter()
        .zip(tones.iter())
        .take(shown)
        .map(|(model, tone)| (model.id.clone(), model.name.clone(), tone.as_str()))
        .collect();
    let more_text = (more > 0).then(|| format!("+{more} more"));
    let chart_label = chart_name(&average_text, count, over);
    let over_text = over_budget_text(over);
    let class = class_list("kit-ceiling", &class_name);

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section { class: class,
            header { class: "kit-ceiling__head",
                div { class: "kit-ceiling__title",
                    span { class: "kit-ceiling__icon", "aria-hidden": "true",
                        if let Some(icon) = icon {
                            {icon}
                        } else {
                            svg { class: "kit-ceiling__mark", view_box: "0 0 16 16",
                                rect { x: 1.5, y: 8.0, width: 3.0, height: 6.5, rx: 1.0 }
                                rect { x: 6.5, y: 4.5, width: 3.0, height: 10.0, rx: 1.0 }
                                rect { x: 11.5, y: 1.5, width: 3.0, height: 13.0, rx: 1.0 }
                            }
                        }
                    }
                    h3 { class: "kit-ceiling__heading", "{title}" }
                }
                if let Some(handler) = on_open {
                    button {
                        class: "kit-ceiling__action",
                        r#type: "button",
                        onclick: move |_| handler.call(()),
                        "{action_label}"
                    }
                }
            }
            div { class: "kit-ceiling__summary",
                p { class: "kit-ceiling__avg",
                    span { class: "kit-ceiling__avg-value", "{average_text}" }
                    span { class: "kit-ceiling__avg-label", "avg / run" }
                }
                span { class: "kit-ceiling__limit-pill", "LIMIT {limit_text}" }
                span {
                    class: "kit-ceiling__over",
                    "data-over": (over > 0).then_some("true"),
                    "aria-live": "polite",
                    "{over_text}"
                }
            }
            div {
                class: "kit-ceiling__plot",
                role: "group",
                tabindex: "0",
                "aria-label": chart_label,
                "aria-describedby": described_by,
                onkeydown: move |event: KeyboardEvent| {
                    if let Some(next) = key_selection(current, count, &event.key()) {
                        event.prevent_default();
                        selected.set(next);
                    }
                },
                onfocus: move |_| focused.set(true),
                onblur: move |_| focused.set(false),
                onmouseleave: move |_| hovered.set(None),
                div { class: "kit-ceiling__frame",
                    div { class: "kit-ceiling__axis", "aria-hidden": "true",
                        span { class: "kit-ceiling__scale", style: "top: {limit_y}%", "{limit_text}" }
                        span { class: "kit-ceiling__scale kit-ceiling__scale--zero", style: "top: 100%", "{zero_text}" }
                    }
                    div {
                        class: "kit-ceiling__area",
                        "data-scrolled": scrolled.then_some("true"),
                        svg {
                            class: "kit-ceiling__svg",
                            style: "width: {area_percent}%",
                            view_box: "0 0 {width} 100",
                            preserve_aspect_ratio: "none",
                            "aria-hidden": "true",
                            for (index, key, bar) in bars {
                                g {
                                    key: "{key}",
                                    class: "kit-ceiling__run",
                                    style: bar.slot_style,
                                    "data-over": bar.over.then_some("true"),
                                    "data-selected": (current == Some(index)).then_some("true"),
                                    "data-dim": current.is_some_and(|c| c != index).then_some("true"),
                                    "data-hover": (hovered() == Some(index)).then_some("true"),
                                    rect {
                                        class: "kit-ceiling__bar",
                                        "data-tone": bar.tone,
                                        x: pad,
                                        width: BAR_WIDTH,
                                        style: bar.body_style,
                                    }
                                    if let Some(over_style) = bar.over_style {
                                        rect {
                                            class: "kit-ceiling__over-mark",
                                            x: pad,
                                            width: BAR_WIDTH,
                                            style: over_style,
                                        }
                                    }
                                    if let Some(d) = bar.cut_path {
                                        path { class: "kit-ceiling__break", d: d }
                                    }
                                    rect {
                                        class: "kit-ceiling__hit",
                                        x: 0.0,
                                        y: 0.0,
                                        width: SLOT_WIDTH,
                                        height: PLOT_BOTTOM,
                                        onmouseenter: move |_| hovered.set(Some(index)),
                                        onclick: move |_| selected.set(Some(index)),
                                    }
                                }
                            }
                            line {
                                class: "kit-ceiling__limit",
                                x1: 0.0,
                                x2: width,
                                y1: 0.0,
                                y2: 0.0,
                                style: "transform: translateY({limit_y}px)",
                            }
                        }
                    }
                }
                if let Some(view) = readout_view {
                    div { id: "{readout_id}", class: "kit-ceiling__readout", style: view.style,
                        span { class: "kit-ceiling__dot", "data-tone": view.tone, "aria-hidden": "true" }
                        span { class: "kit-ceiling__readout-id", "{view.identity}" }
                        if let Some(model) = view.model {
                            span { class: "kit-ceiling__readout-model", "{model}" }
                        }
                        span { class: "kit-ceiling__readout-tokens", "{view.tokens_text} tokens" }
                        if let Some(amount) = view.over_amount {
                            span { class: "kit-ceiling__readout-over", "{amount} over the limit" }
                        }
                    }
                }
            }
            if !legend.is_empty() {
                ul { class: "kit-ceiling__legend", "aria-label": "Models",
                    for (id, name, tone) in legend {
                        li { key: "{id}",
                            span { class: "kit-ceiling__swatch", "data-tone": tone, "aria-hidden": "true" }
                            span { "{name}" }
                        }
                    }
                    if let Some(text) = more_text {
                        li { class: "kit-ceiling__more", "{text}" }
                    }
                }
            }
        }
    }
}
