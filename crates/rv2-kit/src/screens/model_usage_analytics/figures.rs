//! Figures for the model usage page: the period, the per-model and headline totals, the change
//! words, the chart's day axis and the legend and row-selection rules. Pure, so the rules are
//! tested without a renderer.

use dioxus::prelude::*;
use rv2_affect::date_picker::Day;

use crate::components::series_trend_chart::{group_digits, non_negative};

/// Period menu entries in order; the last opens the custom range panel.
pub const PERIOD_MENU: [&str; 4] = [
    "Last 7 days",
    "Last 14 days",
    "Last 30 days",
    "Custom range",
];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
/// Sections of the page header's tab list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    Overview,
    Agents,
    #[default]
    Models,
    Runs,
    Tools,
}

impl Tab {
    pub const ALL: [Tab; 5] = [
        Tab::Overview,
        Tab::Agents,
        Tab::Models,
        Tab::Runs,
        Tab::Tools,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Agents => "Agents",
            Self::Models => "Models",
            Self::Runs => "Runs",
            Self::Tools => "Tools",
        }
    }
}

/// The span the figures cover. Both ends of a custom range are included, and `from <= to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Period {
    Last7,
    Last14,
    Last30,
    Custom { from: Day, to: Day },
}

impl Period {
    /// Days in the period, both ends included.
    pub fn days(self) -> usize {
        match self {
            Self::Last7 => 7,
            Self::Last14 => 14,
            Self::Last30 => 30,
            Self::Custom { from, to } => (to.to_ordinal() - from.to_ordinal()).max(0) as usize + 1,
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Custom { from, to } => format!("{} – {}", short_day(from), short_day(to)),
            preset => PERIOD_MENU[period_index(preset)].to_string(),
        }
    }

    /// The last day of the period: `today` for a preset, the chosen end for a custom range.
    pub fn end(self, today: Day) -> Day {
        match self {
            Self::Custom { to, .. } => to,
            _ => today,
        }
    }
}

/// Menu index of a period. A custom range sits on the last entry.
pub fn period_index(period: Period) -> usize {
    match period {
        Period::Last7 => 0,
        Period::Last14 => 1,
        Period::Last30 => 2,
        Period::Custom { .. } => 3,
    }
}

/// The preset a menu index stands for; `None` for the custom entry.
pub fn preset(index: usize) -> Option<Period> {
    match index {
        0 => Some(Period::Last7),
        1 => Some(Period::Last14),
        2 => Some(Period::Last30),
        _ => None,
    }
}

/// `YYYY-MM-DD` as an input's value, into a day. `None` for anything else.
pub fn parse_iso(text: &str) -> Option<Day> {
    let mut parts = text.split('-');
    let year = parts.next()?.parse::<i32>().ok()?;
    let month = parts.next()?.parse::<u8>().ok()?;
    let day = parts.next()?.parse::<u8>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Day::new(year, month, day)
}

/// The custom period two date inputs describe; `None` until both parse.
pub fn apply_draft(from: &str, to: &str) -> Option<Period> {
    let (a, b) = (parse_iso(from)?, parse_iso(to)?);
    Some(Period::Custom {
        from: a.min(b),
        to: a.max(b),
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineColor {
    #[default]
    Series1,
    Series2,
    Series3,
    Series4,
    Series5,
    Series6,
}

impl LineColor {
    /// The chart series token this role names, as the `data-line` value CSS maps to a register.
    pub fn token(self) -> &'static str {
        match self {
            Self::Series1 => "series-1",
            Self::Series2 => "series-2",
            Self::Series3 => "series-3",
            Self::Series4 => "series-4",
            Self::Series5 => "series-5",
            Self::Series6 => "series-6",
        }
    }
}

/// Tokens used on one day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DayTokens {
    pub day: Day,
    pub tokens: f64,
}

/// Figures for the period before the shown one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Earlier {
    pub runs: f64,
    pub tokens: f64,
    /// Share of runs that succeeded, 0 to 1. Absent means the strip shows no success change.
    pub success_rate: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub name: String,
    pub maker: String,
    pub logo: Option<Element>,
    pub line_color: LineColor,
    pub runs: f64,
    pub tokens: f64,
    pub cost: f64,
    /// Share of runs that succeeded, 0 to 1.
    pub success_rate: f64,
    /// Epoch milliseconds of the most recent run that used the model.
    pub last_used_at: u64,
    pub series: Vec<DayTokens>,
    pub previous: Option<Earlier>,
}

/// Totals across every model in the period.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Headline {
    pub runs: f64,
    pub tokens: f64,
    pub cost: f64,
    /// Run-weighted share of successful runs, 0 to 1.
    pub success_rate: f64,
}

/// Per-model figures: a fixed list, or a function of the period, called again whenever the period
/// changes.
#[derive(Clone, PartialEq)]
pub enum ModelFeed {
    Fixed(Vec<Model>),
    ForPeriod(Callback<Period, Vec<Model>>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectOption {
    pub name: String,
    /// Secondary line under the name.
    pub sub: Option<String>,
}

/// Getting-started progress shown in the sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    pub done: u32,
    pub total: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeUnit {
    Percent,
    Points,
}

/// A change against the prior period: its direction word, the visible text and the spoken words.
#[derive(Clone, Debug, PartialEq)]
pub struct Delta {
    pub sign: &'static str,
    pub visible: String,
    pub words: String,
}

/// Totals across the models.
pub fn headline(models: &[Model]) -> Headline {
    let runs: f64 = models.iter().map(|m| non_negative(m.runs)).sum();
    let successes: f64 = models
        .iter()
        .map(|m| non_negative(m.runs) * non_negative(m.success_rate).min(1.0))
        .sum();
    Headline {
        runs,
        tokens: models.iter().map(|m| non_negative(m.tokens)).sum(),
        cost: models.iter().map(|m| non_negative(m.cost)).sum(),
        success_rate: if runs > 0.0 { successes / runs } else { 0.0 },
    }
}

/// The prior period's totals, when every model carries one. The success rate is present only when
/// every model carries its prior rate, weighted by its prior runs.
pub fn earlier_headline(models: &[Model]) -> Option<Earlier> {
    let earlier = models
        .iter()
        .map(|m| m.previous)
        .collect::<Option<Vec<Earlier>>>()?;
    if earlier.is_empty() {
        return None;
    }
    let runs: f64 = earlier.iter().map(|e| non_negative(e.runs)).sum();
    let tokens: f64 = earlier.iter().map(|e| non_negative(e.tokens)).sum();
    let weighted: Option<Vec<f64>> = earlier
        .iter()
        .map(|e| e.success_rate.map(|rate| non_negative(e.runs) * rate))
        .collect();
    let success_rate = weighted
        .filter(|_| runs > 0.0)
        .map(|parts| parts.iter().sum::<f64>() / runs);
    Some(Earlier {
        runs,
        tokens,
        success_rate,
    })
}

/// Percent change, or `None` when the earlier figure is zero.
pub fn percent_change(now: f64, before: f64) -> Option<f64> {
    (before > 0.0).then(|| (now - before) / before * 100.0)
}

/// Change in percentage points between two rates given as 0 to 1.
pub fn point_change(now_rate: f64, before_rate: f64) -> f64 {
    (now_rate - before_rate) * 100.0
}

/// The change as a direction, its visible text and its spoken words. `None` when there is no
/// change to compare or the value is not finite.
pub fn delta(change: Option<f64>, unit: ChangeUnit) -> Option<Delta> {
    let change = change.filter(|c| c.is_finite())?;
    let amount = change.abs().round();
    let (sign, arrow) = if amount == 0.0 {
        ("flat", "–")
    } else if change > 0.0 {
        ("up", "▲")
    } else {
        ("down", "▼")
    };
    let (figure, spoken) = match unit {
        ChangeUnit::Percent => (format!("{amount:.0}%"), format!("{amount:.0} percent")),
        ChangeUnit::Points => {
            let noun = if amount == 1.0 { "point" } else { "points" };
            (format!("{amount:.0} pts"), format!("{amount:.0} {noun}"))
        }
    };
    let words = if sign == "flat" {
        "no change against the prior period".to_string()
    } else {
        format!("{sign} {spoken} against the prior period")
    };
    Some(Delta {
        sign,
        visible: format!("{arrow} {figure}"),
        words,
    })
}

/// Index of the model with the largest token total; the first one wins a tie.
pub fn most_used(models: &[Model]) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (i, model) in models.iter().enumerate() {
        if best.is_none_or(|b| model.tokens > models[b].tokens) {
            best = Some(i);
        }
    }
    best
}

fn visible_count(hidden: &[bool]) -> usize {
    hidden.iter().filter(|h| !**h).count()
}

/// Whether the line at `index` may change. A hidden line can always show; a shown one can hide
/// only while another line stays shown.
pub fn can_toggle(hidden: &[bool], index: usize) -> bool {
    match hidden.get(index).copied() {
        Some(true) => true,
        Some(false) => visible_count(hidden) > 1,
        None => false,
    }
}

/// Flips the line at `index`. Returns false, and changes nothing, when that would hide the last
/// shown line.
pub fn toggle_line(hidden: &mut [bool], index: usize) -> bool {
    if !can_toggle(hidden, index) {
        return false;
    }
    hidden[index] = !hidden[index];
    true
}

/// Whether each line is drawn: shown in the legend, and the isolated one when a row is isolated.
pub fn drawn_lines(hidden: &[bool], isolated: Option<usize>) -> Vec<bool> {
    (0..hidden.len())
        .map(|i| !hidden[i] && isolated.is_none_or(|s| s == i))
        .collect()
}

/// Relative time for the last-used column: `Just now`, `2 mins ago`, `3 hours ago`, `Yesterday`,
/// `4 days ago`. Elapsed time before `last_used_at` reads as `Just now`.
pub fn relative_time(last_used_at: u64, now: u64) -> String {
    let minutes = now.saturating_sub(last_used_at) / 60_000;
    if minutes < 1 {
        return "Just now".to_string();
    }
    if minutes < 60 {
        return if minutes == 1 {
            "1 min ago".to_string()
        } else {
            format!("{minutes} mins ago")
        };
    }
    let hours = minutes / 60;
    if hours < 24 {
        return if hours == 1 {
            "1 hour ago".to_string()
        } else {
            format!("{hours} hours ago")
        };
    }
    match hours / 24 {
        1 => "Yesterday".to_string(),
        days => format!("{days} days ago"),
    }
}

fn month_name(day: Day) -> &'static str {
    MONTHS
        .get((day.month as usize).wrapping_sub(1))
        .copied()
        .unwrap_or("?")
}

/// `Mar 3`.
pub fn short_day(day: Day) -> String {
    format!("{} {}", month_name(day), day.day)
}

/// `Mar 3, 2026`.
pub fn long_day(day: Day) -> String {
    format!("{} {}, {}", month_name(day), day.day, day.year)
}

/// The `count` days that end on `end`, oldest first.
pub fn chart_days(end: Day, count: usize) -> Vec<Day> {
    (0..count)
        .map(|i| end.add_days(i as i64 - (count as i64 - 1)))
        .collect()
}

/// Axis labels as `(index, text)`: the first day, the middle day and `last`, with each index once.
pub fn axis_marks(days: &[Day], last: &str) -> Vec<(usize, String)> {
    let n = days.len();
    let mut marks = Vec::new();
    if n > 0 {
        marks.push((0, short_day(days[0])));
    }
    if n > 2 {
        marks.push((n / 2, short_day(days[n / 2])));
    }
    if n > 1 {
        marks.push((n - 1, last.to_string()));
    }
    marks
}

pub(super) fn money(symbol: &str, value: f64) -> String {
    format!("{symbol}{}", group_digits(non_negative(value)))
}

pub(super) fn percent_text(rate: f64) -> String {
    format!("{:.0}%", non_negative(rate).min(1.0) * 100.0)
}

pub(super) fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}
