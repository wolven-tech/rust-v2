//! Gallery demo for the prompt volume explorer. A state switch shows the data, loading and empty states; a keyword
//! analysis answers later through a future, and a web address answers at once.

use dioxus::prelude::*;
use rv2_kit::screens::prompt_volume_explorer::{
    AnalyseMode, AnalyseReply, PromptVolumeExplorer, VolumeRow, sample_results,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DemoState {
    Data,
    Loading,
    Empty,
}

impl DemoState {
    fn label(self) -> &'static str {
        match self {
            Self::Data => "Data",
            Self::Loading => "Loading",
            Self::Empty => "Empty",
        }
    }
}

/// A twelve-month series that climbs by `step` from `start`, with a dip in the middle so the sparkline has shape.
fn series(start: f64, step: f64) -> Vec<f64> {
    (0..12)
        .map(|month| {
            let dip = if month == 6 { -step * 2.0 } else { 0.0 };
            (start + step * f64::from(month) + dip).round()
        })
        .collect()
}

fn row(id: &str, text: &str, volume: f64, change: f64, trend: Vec<f64>) -> VolumeRow {
    VolumeRow {
        id: id.into(),
        text: text.into(),
        volume,
        change,
        trend,
    }
}

fn prompts() -> Vec<VolumeRow> {
    vec![
        row(
            "p1",
            "best running shoes for flat feet",
            49_400.0,
            3.2,
            series(41_000.0, 420.0),
        ),
        row(
            "p2",
            "how to choose a trail running shoe",
            22_100.0,
            -1.4,
            series(23_000.0, -60.0),
        ),
        row(
            "p3",
            "brightline vs competitor sneakers",
            8_300.0,
            0.0,
            series(8_200.0, 4.0),
        ),
        row(
            "p4",
            "ai answer engine optimisation basics",
            14_900.0,
            6.8,
            series(12_000.0, 260.0),
        ),
        row(
            "p5",
            "sustainable footwear brands",
            31_000.0,
            -0.6,
            series(31_500.0, -30.0),
        ),
    ]
}

fn popular() -> Vec<VolumeRow> {
    vec![
        row(
            "pop1",
            "brightline",
            549_400.0,
            2.1,
            series(520_000.0, 2_000.0),
        ),
        row(
            "pop2",
            "brightline vs competitor",
            12_000.0,
            0.4,
            series(11_800.0, 20.0),
        ),
        row(
            "pop3",
            "brightline ai visibility",
            4_100.0,
            5.5,
            series(3_600.0, 40.0),
        ),
        row(
            "pop4",
            "gear buying guide",
            88_000.0,
            -2.0,
            series(90_000.0, -300.0),
        ),
        row(
            "pop5",
            "answer engine optimisation",
            61_000.0,
            9.3,
            series(52_000.0, 800.0),
        ),
        row(
            "pop6",
            "content strategy",
            27_500.0,
            1.0,
            series(27_000.0, 60.0),
        ),
        row(
            "pop7",
            "product comparison",
            19_800.0,
            -0.2,
            series(19_900.0, -5.0),
        ),
    ]
}

fn rising() -> Vec<VolumeRow> {
    vec![
        row(
            "ris1",
            "generative ai tools",
            1_200_000.0,
            14.0,
            series(820_000.0, 30_000.0),
        ),
        row(
            "ris2",
            "answer engine optimisation",
            61_000.0,
            9.3,
            series(52_000.0, 800.0),
        ),
        row(
            "ris3",
            "generative ai",
            2_400_000.0,
            7.1,
            series(1_900_000.0, 40_000.0),
        ),
        row(
            "ris4",
            "brand visibility",
            9_800.0,
            4.2,
            series(8_700.0, 90.0),
        ),
        row(
            "ris5",
            "search overviews",
            3_300.0,
            3.9,
            series(2_900.0, 35.0),
        ),
        row(
            "ris6",
            "ai content review",
            1_600.0,
            2.5,
            series(1_500.0, 9.0),
        ),
        row("ris7", "content seo", 14_000.0, 1.8, series(13_600.0, 33.0)),
    ]
}

fn falling() -> Vec<VolumeRow> {
    vec![
        row(
            "fal1",
            "legacy product tour",
            2_900.0,
            -6.0,
            series(3_400.0, -45.0),
        ),
        row(
            "fal2",
            "discount code stacking",
            1_100.0,
            -4.2,
            series(1_300.0, -18.0),
        ),
        row(
            "fal3",
            "seasonal sale landing",
            5_600.0,
            -3.1,
            series(6_100.0, -50.0),
        ),
        row("fal4", "old size chart", 800.0, -8.7, series(980.0, -20.0)),
    ]
}

#[component]
pub fn PromptVolumeExplorerDemo() -> Element {
    let mut state = use_signal(|| DemoState::Data);
    let mut last = use_signal(|| "no action yet".to_string());
    let current = state();
    let loading = current == DemoState::Loading;
    let empty = current == DemoState::Empty;

    rsx! {
        div { style: "border: 1px solid var(--kit-rule-soft);",
            div { style: "display: flex; gap: 8px; padding: 8px;", role: "group", "aria-label": "Demo data state",
                for option in [DemoState::Data, DemoState::Loading, DemoState::Empty] {
                    button {
                        key: "{option.label()}",
                        r#type: "button",
                        "aria-pressed": if current == option { "true" } else { "false" },
                        onclick: move |_| state.set(option),
                        "{option.label()}"
                    }
                }
                span { style: "align-self: center;", "last action: {last()}" }
            }
            PromptVolumeExplorer {
                workspace: "Brightline",
                show_sidebar: true,
                prompts: prompts(),
                popular: if empty { Vec::new() } else { popular() },
                rising: if empty { Vec::new() } else { rising() },
                falling: if empty { Vec::new() } else { falling() },
                loading,
                empty,
                on_analyse: Callback::new(|(texts, mode): (Vec<String>, AnalyseMode)| {
                    if mode == AnalyseMode::Url {
                        AnalyseReply::Ready(sample_results(&texts, mode))
                    } else {
                        AnalyseReply::Later(Box::pin(async move { sample_results(&texts, mode) }))
                    }
                }),
                on_navigate: move |label: String| last.set(format!("navigate {label}")),
            }
        }
    }
}
