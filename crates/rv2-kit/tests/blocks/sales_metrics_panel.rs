use crate::common::render;
use crate::sales_breakdown_app;
use dioxus::prelude::*;
use rv2_kit::blocks::sales_metrics_panel::{
    PeriodOption, Ranked, SalesMetric, SalesMetricsPanel, TrendPoint, dollars_compact,
    scaled_widths, sort_ranked,
};

fn sales_cards() -> Vec<SalesMetric> {
    vec![
        SalesMetric {
            id: "rev".into(),
            label: "Revenue".into(),
            value: "$48.2k".into(),
            delta_percent: 12.4,
            delta_in_points: false,
            lower_is_better: false,
            series: vec![1.0, 2.0, 3.0],
        },
        SalesMetric {
            id: "orders".into(),
            label: "Orders".into(),
            value: "612".into(),
            delta_percent: -3.1,
            delta_in_points: false,
            lower_is_better: false,
            series: vec![1.0, 2.0, 3.0],
        },
        SalesMetric {
            id: "aov".into(),
            label: "Average order".into(),
            value: "$78.80".into(),
            delta_percent: 2.2,
            delta_in_points: false,
            lower_is_better: false,
            series: vec![1.0, 2.0, 3.0],
        },
        SalesMetric {
            id: "refunds".into(),
            label: "Refund rate".into(),
            value: "1.8%".into(),
            delta_percent: -0.3,
            delta_in_points: true,
            lower_is_better: true,
            series: vec![1.0, 2.0, 3.0],
        },
    ]
}

#[test]
fn sales_metric_cards_sit_in_order_revenue_orders_average_refund() {
    fn app() -> Element {
        rsx! {
            SalesMetricsPanel {
                metric_cards: sales_cards(),
                periods: vec![],
                trend_series: vec![TrendPoint { date: "Nov 1".into(), value: 1.0 }],
            }
        }
    }
    let html = render(app);
    let at = |label: &str| html.find(&format!("aria-label=\"{label}\"")).expect(label);
    assert!(at("Revenue") < at("Orders"));
    assert!(at("Orders") < at("Average order"));
    assert!(at("Average order") < at("Refund rate"));
}

#[test]
fn sales_refund_delta_reads_in_points_with_a_direction_word() {
    fn app() -> Element {
        rsx! {
            SalesMetricsPanel {
                metric_cards: sales_cards(),
                periods: vec![],
                trend_series: vec![TrendPoint { date: "Nov 1".into(), value: 1.0 }],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("0.3 pts"));
    assert!(html.contains("down vs last period"));
}

#[test]
fn sales_period_is_a_segmented_control_of_week_month_quarter() {
    fn app() -> Element {
        rsx! {
            SalesMetricsPanel {
                metric_cards: vec![],
                periods: vec![
                    PeriodOption { id: "week".into(), label: "Week".into() },
                    PeriodOption { id: "month".into(), label: "Month".into() },
                    PeriodOption { id: "quarter".into(), label: "Quarter".into() },
                ],
                selected_period: Some("month".to_string()),
                trend_series: vec![],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("aria-label=\"Period\""));
    for label in ["Week", "Month", "Quarter"] {
        assert!(html.contains(&format!(">{label}<")), "{label} segment");
    }
}

#[test]
fn sales_trend_value_axis_shows_dollars_at_or_above_the_peak() {
    fn app() -> Element {
        rsx! {
            SalesMetricsPanel {
                metric_cards: sales_cards(),
                periods: vec![],
                trend_series: [1800.0, 3620.0, 2000.0]
                    .iter()
                    .enumerate()
                    .map(|(i, v)| TrendPoint { date: format!("Nov {}", i + 1), value: *v })
                    .collect(),
            }
        }
    }
    let html = render(app);
    assert!(
        html.contains("$4k"),
        "top label 4k is at or above the 3,620 peak"
    );
    assert!(!html.contains("$5k"));
    assert!(html.contains(">Line<") && html.contains(">Bars<"));
}

#[test]
fn sales_breakdown_columns_read_revenue_and_list_five_rows() {
    fn app() -> Element {
        let rows: Vec<Ranked> = (1..=5)
            .map(|i| Ranked {
                id: format!("p{i}"),
                name: format!("Item {i}"),
                value: 1000.0 * i as f64,
            })
            .collect();
        rsx! {
            SalesMetricsPanel {
                metric_cards: vec![],
                periods: vec![],
                trend_series: vec![],
                top_products: rows.clone(),
                channels: rows,
            }
        }
    }
    let html = render(app);
    assert_eq!(
        html.matches("<th scope=\"col\" class=\"kit-sales__num\">Revenue</th>")
            .count(),
        2
    );
    assert_eq!(html.matches("kit-sales__bar-fill").count(), 10);
    assert!(
        html.find("Item 5").unwrap() < html.find("Item 1").unwrap(),
        "largest row first"
    );
}

#[test]
fn sales_dollars_compact_formats_thousands_with_a_dollar_sign() {
    assert_eq!(dollars_compact(48_200.0), "$48.2k");
    assert_eq!(dollars_compact(4_000.0), "$4k");
}

#[test]
fn sales_ranks_largest_first_and_scales() {
    let rows = vec![
        Ranked {
            id: "a".into(),
            name: "a".into(),
            value: 2.0,
        },
        Ranked {
            id: "b".into(),
            name: "b".into(),
            value: 8.0,
        },
    ];
    let sorted = sort_ranked(&rows);
    assert_eq!(sorted[0].id, "b");
    assert_eq!(scaled_widths(&sorted), vec![100.0, 25.0]);
}

#[test]
fn ssr_sales_metric_cards_expose_pressed_state() {
    use rv2_kit::blocks::sales_metrics_panel::{SalesMetric, SalesMetricsPanel, TrendPoint};
    fn app() -> Element {
        rsx! {
            SalesMetricsPanel {
                metric_cards: vec![SalesMetric { id: "rev".into(), label: "Revenue".into(), value: "1".into(), delta_percent: 1.0, delta_in_points: false, lower_is_better: false, series: vec![1.0, 2.0] }],
                periods: vec![],
                trend_series: vec![TrendPoint { date: "d".into(), value: 1.0 }],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("aria-pressed=\"true\""));
    assert!(html.contains("aria-label=\"Chart style\""));
}

#[test]
fn ssr_sales_breakdowns_are_tables_with_name_and_value_columns() {
    let html = render(sales_breakdown_app);
    assert_eq!(html.matches("<table").count(), 2, "one table per breakdown");
    assert!(html.contains("scope=\"col\""));
    assert!(html.contains("scope=\"row\""));
    assert!(html.contains("Team plan") && html.contains("Starter") && html.contains("Direct"));
    assert!(
        !html.contains("kit-part"),
        "breakdowns no longer render as part cards"
    );
    let bars = html.matches("kit-sales__bar-fill").count();
    assert_eq!(bars, 3, "one bar per row");
}

#[test]
fn sales_roll_text_keeps_host_format_and_lands_on_target() {
    use rv2_kit::blocks::sales_metrics_panel::{parse_amount, roll_text};
    let amount = parse_amount("$48.2k").expect("parses");
    assert_eq!(
        (
            amount.prefix.as_str(),
            amount.decimals,
            amount.suffix.as_str()
        ),
        ("$", 1, "k")
    );
    assert_eq!(roll_text("$48.2k", "$50.0k", 6, 12), "$49.8k");
    assert_eq!(roll_text("$48.2k", "$50.0k", 12, 12), "$50.0k");
    assert_eq!(roll_text("n/a", "612", 3, 12), "612");
    assert!(parse_amount("none").is_none());
}
