//! View models for the model usage page: the per-day chart's geometry, tooltip, axis and spoken
//! text, and the table rows, all computed from the models and the page state.

use dioxus::prelude::*;

use super::{
    ChangeUnit, Day, Delta, Model, axis_marks, chart_days, delta, long_day, money, percent_change,
    percent_text, relative_time, short_day,
};
use crate::components::series_trend_chart::{
    compact_number, group_digits, nice_axis, non_negative,
};

/// Chart coordinates are percentages; lines run from `PLOT_TOP` down `PLOT_SPAN`.
const PLOT_TOP: f64 = 4.0;
const PLOT_SPAN: f64 = 92.0;

pub(super) struct LineView {
    pub token: &'static str,
    pub points: String,
    pub drawn: bool,
    pub faded: bool,
}

pub(super) struct DotView {
    pub token: &'static str,
    pub style: String,
}

pub(super) struct TipView {
    pub heading: String,
    pub style: String,
    pub edge: &'static str,
    pub rows: Vec<(String, String, &'static str)>,
}

pub(super) struct TickView {
    pub text: String,
    pub style: String,
    pub pos: &'static str,
}

pub(super) struct LegendView {
    pub name: String,
    pub token: &'static str,
    pub pressed: bool,
    pub can: bool,
}

pub(super) struct RowView {
    pub index: usize,
    pub id: String,
    pub prev: Option<String>,
    pub next: Option<String>,
    pub name: String,
    pub maker: String,
    pub logo: Option<Element>,
    pub runs: String,
    pub runs_delta: Option<Delta>,
    pub tokens: String,
    pub tokens_delta: Option<Delta>,
    pub cost: String,
    pub success: String,
    pub last: String,
    pub sentence: String,
    pub selected: bool,
}

/// The per-day chart: one line per model, the axis, the hit areas and the spoken text per day.
/// `dots` and `tip` are present only when `cursor` names a day and the tooltip is open.
pub(super) struct ChartView {
    pub days: usize,
    pub lines: Vec<LineView>,
    pub ticks: Vec<TickView>,
    pub hits: Vec<String>,
    pub spoken: Vec<String>,
    pub scale_text: String,
    pub dots: Vec<DotView>,
    pub tip: Option<TipView>,
}

/// Builds the chart for `models`, where `drawn[i]` says whether line `i` is drawn, `hovering` is
/// the line under the pointer and `end` is the last day of the period.
pub(super) fn chart_view(
    models: &[Model],
    drawn: &[bool],
    hovering: Option<usize>,
    cursor: Option<usize>,
    tip_open: bool,
    end: Day,
    today: Day,
) -> ChartView {
    let days = models.iter().map(|m| m.series.len()).max().unwrap_or(0);
    let labels = chart_days(end, days);
    let last_label = if end == today {
        "Today".to_string()
    } else {
        short_day(end)
    };
    let peak = models
        .iter()
        .flat_map(|m| m.series.iter())
        .map(|d| non_negative(d.tokens))
        .fold(0.0_f64, f64::max);
    let top = if peak > 0.0 {
        nice_axis(0.0, peak, 4).1
    } else {
        1.0
    };
    let value = |m: &Model, i: usize| m.series.get(i).map_or(0.0, |d| non_negative(d.tokens));
    let x_of = |i: usize| (i as f64 + 0.5) / days.max(1) as f64 * 100.0;
    let y_of = |v: f64| PLOT_TOP + (1.0 - v / top) * PLOT_SPAN;

    let lines: Vec<LineView> = models
        .iter()
        .enumerate()
        .map(|(mi, m)| LineView {
            token: m.line_color.token(),
            points: (0..days)
                .map(|i| format!("{:.2},{:.2}", x_of(i), y_of(value(m, i))))
                .collect::<Vec<_>>()
                .join(" "),
            drawn: drawn[mi],
            faded: hovering.is_some_and(|h| h != mi),
        })
        .collect();
    let ticks: Vec<TickView> = axis_marks(&labels, &last_label)
        .into_iter()
        .map(|(i, text)| TickView {
            text,
            style: format!("left: {:.2}%;", x_of(i)),
            pos: if i == 0 {
                "is-start"
            } else if i + 1 == days {
                "is-end"
            } else {
                ""
            },
        })
        .collect();
    let spoken: Vec<String> = (0..days)
        .map(|i| {
            let parts: Vec<String> = models
                .iter()
                .enumerate()
                .filter(|(mi, _)| drawn[*mi])
                .map(|(_, m)| format!("{} {} tokens", m.name, compact_number(value(m, i))))
                .collect();
            if parts.is_empty() {
                format!("{}: no line shown", long_day(labels[i]))
            } else {
                format!("{}: {}", long_day(labels[i]), parts.join("; "))
            }
        })
        .collect();
    let slot = 100.0 / days.max(1) as f64;
    let hits: Vec<String> = (0..days)
        .map(|i| format!("left: {:.3}%; width: {slot:.3}%;", i as f64 * slot))
        .collect();

    let (dots, tip) = match cursor.filter(|i| *i < days).filter(|_| tip_open) {
        Some(i) => {
            let mut dots = Vec::new();
            let mut rows = Vec::new();
            for m in models
                .iter()
                .enumerate()
                .filter(|(mi, _)| drawn[*mi])
                .map(|(_, m)| m)
            {
                let v = value(m, i);
                dots.push(DotView {
                    token: m.line_color.token(),
                    style: format!("left: {:.2}%; top: {:.2}%;", x_of(i), y_of(v)),
                });
                rows.push((
                    m.name.clone(),
                    format!("{} tokens", compact_number(v)),
                    m.line_color.token(),
                ));
            }
            let tip = TipView {
                heading: long_day(labels[i]),
                style: format!("left: {:.2}%;", x_of(i)),
                edge: if x_of(i) > 70.0 { "end" } else { "start" },
                rows,
            };
            (dots, Some(tip))
        }
        None => (Vec::new(), None),
    };

    ChartView {
        days,
        lines,
        ticks,
        hits,
        spoken,
        scale_text: format!("{} tokens", compact_number(top)),
        dots,
        tip,
    }
}

/// One table row per model. `selected` is the isolated line's index, if any.
pub(super) fn rows_view(
    models: &[Model],
    base: &str,
    currency: &str,
    now: u64,
    selected: Option<usize>,
) -> Vec<RowView> {
    let count = models.len();
    models
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let runs_delta = m
                .previous
                .and_then(|p| delta(percent_change(m.runs, p.runs), ChangeUnit::Percent));
            let tokens_delta = m
                .previous
                .and_then(|p| delta(percent_change(m.tokens, p.tokens), ChangeUnit::Percent));
            let runs = group_digits(m.runs);
            let tokens = compact_number(m.tokens);
            let cost = money(currency, m.cost);
            let success = percent_text(m.success_rate);
            let last = relative_time(m.last_used_at, now);
            let mut sentence = format!("{} by {}, {} runs", m.name, m.maker, runs);
            if let Some(d) = &runs_delta {
                sentence.push_str(&format!(", {}", d.words));
            }
            sentence.push_str(&format!(", {tokens} tokens"));
            if let Some(d) = &tokens_delta {
                sentence.push_str(&format!(", {}", d.words));
            }
            sentence.push_str(&format!(", {cost}, {success} success, last used {last}."));
            RowView {
                index: i,
                id: format!("{base}-row-{i}"),
                prev: (i > 0).then(|| format!("{base}-row-{}", i - 1)),
                next: (i + 1 < count).then(|| format!("{base}-row-{}", i + 1)),
                name: m.name.clone(),
                maker: m.maker.clone(),
                logo: m.logo.clone(),
                runs,
                runs_delta,
                tokens,
                tokens_delta,
                cost,
                success,
                last,
                sentence,
                selected: selected == Some(i),
            }
        })
        .collect()
}
