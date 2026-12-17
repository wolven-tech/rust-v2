use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn MetricTrendCardDemo() -> Element {
    use rv2_kit::components::metric_trend_card::{MetricSeries, MetricTrendCard};
    use rv2_kit::components::series_trend_chart::{SeriesTone, compact_number};
    fn figure(n: f64) -> String {
        if n.fract() == 0.0 {
            compact_number(n)
        } else {
            format!("{n:.1}")
        }
    }
    let labels = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
        .map(|s| s.to_string())
        .to_vec();
    let series = || {
        vec![
            MetricSeries {
                series_name: "Trials".into(),
                series_tone: SeriesTone::Ink,
                series_values: vec![120.0, 150.0, 140.0, 180.0, 170.0, 200.0, 210.0],
            },
            MetricSeries {
                series_name: "Upgrades".into(),
                series_tone: SeriesTone::Ok,
                series_values: vec![40.0, 52.0, 44.0, 60.0, 58.0, 66.0, 72.0],
            },
            MetricSeries {
                series_name: "Renewals".into(),
                series_tone: SeriesTone::Warn,
                series_values: vec![20.0, 24.0, 30.0, 28.0, 33.0, 35.0, 41.0],
            },
        ]
    };
    rsx! {
        Item { slug: "metric-trend-card", name: "MetricTrendCard",
            MetricTrendCard {
                metric_name: "New accounts",
                headline_value: "1,284",
                change_value: 8.1,
                change_suffix: "%",
                axis_labels: labels.clone(),
                data_series: series(),
                format_value: figure as fn(f64) -> String,
                footer_text: Some("Refreshed from the nightly load.".to_string()),
            }
        }
        Item { slug: "metric-trend-card-negative", name: "MetricTrendCard (negative change)",
            MetricTrendCard {
                metric_name: "New accounts",
                headline_value: "1,284",
                change_value: -3.2,
                change_suffix: "%",
                axis_labels: labels.clone(),
                data_series: series(),
                format_value: figure as fn(f64) -> String,
                footer_text: Some("Refreshed from the nightly load.".to_string()),
            }
        }
        Item { slug: "metric-trend-card-empty", name: "MetricTrendCard (empty)",
            MetricTrendCard {
                metric_name: "New accounts",
                headline_value: "0",
                change_value: 0.0,
                change_suffix: "%",
                axis_labels: labels,
                data_series: Vec::<MetricSeries>::new(),
                format_value: figure as fn(f64) -> String,
            }
        }
    }
}
