//! shadcn's `chart` (recharts): a themed container, tooltip and legend, with
//! area, bar and line marks drawn as inline SVG.
//!
//! Series colours go into the container's `style` as `--color-<key>`
//! properties, through the validator in [`crate::primitives::chart`]; the
//! original's `dangerouslySetInnerHTML` `<style>` has no counterpart.
//!
//! Port losses: recharts' composable children (`XAxis`, `CartesianGrid`,
//! `Area` …) become one mark component per chart type taking the data and
//! the series keys. Axes are category labels and three grid lines; there is
//! no animation, brush, pie or radar chart.

use dioxus::prelude::*;

use crate::class::merge;
pub use crate::primitives::chart::{FALLBACK_COLOR, valid_color, valid_key};
use crate::primitives::chart::{area_path, line_path, nice_max, points, series_style};

/// One series: its key, label and colour.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSeries {
    pub key: String,
    pub label: String,
    pub color: String,
}

impl ChartSeries {
    pub fn new(key: impl Into<String>, label: impl Into<String>, color: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            color: color.into(),
        }
    }
}

/// The series of a chart, in legend order (shadcn's `ChartConfig`).
pub type ChartConfig = Vec<ChartSeries>;

/// One category on the x axis with a value per series key.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartRow {
    pub label: String,
    pub values: Vec<(String, f64)>,
}

impl ChartRow {
    pub fn value(&self, key: &str) -> f64 {
        self.values
            .iter()
            .find(|(name, _)| name == key)
            .map_or(0.0, |(_, value)| *value)
    }
}

#[derive(Clone, PartialEq)]
struct ChartContext {
    config: ChartConfig,
}

#[derive(Clone, Copy)]
struct Hover(Signal<Option<usize>>);

/// The style a container sets for `config`.
pub fn container_style(config: &ChartConfig) -> String {
    series_style(
        config
            .iter()
            .map(|series| (series.key.as_str(), series.color.as_str())),
    )
}

/// The frame of a chart: sets each series' `--color-<key>` and holds the
/// tooltip state.
#[component]
pub fn ChartContainer(
    config: ChartConfig,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let style = container_style(&config);
    let mut context = use_context_provider(|| {
        Signal::new(ChartContext {
            config: config.clone(),
        })
    });
    if context.peek().config != config {
        context.set(ChartContext { config });
    }
    use_context_provider(|| Hover(Signal::new(None)));
    rsx! {
        div {
            "data-slot": "chart",
            style,
            class: merge("sh:relative sh:flex sh:aspect-video sh:flex-col sh:justify-center sh:text-xs", &class),
            ..attributes,
            {children}
        }
    }
}

/// The container's series whose keys the validator admits.
fn config() -> ChartConfig {
    use_context::<Signal<ChartContext>>()
        .read()
        .config
        .iter()
        .filter(|series| valid_key(&series.key))
        .cloned()
        .collect()
}

const WIDTH: f64 = 600.0;
const HEIGHT: f64 = 240.0;

#[component]
fn Frame(rows: Vec<ChartRow>, children: Element) -> Element {
    let Hover(mut hover) = use_context::<Hover>();
    let count = rows.len().max(1);
    let band = WIDTH / count as f64;
    let labelled: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| !row.label.is_empty())
        .map(|(at, _)| at)
        .collect();
    let (first, last) = (labelled.first().copied(), labelled.last().copied());
    // The surface stretches to its box, so text inside it would stretch too.
    // Tick labels are HTML beside it, placed by percentage; the end labels
    // are pinned inside the edges rather than centred past them.
    let tick_style = move |at: usize| {
        let left = (band * at as f64 + band / 2.0) / WIDTH * 100.0;
        let shift = if Some(at) == first && Some(at) != last {
            "0%"
        } else if Some(at) == last && Some(at) != first {
            "-100%"
        } else {
            "-50%"
        };
        format!("left: {left}%; transform: translateX({shift});")
    };
    rsx! {
        div { class: "sh:flex sh:size-full sh:flex-col",
        svg {
            "data-slot": "chart-surface",
            view_box: "0 0 {WIDTH} {HEIGHT}",
            preserve_aspect_ratio: "none",
            role: "img",
            class: "sh:min-h-0 sh:w-full sh:flex-1 sh:overflow-visible",
            for step in 1..=3 {
                line {
                    key: "{step}",
                    x1: "0",
                    x2: "{WIDTH}",
                    y1: "{HEIGHT - HEIGHT * f64::from(step) / 3.0}",
                    y2: "{HEIGHT - HEIGHT * f64::from(step) / 3.0}",
                    stroke: "var(--sh-color-border)",
                    stroke_opacity: "0.5",
                    stroke_dasharray: "3 3",
                }
            }
            {children}
            for at in 0..rows.len() {
                rect {
                    x: "{band * at as f64}",
                    y: "0",
                    width: "{band}",
                    height: "{HEIGHT}",
                    fill: "transparent",
                    onmouseenter: move |_| hover.set(Some(at)),
                    onmouseleave: move |_| hover.set(None),
                }
            }
        }
        div {
            "data-slot": "chart-axis",
            "aria-hidden": "true",
            class: "sh:relative sh:h-6 sh:w-full sh:text-[11px] sh:text-muted-foreground",
            for at in labelled.iter().copied() {
                span {
                    key: "label-{at}",
                    class: "sh:absolute sh:top-1 sh:whitespace-nowrap",
                    style: tick_style(at),
                    "{rows[at].label}"
                }
            }
        }
        }
    }
}

/// An area chart: one filled area per key, stacked when `stacked`.
#[component]
pub fn AreaChart(
    data: Vec<ChartRow>,
    keys: Vec<String>,
    #[props(default)] stacked: bool,
) -> Element {
    let keys: Vec<String> = keys.into_iter().filter(|key| valid_key(key)).collect();
    let mut totals = vec![0.0; data.len()];
    let mut layers = Vec::new();
    for key in &keys {
        let values: Vec<f64> = data
            .iter()
            .enumerate()
            .map(|(at, row)| {
                let value = row.value(key) + if stacked { totals[at] } else { 0.0 };
                if stacked {
                    totals[at] = value;
                }
                value
            })
            .collect();
        layers.push((key.clone(), values));
    }
    let max = nice_max(layers.iter().flat_map(|(_, values)| values.iter().copied()));
    let inset = WIDTH / data.len().max(1) as f64 / 2.0;
    rsx! {
        Frame { rows: data.clone(),
            g { transform: "translate({inset} 0) scale({(WIDTH - 2.0 * inset) / WIDTH} 1)",
                for (key , values) in layers.into_iter().rev() {
                    {
                        let line = points(&values, max, WIDTH, HEIGHT);
                        rsx! {
                            path {
                                key: "{key}",
                                "data-series": "{key}",
                                d: area_path(&line, HEIGHT),
                                fill: "var(--color-{key})",
                                fill_opacity: "0.4",
                                stroke: "var(--color-{key})",
                                stroke_width: "2",
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A line chart: one line per key.
#[component]
pub fn LineChart(data: Vec<ChartRow>, keys: Vec<String>) -> Element {
    let keys: Vec<String> = keys.into_iter().filter(|key| valid_key(key)).collect();
    let max = nice_max(
        data.iter()
            .flat_map(|row| keys.iter().map(|key| row.value(key))),
    );
    let inset = WIDTH / data.len().max(1) as f64 / 2.0;
    rsx! {
        Frame { rows: data.clone(),
            g { transform: "translate({inset} 0) scale({(WIDTH - 2.0 * inset) / WIDTH} 1)",
                for key in keys {
                    {
                        let values: Vec<f64> = data.iter().map(|row| row.value(&key)).collect();
                        let line = points(&values, max, WIDTH, HEIGHT);
                        rsx! {
                            path {
                                key: "{key}",
                                "data-series": "{key}",
                                d: line_path(&line),
                                fill: "none",
                                stroke: "var(--color-{key})",
                                stroke_width: "2",
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A bar chart: grouped bars, one per key in each category.
#[component]
pub fn BarChart(data: Vec<ChartRow>, keys: Vec<String>) -> Element {
    let keys: Vec<String> = keys.into_iter().filter(|key| valid_key(key)).collect();
    let max = nice_max(
        data.iter()
            .flat_map(|row| keys.iter().map(|key| row.value(key))),
    );
    let band = WIDTH / data.len().max(1) as f64;
    let bar = band * 0.8 / keys.len().max(1) as f64;
    rsx! {
        Frame { rows: data.clone(),
            for (at , row) in data.iter().enumerate() {
                for (index , key) in keys.iter().enumerate() {
                    {
                        let value = row.value(key);
                        let height = (value / max).clamp(0.0, 1.0) * HEIGHT;
                        rsx! {
                            rect {
                                key: "{at}-{key}",
                                "data-series": "{key}",
                                x: "{band * at as f64 + band * 0.1 + bar * index as f64}",
                                y: "{HEIGHT - height}",
                                width: "{bar}",
                                height: "{height}",
                                rx: "4",
                                fill: "var(--color-{key})",
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Holds the tooltip for the chart it sits in.
#[component]
pub fn ChartTooltip(data: Vec<ChartRow>, children: Element) -> Element {
    use_context_provider(|| Signal::new(data.clone()));
    rsx! { {children} }
}

/// How a tooltip row marks its series.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartIndicator {
    #[default]
    Dot,
    Line,
    Dashed,
}

/// The hovered category's values, one row per series.
#[component]
pub fn ChartTooltipContent(
    #[props(default)] indicator: ChartIndicator,
    #[props(default)] hide_label: bool,
    #[props(default)] hide_indicator: bool,
    #[props(default)] class: Option<String>,
) -> Element {
    let Hover(hover) = use_context::<Hover>();
    let rows = use_context::<Signal<Vec<ChartRow>>>();
    let series = config();
    let Some(row) = hover().and_then(|at| rows.read().get(at).cloned()) else {
        return rsx! {};
    };
    let dot = match indicator {
        ChartIndicator::Dot => "sh:h-2.5 sh:w-2.5",
        ChartIndicator::Line => "sh:w-1",
        ChartIndicator::Dashed => "sh:w-0 sh:border-[1.5px] sh:border-dashed sh:bg-transparent",
    };
    rsx! {
        div {
            "data-slot": "chart-tooltip",
            role: "tooltip",
            style: "position: absolute; top: 8px; right: 8px; pointer-events: none;",
            class: merge(
                "sh:grid sh:min-w-[8rem] sh:items-start sh:gap-1.5 sh:rounded-lg sh:border sh:border-border/50 sh:bg-background sh:px-2.5 sh:py-1.5 sh:text-xs sh:shadow-xl",
                &class,
            ),
            if !hide_label {
                div { class: "sh:font-medium", "{row.label}" }
            }
            div { class: "sh:grid sh:gap-1.5",
                for entry in series {
                    div { key: "{entry.key}", class: "sh:flex sh:w-full sh:flex-wrap sh:items-center sh:gap-2",
                        if !hide_indicator {
                            div {
                                class: crate::class::join(&["sh:shrink-0 sh:rounded-[2px] sh:border-(--sh-indicator) sh:bg-(--sh-indicator)", dot]),
                                style: "--sh-indicator: var(--color-{entry.key});",
                            }
                        }
                        div { class: "sh:flex sh:flex-1 sh:items-center sh:justify-between sh:leading-none",
                            span { class: "sh:text-muted-foreground", "{entry.label}" }
                            span { class: "sh:font-mono sh:font-medium sh:text-foreground sh:tabular-nums", "{row.value(&entry.key)}" }
                        }
                    }
                }
            }
        }
    }
}

/// Holds the legend for the chart it sits in.
#[component]
pub fn ChartLegend(children: Element) -> Element {
    rsx! { {children} }
}

/// One swatch and label per series.
#[component]
pub fn ChartLegendContent(
    #[props(default)] hide_icon: bool,
    #[props(default)] class: Option<String>,
) -> Element {
    let series = config();
    rsx! {
        div { "data-slot": "chart-legend", class: merge("sh:flex sh:items-center sh:justify-center sh:gap-4 sh:pt-3", &class),
            for entry in series {
                div { key: "{entry.key}", class: "sh:flex sh:items-center sh:gap-1.5",
                    if !hide_icon {
                        div { class: "sh:h-2 sh:w-2 sh:shrink-0 sh:rounded-[2px]", style: "background-color: var(--color-{entry.key});" }
                    }
                    "{entry.label}"
                }
            }
        }
    }
}
