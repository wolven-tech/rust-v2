use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn SalesItem() -> Element {
    use rv2_kit::blocks::sales_metrics_panel::*;
    let mut metric = use_signal(|| None::<String>);
    let mut period = use_signal(|| "month".to_string());
    let mut style = use_signal(|| ChartStyle::Line);
    let mut compare = use_signal(|| false);
    let mut exported = use_signal(String::new);
    let cards = vec![
        SalesMetric {
            id: "rev".into(),
            label: "Revenue".into(),
            value: "$48.2k".into(),
            delta_percent: 12.4,
            delta_in_points: false,
            lower_is_better: false,
            series: vec![3.0, 4.0, 3.8, 5.0, 6.0, 5.5, 7.0],
        },
        SalesMetric {
            id: "orders".into(),
            label: "Orders".into(),
            value: "612".into(),
            delta_percent: -3.1,
            delta_in_points: false,
            lower_is_better: false,
            series: vec![90.0, 84.0, 88.0, 80.0, 86.0, 82.0, 79.0],
        },
        SalesMetric {
            id: "aov".into(),
            label: "Average order".into(),
            value: "$78.80".into(),
            delta_percent: 2.2,
            delta_in_points: false,
            lower_is_better: false,
            series: vec![76.0, 77.0, 77.5, 78.0, 78.2, 78.5, 78.8],
        },
        SalesMetric {
            id: "refunds".into(),
            label: "Refund rate".into(),
            value: "1.8%".into(),
            delta_percent: -0.3,
            delta_in_points: true,
            lower_is_better: true,
            series: vec![2.4, 2.2, 2.3, 2.1, 2.0, 1.9, 1.8],
        },
    ];
    // Daily revenue in dollars, 1 to 21 Nov; sums to the Revenue card's $48.2k.
    let daily: [f64; 21] = [
        1800.0, 1950.0, 2100.0, 2650.0, 2200.0, 2000.0, 1800.0, 1780.0, 2000.0, 2300.0, 2900.0,
        3620.0, 3000.0, 2600.0, 2250.0, 2200.0, 2150.0, 2250.0, 2550.0, 2300.0, 1800.0,
    ];
    let trend: Vec<TrendPoint> = daily
        .iter()
        .enumerate()
        .map(|(i, value)| TrendPoint {
            date: format!("Nov {}", i + 1),
            value: *value,
        })
        .collect();
    let previous: Vec<f64> = daily.iter().map(|v| v * 0.9).collect();
    rsx! {
        Item { slug: "sales-metrics-panel", name: "SalesMetricsPanel",
            div {
            SalesMetricsPanel {
                title: "Sales",
                subtitle: "Kiosk network · Last 30 days",
                metric_cards: cards,
                selected_metric: metric(),
                on_metric_change: move |m: String| metric.set(Some(m)),
                periods: vec![
                    PeriodOption { id: "week".into(), label: "Week".into() },
                    PeriodOption { id: "month".into(), label: "Month".into() },
                    PeriodOption { id: "quarter".into(), label: "Quarter".into() },
                ],
                selected_period: period(),
                on_period_change: move |p: String| period.set(p),
                trend_series: trend,
                previous_series: previous,
                chart_style: style(),
                on_chart_style_change: move |s: ChartStyle| style.set(s),
                compare_enabled: compare(),
                on_compare_change: move |c: bool| compare.set(c),
                top_products: vec![
                    Ranked { id: "trail".into(), name: "Trail jacket".into(), value: 12_100.0 },
                    Ranked { id: "rain".into(), name: "Rain shell".into(), value: 9_400.0 },
                    Ranked { id: "fleece".into(), name: "Fleece vest".into(), value: 8_200.0 },
                    Ranked { id: "socks".into(), name: "Wool socks".into(), value: 4_300.0 },
                    Ranked { id: "cap".into(), name: "Canvas cap".into(), value: 2_900.0 },
                ],
                channels: vec![
                    Ranked { id: "web".into(), name: "Web shop".into(), value: 21_700.0 },
                    Ranked { id: "partner".into(), name: "Partner stores".into(), value: 11_400.0 },
                    Ranked { id: "market".into(), name: "Marketplace".into(), value: 8_900.0 },
                    Ranked { id: "phone".into(), name: "Phone orders".into(), value: 3_600.0 },
                    Ranked { id: "events".into(), name: "Events".into(), value: 2_600.0 },
                ],
                on_export: move |f: ExportFormat| exported.set(format!("Exported as {}", f.label())),
            }
            p { role: "status", "aria-live": "polite", "{exported}" }
            }
        }
    }
}
