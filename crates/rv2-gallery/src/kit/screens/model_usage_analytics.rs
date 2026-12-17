use dioxus::prelude::*;
use rv2_kit::screens::model_usage_analytics::{
    Day, DayTokens, Earlier, LineColor, Model, ModelFeed, ModelUsageAnalytics, Period,
    ProjectOption, Setup, Tab, chart_days,
};

/// Sample "today": the last day of the default 14-day period.
fn demo_today() -> Day {
    Day::new(2026, 12, 3).unwrap_or(Day::NONE)
}

/// Sample clock: mid-afternoon on `demo_today`, in epoch milliseconds.
fn demo_clock() -> u64 {
    demo_today().to_ordinal() as u64 * 86_400_000 + 14 * 3_600_000
}

fn mark(letter: &'static str) -> Element {
    rsx! {
        span { class: "kit-mua__logo", "aria-hidden": "true", "{letter}" }
    }
}

struct Seed {
    name: &'static str,
    maker: &'static str,
    mark: Option<&'static str>,
    color: LineColor,
    runs: f64,
    tokens: f64,
    cost: f64,
    success: f64,
    minutes_ago: u64,
    phase: f64,
}

/// Totals for a 14-day period; other periods scale these by their length.
const SEEDS: [Seed; 6] = [
    Seed {
        name: "Atlas Large",
        maker: "Lumen",
        mark: Some("L"),
        color: LineColor::Series1,
        runs: 3_120.0,
        tokens: 17_500_000.0,
        cost: 820.0,
        success: 0.96,
        minutes_ago: 2,
        phase: 0.0,
    },
    Seed {
        name: "Atlas Compact",
        maker: "Lumen",
        mark: Some("L"),
        color: LineColor::Series2,
        runs: 2_410.0,
        tokens: 9_000_000.0,
        cost: 240.0,
        success: 0.95,
        minutes_ago: 75,
        phase: 1.3,
    },
    Seed {
        name: "Vega Pro",
        maker: "Orbit",
        mark: None,
        color: LineColor::Series3,
        runs: 1_980.0,
        tokens: 7_200_000.0,
        cost: 380.0,
        success: 0.93,
        minutes_ago: 540,
        phase: 2.1,
    },
    Seed {
        name: "Nimbus 4",
        maker: "Cloudline",
        mark: None,
        color: LineColor::Series4,
        runs: 1_650.0,
        tokens: 6_100_000.0,
        cost: 260.0,
        success: 0.92,
        minutes_ago: 180,
        phase: 0.7,
    },
    Seed {
        name: "Helix Mini",
        maker: "Lumen",
        mark: Some("L"),
        color: LineColor::Series5,
        runs: 1_760.0,
        tokens: 5_200_000.0,
        cost: 190.0,
        success: 0.94,
        minutes_ago: 40,
        phase: 3.4,
    },
    Seed {
        name: "Quill Lite",
        maker: "Open Weave",
        mark: None,
        color: LineColor::Series6,
        runs: 1_080.0,
        tokens: 3_000_000.0,
        cost: 110.0,
        success: 0.90,
        minutes_ago: 26 * 60,
        phase: 4.2,
    },
];

/// Per-model figures for a period of `days` days ending on `end`. Each daily series sums to the
/// model's tokens, and the prior period is 8 percent smaller on every figure.
fn demo_models(days: usize, end: Day, now: u64) -> Vec<Model> {
    let scale = days as f64 / 14.0;
    let labels = chart_days(end, days);
    SEEDS
        .iter()
        .map(|seed| {
            let weights: Vec<f64> = (0..days)
                .map(|i| 1.0 + 0.35 * (i as f64 * 0.8 + seed.phase).sin())
                .collect();
            let weight_sum: f64 = weights.iter().sum();
            let tokens = seed.tokens * scale;
            let series = labels
                .iter()
                .zip(&weights)
                .map(|(day, w)| DayTokens {
                    day: *day,
                    tokens: tokens * w / weight_sum,
                })
                .collect();
            let runs = (seed.runs * scale).round();
            Model {
                name: seed.name.into(),
                maker: seed.maker.into(),
                logo: seed.mark.map(mark),
                line_color: seed.color,
                runs,
                tokens,
                cost: (seed.cost * scale).round(),
                success_rate: seed.success,
                last_used_at: now.saturating_sub(seed.minutes_ago * 60_000),
                series,
                previous: Some(Earlier {
                    runs: runs / 1.08,
                    tokens: tokens / 1.08,
                    success_rate: Some(seed.success - 0.02),
                }),
            }
        })
        .collect()
}

fn demo_projects() -> Vec<ProjectOption> {
    vec![
        ProjectOption {
            name: "Helpdesk Assist".into(),
            sub: Some("Support replies".into()),
        },
        ProjectOption {
            name: "Ops Digest".into(),
            sub: Some("Daily summaries".into()),
        },
        ProjectOption {
            name: "Sales Triage".into(),
            sub: Some("Inbound leads".into()),
        },
    ]
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Sample,
    Loading,
    Empty,
}

/// Model usage analytics with sample data, a loading state and an empty state, and a readout of
/// what the page asked its host to do.
#[component]
pub fn ModelUsageAnalyticsDemo() -> Element {
    let mut mode = use_signal(|| Mode::Sample);
    let mut last = use_signal(|| "no action yet".to_string());
    let today = demo_today();
    let now = demo_clock();
    let feed = use_hook(move || {
        ModelFeed::ForPeriod(Callback::new(move |period: Period| {
            demo_models(period.days(), period.end(today), now)
        }))
    });
    let empty = mode() == Mode::Empty;
    let models = if empty {
        ModelFeed::Fixed(Vec::new())
    } else {
        feed
    };

    rsx! {
        section { style: "border: 1px solid var(--kit-rule-soft);",
            div { role: "group", "aria-label": "Demo state", style: "display: flex; gap: 8px; padding: 12px;",
                for (label, value) in [("Sample data", Mode::Sample), ("Loading", Mode::Loading), ("Empty", Mode::Empty)] {
                    button { key: "{label}", r#type: "button", "aria-pressed": "{mode() == value}",
                        onclick: move |_| mode.set(value),
                        "{label}"
                    }
                }
            }
            ModelUsageAnalytics {
                project: "Helpdesk Assist",
                projects: demo_projects(),
                models,
                today,
                clock_ms: Some(now),
                loading: mode() == Mode::Loading,
                empty,
                workspace: "Acme Labs",
                user_name: "Mina Okafor",
                currency_symbol: "$",
                shared_folders: 2u32,
                setup: Some(Setup { done: 3, total: 5 }),
                on_tab: move |tab: Tab| last.set(format!("Tab: {}", tab.label())),
                on_export: move |range: Period| last.set(format!("Export: {}", range.label())),
                on_navigate: move |label: String| last.set(format!("Sidebar: {label}")),
                on_project_change: move |name: String| last.set(format!("Project: {name}")),
                on_settings: move |_| last.set("Settings opened".to_string()),
            }
            p { style: "padding: 0 12px 12px; font-size: 13px;", "Last action: {last}" }
        }
    }
}
