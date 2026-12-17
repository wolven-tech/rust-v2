use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn OverviewItem() -> Element {
    use rv2_kit::blocks::metric_overview_board::*;
    let mut period = use_signal(|| "30d".to_string());
    let mut segment = use_signal(|| ALL_SEGMENTS.to_string());
    let axis: Vec<String> = (1..=30)
        .map(|d| match d {
            1 => "1 Nov".to_string(),
            30 => "Today".to_string(),
            _ => format!("{d} Nov"),
        })
        .collect();
    // A rising daily shape with a small wave, scaled so its sum is the period total.
    let fit = |start: f64, end: f64, phase: f64, total: f64| -> Vec<f64> {
        let raw: Vec<f64> = (0..30)
            .map(|i| {
                let t = i as f64 / 29.0;
                start + (end - start) * t + 0.04 * start * (i as f64 * 0.9 + phase).sin()
            })
            .collect();
        let sum: f64 = raw.iter().sum();
        raw.iter().map(|v| v * total / sum).collect()
    };
    let cards = vec![
        StatMetric {
            id: "rev".into(),
            label: "Revenue".into(),
            total: 42_100.0,
            format_total: rv2_kit::blocks::sales_metrics_panel::dollars_compact,
            current_series: fit(1_100.0, 1_500.0, 0.0, 42_100.0),
            previous_series: fit(1_000.0, 1_350.0, 0.0, 42_100.0 / 1.084),
            lower_is_better: false,
        },
        StatMetric {
            id: "signups".into(),
            label: "Sign-ups".into(),
            total: 1_914.0,
            format_total: rv2_kit::components::series_trend_chart::group_digits,
            current_series: fit(52.0, 75.0, 1.0, 1_914.0),
            previous_series: fit(47.0, 68.0, 1.0, 1_914.0 / 1.099),
            lower_is_better: false,
        },
        StatMetric {
            id: "refunds".into(),
            label: "Refunds".into(),
            total: 107.0,
            format_total: rv2_kit::components::series_trend_chart::group_digits,
            current_series: fit(3.0, 4.0, 2.0, 107.0),
            previous_series: fit(4.5, 5.5, 2.0, 107.0 / 0.743),
            lower_is_better: true,
        },
    ];
    let overview = vec![
        OverviewSeries {
            label: "Desk license".into(),
            values: fit(330.0, 420.0, 0.5, 11_200.0),
        },
        OverviewSeries {
            label: "Add-ons".into(),
            values: fit(230.0, 280.0, 2.5, 7_400.0),
        },
    ];
    let overview_previous = fit(520.0, 600.0, 1.5, 18_600.0 / 1.062);
    let product = ProductCard {
        name: "Desk license".into(),
        tag: "One-time".into(),
        figure_label: "Seats sold".into(),
        figure_value: "438".into(),
        delta_percent: 6.3,
        series: (0..30).map(|i| 400.0 + 38.0 * i as f64 / 29.0).collect(),
        comparisons: vec![
            ("Last period".into(), "412".into()),
            ("This period".into(), "438".into()),
        ],
    };
    rsx! {
        Item { slug: "metric-overview-board", name: "MetricOverviewBoard",
            MetricOverviewBoard {
                stat_cards: cards,
                overview_series: overview,
                overview_previous,
                overview_title: "Sales overview",
                axis_labels: axis,
                period_options: vec![
                    PickOption { id: "7d".into(), label: "Last 7 days".into() },
                    PickOption { id: "30d".into(), label: "Last 30 days".into() },
                    PickOption { id: "90d".into(), label: "Last 90 days".into() },
                ],
                selected_period: period(),
                on_period_change: move |p: String| period.set(p),
                period_mark: rsx! {
                    svg { width: "14", height: "14", view_box: "0 0 16 16", fill: "none", stroke: "currentColor", "aria-hidden": "true",
                        rect { x: "2", y: "3", width: "12", height: "11", rx: "2" }
                        path { d: "M2 6.5h12M5.5 1.5v3M10.5 1.5v3" }
                    }
                },
                segment_options: vec![
                    PickOption { id: ALL_SEGMENTS.into(), label: "All items".into() },
                    PickOption { id: "Desk license".into(), label: "Desk license".into() },
                    PickOption { id: "Add-ons".into(), label: "Add-ons".into() },
                ],
                selected_segment: segment(),
                on_segment_change: move |s: String| segment.set(s),
                heading: "Dashboard".to_string(),
                format_amount: rv2_kit::blocks::sales_metrics_panel::dollars_compact,
                product_card: product,
                setup_action: ("Set up".to_string(), EventHandler::new(|_| {})),
                footer_action: ("See full analytics".to_string(), EventHandler::new(|_| {})),
            }
        }
    }
}
