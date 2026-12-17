use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::blocks::metric_overview_board::{
    MetricOverviewBoard, OverviewSeries, PickOption, ProductCard, StatMetric, card_axis,
    good_or_bad, overview_totals, percent_change, visible_series,
};

#[test]
fn overview_card_axis_keeps_only_first_and_last_date_labels() {
    let labels: Vec<String> = (1..=5).map(|d| format!("D{d}")).collect();
    assert_eq!(
        card_axis(5, &labels),
        vec!["D1", "", "", "", "D5"]
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>()
    );
}

#[test]
fn overview_lower_is_better_footer_says_good_for_a_fall() {
    fn app() -> Element {
        rsx! {
            MetricOverviewBoard {
                stat_cards: vec![StatMetric {
                    id: "refunds".into(),
                    label: "Refunds".into(),
                    total: 107.0,
                    format_total: rv2_kit::components::series_trend_chart::group_digits,
                    current_series: vec![40.0, 67.0],
                    previous_series: vec![60.0, 84.0],
                    lower_is_better: true,
                }],
                overview_series: vec![OverviewSeries { label: "A".into(), values: vec![1.0, 2.0] }],
                axis_labels: vec!["1 Nov".into(), "Today".into()],
                segment_options: vec![PickOption { id: "all".into(), label: "All items".into() }, PickOption { id: "A".into(), label: "A".into() }],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("down, good vs Previous period"));
    assert!(html.contains("data-verdict=\"good\""));
}

#[test]
fn overview_product_card_shows_figure_comparisons_and_both_actions() {
    fn app() -> Element {
        rsx! {
            MetricOverviewBoard {
                stat_cards: vec![],
                overview_series: vec![OverviewSeries { label: "A".into(), values: vec![1.0, 2.0] }],
                axis_labels: vec!["1 Nov".into(), "Today".into()],
                product_card: Some(ProductCard {
                    name: "Desk license".into(),
                    tag: "One-time".into(),
                    figure_label: "Seats sold".into(),
                    figure_value: "438".into(),
                    delta_percent: 6.3,
                    series: vec![412.0, 438.0],
                    comparisons: vec![("Last period".into(), "412".into()), ("This period".into(), "438".into())],
                }),
                setup_action: ("Set up".to_string(), EventHandler::new(|_| {})),
                footer_action: ("See full analytics".to_string(), EventHandler::new(|_| {})),
            }
        }
    }
    let html = render(app);
    for text in [
        "Desk license",
        "One-time",
        "Seats sold",
        "up 6.3%",
        "Last period",
        "Set up",
        "See full analytics",
    ] {
        assert!(html.contains(text), "{text}");
    }
}

fn metric_app() -> Element {
    use rv2_kit::blocks::metric_overview_board::{MetricOverviewBoard, OverviewSeries, StatMetric};
    let stat = |id: &str, label: &str| StatMetric {
        id: id.into(),
        label: label.into(),
        total: 42.1,
        format_total: |v| format!("{v:.1}"),
        current_series: vec![1.0, 2.0, 3.0, 4.0],
        previous_series: vec![1.0, 1.5, 2.0, 2.5],
        lower_is_better: false,
    };
    rsx! {
        MetricOverviewBoard {
            stat_cards: vec![stat("a", "Revenue"), stat("b", "Sign-ups"), stat("c", "Refunds")],
            overview_series: vec![OverviewSeries { label: "All".into(), values: vec![1.0, 2.0, 3.0] }],
            axis_labels: vec!["1 Nov".into(), "15 Nov".into(), "Today".into()],
            overview_previous: vec![1.0, 1.0, 2.0],
        }
    }
}

#[test]
fn metric_board_at_rest_draws_no_tooltip_and_says_vs_last_period_after_each_badge() {
    let html = render(metric_app);
    assert_eq!(html.matches("kit-metric-card__tooltip").count(), 0);
    assert_eq!(html.matches("vs last period").count(), 3);
}

#[test]
fn overview_change_and_segments() {
    assert!((percent_change(110.0, 100.0) - 10.0).abs() < 1e-9);
    assert_eq!(percent_change(5.0, 0.0), 0.0);
    assert_eq!(good_or_bad(-1.0, true), "good");
    assert_eq!(good_or_bad(1.0, true), "bad");
    let series = vec![
        OverviewSeries {
            label: "A".into(),
            values: vec![1.0, 2.0],
        },
        OverviewSeries {
            label: "B".into(),
            values: vec![3.0, 4.0],
        },
    ];
    assert_eq!(visible_series(&series, "A").len(), 1);
    assert_eq!(
        overview_totals(&visible_series(&series, "all")),
        vec![4.0, 6.0]
    );
}

#[test]
fn ssr_listpicker_closed_has_haspopup_and_no_options() {
    use rv2_kit::blocks::metric_overview_board::{ListPicker, PickOption};
    fn app() -> Element {
        rsx! {
            ListPicker {
                options: vec![PickOption { id: "w".into(), label: "Week".into() }],
                selected: Some("w".to_string()),
                label: "Period",
                on_change: move |_: String| {},
            }
        }
    }
    let html = render(app);
    assert!(html.contains("aria-haspopup=\"listbox\""));
    assert!(html.contains("aria-expanded=\"false\""));
    assert!(!html.contains("role=\"option\""));
}

#[test]
fn ssr_metric_overview_has_pickers_and_focus_card() {
    use rv2_kit::blocks::metric_overview_board::{MetricOverviewBoard, OverviewSeries, PickOption};
    fn app() -> Element {
        rsx! {
            MetricOverviewBoard {
                stat_cards: vec![],
                overview_series: vec![OverviewSeries { label: "A".into(), values: vec![1.0] }],
                axis_labels: vec!["Mon".into()],
                period_options: vec![PickOption { id: "w".into(), label: "Week".into() }],
                segment_options: vec![PickOption { id: "all".into(), label: "All".into() }, PickOption { id: "A".into(), label: "A".into() }],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("aria-haspopup=\"listbox\""));
    assert!(
        !html.contains("kit-mob__product"),
        "no product card without one"
    );
}

#[test]
fn overview_roll_eases_from_old_to_new_and_lands_exactly() {
    use rv2_kit::blocks::metric_overview_board::roll_at;
    assert_eq!(roll_at(0.0, 10.0, 0, 4), 0.0);
    assert_eq!(roll_at(0.0, 10.0, 4, 4), 10.0);
    assert!(roll_at(0.0, 10.0, 1, 4) < roll_at(0.0, 10.0, 2, 4));
    assert!(
        roll_at(0.0, 10.0, 1, 4) > 5.0,
        "ease-out front-loads the change"
    );
    assert_eq!(roll_at(7.5, 7.5, 2, 4), 7.5);
}
