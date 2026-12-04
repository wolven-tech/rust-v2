//! Pure helpers for the regional map: ranking, shading steps, list and radio keys, and figure text.
//!
//! Design choice: every helper takes plain data and returns plain data, so the rules are tested without a renderer.

use std::cmp::Ordering;

use dioxus::prelude::Key;

use super::{Measure, Region, TONE_STEPS};

/// Rows in ranking order: the chosen measure, highest first, ties by name.
pub fn ranked(rows: &[Region], measure: Measure) -> Vec<Region> {
    let mut out = rows.to_vec();
    out.sort_by(|a, b| {
        measure
            .value(b)
            .partial_cmp(&measure.value(a))
            .unwrap_or(Ordering::Equal)
            .then_with(|| a.name.cmp(&b.name))
    });
    out
}

/// Shading domain for a measure: zero to the highest value, or lowest to highest for sentiment.
pub fn domain(measure: Measure, rows: &[Region]) -> (f64, f64) {
    let values: Vec<f64> = rows.iter().map(|row| measure.value(row)).collect();
    if values.is_empty() {
        return (0.0, 0.0);
    }
    let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let low = values.iter().copied().fold(f64::INFINITY, f64::min);
    (
        if measure == Measure::Sentiment {
            low
        } else {
            low.min(0.0)
        },
        high,
    )
}

/// Index of the shading step for `value` within `low..=high`. A flat domain takes the top step.
pub fn tone_index(value: f64, low: f64, high: f64) -> usize {
    if high <= low {
        return TONE_STEPS - 1;
    }
    let share = ((value - low) / (high - low)).clamp(0.0, 1.0);
    (share * (TONE_STEPS - 1) as f64).round() as usize
}

/// Position of `id` among the row ids, if present.
pub fn position_of(ids: &[String], id: Option<&str>) -> Option<usize> {
    let id = id?;
    ids.iter().position(|candidate| candidate.as_str() == id)
}

/// Next index for a list that moves by one, jumps to its ends, or starts from nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListStep {
    Next,
    Previous,
    First,
    Last,
}

pub fn step_index(len: usize, current: Option<usize>, step: ListStep) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let last = len - 1;
    Some(match (step, current) {
        (ListStep::First, _) => 0,
        (ListStep::Last, _) => last,
        (ListStep::Next, Some(i)) => (i + 1).min(last),
        (ListStep::Previous, Some(i)) => i.saturating_sub(1),
        (ListStep::Next, None) => 0,
        (ListStep::Previous, None) => last,
    })
}

/// Index a radio group or tab list moves to for an arrow, Home or End key; arrows wrap.
pub fn radio_step(len: usize, current: usize, key: &Key) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match key {
        Key::ArrowRight | Key::ArrowDown => Some((current + 1) % len),
        Key::ArrowLeft | Key::ArrowUp => Some((current + len - 1) % len),
        Key::Home => Some(0),
        Key::End => Some(len - 1),
        _ => None,
    }
}

/// `"up"`, `"down"` or `"flat"`, the value of the `data-sign` attribute.
pub fn change_sign(change: f64) -> &'static str {
    if change > 0.0 {
        "up"
    } else if change < 0.0 {
        "down"
    } else {
        "flat"
    }
}

/// Visible value: a percentage, or a plain score for sentiment.
pub fn value_text(measure: Measure, value: f64) -> String {
    match measure {
        Measure::Sentiment => format!("{value:.2}"),
        _ => format!("{value:.1}%"),
    }
}

/// Value as the accessible name reads it.
pub fn value_words(measure: Measure, value: f64) -> String {
    match measure {
        Measure::Sentiment => format!("{value:.2}"),
        _ => format!("{value:.1} percent"),
    }
}

/// Visible movement with a sign: "+4.0 pts" or "−1.3 pts".
pub fn change_text(change: f64) -> String {
    let sign = match change_sign(change) {
        "up" => "+",
        "down" => "\u{2212}",
        _ => "",
    };
    format!("{sign}{:.1} pts", change.abs())
}

/// Movement in words for the accessible name. A fall says "unfavourable".
pub fn movement_words(measure: Measure, change: f64) -> String {
    let unit = measure.unit_words();
    match change_sign(change) {
        "up" => format!("up {change:.1} {unit} on the period before"),
        "down" => format!(
            "down {:.1} {unit}, unfavourable, on the period before",
            change.abs()
        ),
        _ => "unchanged on the period before".to_string(),
    }
}

/// The accessible name of a ranked row, e.g. "Brazil: Visibility 38.9 percent, up 3.2 percent on the period before".
pub fn row_label(row: &Region, measure: Measure) -> String {
    format!(
        "{}: {} {}, {}",
        row.name,
        measure.label(),
        value_words(measure, measure.value(row)),
        movement_words(measure, measure.change(row)),
    )
}

/// One measure's line on the map card.
#[derive(Clone, Debug, PartialEq)]
pub struct FigureLine {
    pub label: &'static str,
    pub value: String,
    pub change: String,
    pub sign: &'static str,
}

/// The card's three figure lines for a region, in measure order.
pub fn figure_lines(row: &Region) -> Vec<FigureLine> {
    Measure::ALL
        .iter()
        .map(|measure| {
            let change = measure.change(row);
            FigureLine {
                label: measure.label(),
                value: value_text(*measure, measure.value(row)),
                change: change_text(change),
                sign: change_sign(change),
            }
        })
        .collect()
}
