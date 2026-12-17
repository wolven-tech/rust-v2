use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ProviderUsageChartDemo() -> Element {
    use rv2_kit::components::provider_usage_chart::{
        Measure, ModelUsage, ProviderGroup, ProviderUsageChart, TaskKind, Usage,
    };
    use rv2_kit::components::series_trend_chart::SeriesTone;
    use std::collections::BTreeMap;
    let usage = |tokens: f64| Usage {
        tokens: Some(tokens),
        cost_usd: Some(tokens / 100_000.0),
        request_count: Some(tokens / 1_000.0),
    };
    let model = |name: &str, tokens: f64, tasks: &[(&str, f64)]| ModelUsage {
        model_name: name.into(),
        usage: usage(tokens),
        task_usage: tasks
            .iter()
            .map(|(kind, t)| (kind.to_string(), usage(*t)))
            .collect(),
    };
    let group = |name: &str, tone: SeriesTone, models: Vec<ModelUsage>| ProviderGroup {
        group_name: name.into(),
        group_tone: Some(tone),
        group_logo: None,
        models,
    };
    let groups = vec![
        group(
            "Alder",
            SeriesTone::Ink,
            vec![
                model(
                    "Alder Large",
                    1_400_000.0,
                    &[
                        ("search", 600_000.0),
                        ("analyse", 500_000.0),
                        ("code", 300_000.0),
                    ],
                ),
                model(
                    "Alder Small",
                    600_000.0,
                    &[("code", 400_000.0), ("test", 200_000.0)],
                ),
                model("Alder Mini", 200_000.0, &[("search", 200_000.0)]),
            ],
        ),
        group(
            "Birch",
            SeriesTone::Ok,
            vec![
                model(
                    "Birch Pro",
                    900_000.0,
                    &[
                        ("analyse", 400_000.0),
                        ("code", 300_000.0),
                        ("test", 200_000.0),
                    ],
                ),
                model("Birch Lite", 300_000.0, &[("search", 300_000.0)]),
            ],
        ),
        group(
            "Cedar",
            SeriesTone::Warn,
            vec![
                model(
                    "Cedar One",
                    700_000.0,
                    &[
                        ("search", 250_000.0),
                        ("analyse", 250_000.0),
                        ("test", 200_000.0),
                    ],
                ),
                model("Cedar Two", 500_000.0, &[("code", 500_000.0)]),
                model("Cedar Edge", 100_000.0, &[("test", 100_000.0)]),
            ],
        ),
        group(
            "Dune",
            SeriesTone::Fault,
            vec![
                model(
                    "Dune Core",
                    450_000.0,
                    &[("analyse", 250_000.0), ("code", 200_000.0)],
                ),
                model("Dune Fast", 50_000.0, &[("search", 50_000.0)]),
            ],
        ),
    ];
    let kind = |label: &str, tone: SeriesTone| TaskKind {
        kind_label: label.into(),
        kind_tone: tone,
        kind_icon: None,
    };
    let task_kinds = BTreeMap::from([
        ("search".to_string(), kind("Search", SeriesTone::Ink)),
        ("analyse".to_string(), kind("Analyse", SeriesTone::Ok)),
        ("code".to_string(), kind("Code", SeriesTone::Warn)),
        ("test".to_string(), kind("Test", SeriesTone::Fault)),
    ]);
    rsx! {
        Item { slug: "provider-usage-chart", name: "ProviderUsageChart",
            ProviderUsageChart {
                provider_groups: groups.clone(),
                measure_options: vec![Measure::Tokens, Measure::Cost, Measure::Requests],
                starting_measure: Measure::Tokens,
                period_label: "This week",
                prior_totals: Some(usage(4_600_000.0)),
                prior_label: Some("last week".to_string()),
                task_kinds: task_kinds.clone(),
            }
        }
        Item { slug: "provider-usage-chart-engaged", name: "ProviderUsageChart (provider engaged)",
            ProviderUsageChart {
                provider_groups: groups,
                measure_options: vec![Measure::Tokens, Measure::Cost, Measure::Requests],
                starting_measure: Measure::Tokens,
                starting_group: Some(1),
                period_label: "This week",
                prior_totals: Some(usage(4_600_000.0)),
                prior_label: Some("last week".to_string()),
                task_kinds,
            }
        }
    }
}
