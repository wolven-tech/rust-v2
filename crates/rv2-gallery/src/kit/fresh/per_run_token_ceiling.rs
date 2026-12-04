//! Demo of the per-run token ceiling: a fortnight of sample runs, a limit, five models,
//! and buttons that add a run or clear the history. The outlier run shows the cut and the
//! break mark; the model list is long enough to fold the legend.

use dioxus::prelude::*;

use rv2_kit::components::per_run_token_ceiling::{Model, PerRunTokenCeiling, Run};
use rv2_kit::components::series_trend_chart::SeriesTone;

const LIMIT: f64 = 250_000.0;

fn sample_models() -> Vec<Model> {
    vec![
        Model {
            id: "fast".into(),
            name: "Quick pass".into(),
            color: None,
        },
        Model {
            id: "balanced".into(),
            name: "Everyday".into(),
            color: None,
        },
        Model {
            id: "deep".into(),
            name: "Deep review".into(),
            color: Some(SeriesTone::Series4),
        },
        Model {
            id: "local".into(),
            name: "On-device".into(),
            color: None,
        },
        Model {
            id: "vision".into(),
            name: "Screens".into(),
            color: None,
        },
    ]
}

const MODEL_IDS: [&str; 4] = ["fast", "balanced", "deep", "local"];

fn sample_runs() -> Vec<Run> {
    (0..26)
        .map(|i| {
            let tokens = match i {
                9 => 1_450_000.0,
                14 => 262_000.0,
                22 => 281_000.0,
                25 => 259_000.0,
                _ => 96_000.0 + ((i * 37) % 19) as f64 * 7_500.0,
            };
            let model = if i == 5 {
                None
            } else {
                Some(MODEL_IDS[i % MODEL_IDS.len()].to_string())
            };
            Run {
                id: format!("run-{:02}", i + 1),
                tokens,
                model,
                label: (i % 6 == 0).then(|| format!("triage pass {}", i + 1)),
            }
        })
        .collect()
}

fn new_run(number: usize) -> Run {
    Run {
        id: format!("run-{number:02}"),
        tokens: 120_000.0 + (number % 7) as f64 * 11_000.0,
        model: Some("balanced".to_string()),
        label: None,
    }
}

#[component]
pub fn PerRunTokenCeilingDemo() -> Element {
    let mut runs = use_signal(sample_runs);
    let mut next_number = use_signal(|| 27usize);
    let mut last_action = use_signal(String::new);
    let note = last_action();

    rsx! {
        div { style: "max-width: 560px; display: grid; gap: 12px;",
            PerRunTokenCeiling {
                runs: runs(),
                limit: LIMIT,
                models: sample_models(),
                on_open: move |_| last_action.set("Run log opened".to_string()),
            }
            div { style: "display: flex; gap: 8px; flex-wrap: wrap;",
                button {
                    r#type: "button",
                    onclick: move |_| {
                        let number = next_number();
                        next_number.set(number + 1);
                        runs.write().push(new_run(number));
                    },
                    "Add run"
                }
                button {
                    r#type: "button",
                    onclick: move |_| runs.write().clear(),
                    "Clear runs"
                }
            }
            p { style: "margin: 0; font-size: 12px;", "{note}" }
        }
    }
}
