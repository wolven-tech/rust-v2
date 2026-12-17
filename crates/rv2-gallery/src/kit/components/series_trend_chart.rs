use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn SeriesTrendChartDemo() -> Element {
    use rv2_kit::components::series_trend_chart::{
        SeriesTone, SeriesTrendBlock, SparkTile, TrendSeries,
    };
    let labels: Vec<String> = (1..=7).map(|w| format!("W{w}")).collect();
    let series = vec![
        TrendSeries {
            name: "Completed".into(),
            values: vec![
                Some(12.0),
                Some(18.0),
                Some(15.0),
                None,
                Some(24.0),
                Some(28.0),
                Some(31.0),
            ],
            tone: SeriesTone::Series1,
            emphasis: true,
            is_earlier: false,
        },
        TrendSeries {
            name: "Opened".into(),
            values: vec![
                Some(14.0),
                Some(11.0),
                Some(17.0),
                Some(16.0),
                Some(13.0),
                Some(15.0),
                Some(19.0),
            ],
            tone: SeriesTone::Muted,
            emphasis: false,
            is_earlier: true,
        },
    ];
    let sparklines = vec![
        SparkTile {
            label: "Open items".into(),
            values: vec![
                Some(9.0),
                Some(11.0),
                Some(10.0),
                Some(13.0),
                Some(12.0),
                Some(14.0),
                Some(16.0),
            ],
            tone: SeriesTone::Series2,
        },
        SparkTile {
            label: "Reopened".into(),
            values: vec![
                Some(2.0),
                Some(1.0),
                Some(3.0),
                Some(2.0),
                Some(4.0),
                Some(3.0),
                Some(2.0),
            ],
            tone: SeriesTone::Series3,
        },
        SparkTile {
            label: "Average age".into(),
            values: vec![
                Some(6.0),
                Some(7.0),
                Some(5.0),
                Some(8.0),
                Some(7.0),
                Some(9.0),
                Some(8.0),
            ],
            tone: SeriesTone::Series4,
        },
    ];
    rsx! {
        Item { slug: "series-trend-chart", name: "SeriesTrendChart",
            SeriesTrendBlock {
                title: "Tickets per week",
                label: "Tickets per week",
                x_labels: labels,
                series,
                sparklines,
            }
        }
    }
}
