//! The chart's pure parts: the series-colour validator and the SVG geometry.
//!
//! Series colours become `--color-<key>` custom properties in the
//! container's `style` (ADR 006, chart style). A key must match `[a-z0-9-]+`
//! and a colour must be `var(--name)`, a hex colour, or `oklch(…)`, `rgb(…)`
//! or `hsl(…)` holding only digits, spaces, `.`, `%` and `/`; anything else,
//! `url(` included, is replaced by `var(--sh-color-chart-1)`, so a chart can
//! never make the page fetch anything.

/// The colour used in place of one the validator refuses.
pub const FALLBACK_COLOR: &str = "var(--sh-color-chart-1)";

/// Whether `key` may name a `--color-<key>` property.
pub fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Whether `color` is one the chart may write into a style.
pub fn valid_color(color: &str) -> bool {
    let color = color.trim();
    if let Some(inner) = color
        .strip_prefix("var(--")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return valid_key(inner);
    }
    if let Some(hex) = color.strip_prefix('#') {
        return matches!(hex.len(), 3 | 4 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit());
    }
    for function in ["oklch(", "rgb(", "hsl("] {
        if let Some(inner) = color
            .strip_prefix(function)
            .and_then(|rest| rest.strip_suffix(')'))
        {
            return !inner.is_empty()
                && inner
                    .bytes()
                    .all(|b| b.is_ascii_digit() || b" .%/".contains(&b));
        }
    }
    false
}

/// The `--color-<key>: <color>;` declarations for `series`. A refused key is
/// dropped; a refused colour falls back to [`FALLBACK_COLOR`].
pub fn series_style<'a>(series: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    series
        .into_iter()
        .filter(|(key, _)| valid_key(key))
        .map(|(key, color)| {
            let color = if valid_color(color) {
                color.trim()
            } else {
                FALLBACK_COLOR
            };
            format!("--color-{key}: {color};")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Points for `values` across a `width` × `height` box, the largest value
/// `max` at the top; a single value sits in the middle.
pub fn points(values: &[f64], max: f64, width: f64, height: f64) -> Vec<(f64, f64)> {
    let max = if max > 0.0 { max } else { 1.0 };
    let step = if values.len() > 1 {
        width / (values.len() - 1) as f64
    } else {
        0.0
    };
    values
        .iter()
        .enumerate()
        .map(|(at, value)| {
            let x = if values.len() > 1 {
                at as f64 * step
            } else {
                width / 2.0
            };
            (
                round(x),
                round(height - (value / max).clamp(0.0, 1.0) * height),
            )
        })
        .collect()
}

/// An SVG path through `points`.
pub fn line_path(points: &[(f64, f64)]) -> String {
    points
        .iter()
        .enumerate()
        .map(|(at, (x, y))| format!("{}{x},{y}", if at == 0 { "M" } else { "L" }))
        .collect::<Vec<_>>()
        .join(" ")
}

/// An SVG path closing `points` down to the baseline at `height`.
pub fn area_path(points: &[(f64, f64)], height: f64) -> String {
    match (points.first(), points.last()) {
        (Some(first), Some(last)) => format!(
            "{} L{},{height} L{},{height} Z",
            line_path(points),
            last.0,
            first.0
        ),
        _ => String::new(),
    }
}

/// The largest value in any series, rounded up to a tidy axis maximum.
pub fn nice_max(values: impl IntoIterator<Item = f64>) -> f64 {
    let max = values.into_iter().fold(0.0f64, f64::max);
    if max <= 0.0 {
        return 1.0;
    }
    let magnitude = 10f64.powf(max.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .map(|s| s * magnitude)
        .find(|s| *s >= max)
        .unwrap_or(max);
    step.max(max)
}

fn round(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}
