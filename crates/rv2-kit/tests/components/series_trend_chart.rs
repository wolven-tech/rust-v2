use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::series_trend_chart::{
    ChartVariant, IndexMove, Rect, SeriesTone, SeriesTrendChart, TrendSeries, area_path,
    axis_indices, compact_number, group_digits, line_path, nearest_index, nice_axis, non_negative,
    project_x, project_y, share, share_label, signed_percent, stack_bounds, step_index,
    tick_values, treemap_layout, value_domain, wrap_index,
};

#[test]
fn chart_carries_its_height_setting_to_the_phone_plot() {
    fn app() -> Element {
        rsx! {
            rv2_kit::components::series_trend_chart::SeriesTrendBlock {
                title: "Completed",
                label: "Weekly completions",
                x_labels: vec!["W1".to_string(), "W2".to_string(), "W3".to_string(), "W4".to_string()],
                series: vec![rv2_kit::components::series_trend_chart::TrendSeries {
                    name: "This period".into(),
                    values: vec![Some(3.0), Some(5.0), Some(4.0), None],
                    tone: rv2_kit::components::series_trend_chart::SeriesTone::Series1,
                    emphasis: true,
                    is_earlier: false,
                }],
                sparklines: vec![],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("--kit-trend-height: 220px"));
    assert!(html.contains("preserveAspectRatio=\"none\""));
    let css = include_str!("../../assets/series-trend-chart.css");
    assert!(css.contains("height: var(--kit-trend-height);"));
}

#[test]
fn phone_mode_control_takes_its_own_line_with_full_labels() {
    let css = include_str!("../../assets/series-trend-chart.css");
    assert!(css.contains(".kit-series-block__modes {\n    flex: 1 1 100%;\n  }"));
    assert!(css.contains(".kit-series-block__mode {\n    white-space: nowrap;"));
}

#[test]
fn nice_axis_rounds_outwards_to_a_round_step() {
    let (lo, hi, step) = nice_axis(0.0, 87.0, 4);
    assert_eq!(step, 20.0);
    assert_eq!((lo, hi), (0.0, 100.0));
}

#[test]
fn tick_values_span_the_axis_inclusive() {
    assert_eq!(
        tick_values(0.0, 100.0, 25.0),
        vec![0.0, 25.0, 50.0, 75.0, 100.0]
    );
}

#[test]
fn value_domain_anchors_at_zero_only_when_asked() {
    assert_eq!(value_domain([40.0, 42.0], true), (0.0, 42.0));
    assert_eq!(value_domain([40.0, 42.0], false), (40.0, 42.0));
    assert_eq!(value_domain(Vec::<f64>::new(), true), (0.0, 1.0));
    assert_eq!(value_domain([f64::NAN, 3.0], true), (0.0, 3.0));
}

#[test]
fn project_maps_extremes_to_the_edges() {
    assert_eq!(project_y(10.0, 0.0, 10.0, 0.0, 100.0), 0.0);
    assert_eq!(project_y(0.0, 0.0, 10.0, 0.0, 100.0), 100.0);
    assert_eq!(project_x(0, 5, 10.0, 90.0), 10.0);
    assert_eq!(project_x(4, 5, 10.0, 90.0), 90.0);
    assert_eq!(project_x(0, 1, 10.0, 90.0), 50.0);
}

#[test]
fn line_path_lifts_the_pen_at_gaps() {
    let points = [Some((0.0, 0.0)), Some((1.0, 1.0)), None, Some((2.0, 2.0))];
    assert_eq!(line_path(&points), "M0.00 0.00 L1.00 1.00 M2.00 2.00");
}

#[test]
fn area_path_closes_each_run_on_the_baseline() {
    let points = [Some((0.0, 1.0)), Some((2.0, 1.0))];
    assert_eq!(
        area_path(&points, 5.0),
        "M0.00 1.00 L2.00 1.00 L2.00 5.00 L0.00 5.00 Z"
    );
}

#[test]
fn axis_indices_pick_first_middle_last() {
    assert_eq!(axis_indices(7), vec![0, 3, 6]);
    assert_eq!(axis_indices(21), vec![0, 10, 20]);
    assert_eq!(axis_indices(2), vec![0, 1]);
    assert_eq!(axis_indices(1), vec![0]);
    assert!(axis_indices(0).is_empty());
}

#[test]
fn nearest_index_snaps_to_the_closest_point() {
    assert_eq!(nearest_index(0.0, 5, 0.0, 100.0), Some(0));
    assert_eq!(nearest_index(49.0, 5, 0.0, 100.0), Some(2));
    assert_eq!(nearest_index(400.0, 5, 0.0, 100.0), Some(4));
    assert_eq!(nearest_index(10.0, 0, 0.0, 100.0), None);
}

#[test]
fn step_index_clamps_and_jumps() {
    assert_eq!(step_index(Some(2), 5, IndexMove::Next), Some(3));
    assert_eq!(step_index(Some(4), 5, IndexMove::Next), Some(4));
    assert_eq!(step_index(Some(0), 5, IndexMove::Prev), Some(0));
    assert_eq!(step_index(None, 5, IndexMove::Next), Some(0));
    assert_eq!(step_index(None, 5, IndexMove::Prev), Some(4));
    assert_eq!(step_index(Some(1), 5, IndexMove::Last), Some(4));
    assert_eq!(step_index(Some(3), 5, IndexMove::First), Some(0));
    assert_eq!(step_index(Some(0), 0, IndexMove::Next), None);
}

#[test]
fn wrap_index_wraps_at_both_ends() {
    assert_eq!(wrap_index(2, 3, true), 0);
    assert_eq!(wrap_index(0, 3, false), 2);
    assert_eq!(wrap_index(1, 3, true), 2);
}

#[test]
fn stack_bounds_accumulate_non_negative_values() {
    assert_eq!(
        stack_bounds(&[2.0, -1.0, 3.0]),
        vec![(0.0, 2.0), (2.0, 2.0), (2.0, 5.0)]
    );
}

#[test]
fn number_text_is_compact_grouped_and_signed() {
    assert_eq!(compact_number(1234.0), "1.2k");
    assert_eq!(compact_number(640_000.0), "640k");
    assert_eq!(compact_number(8_600_000.0), "8.6M");
    assert_eq!(compact_number(3_100_000_000.0), "3.1B");
    assert_eq!(group_digits(1284.0), "1,284");
    assert_eq!(signed_percent(4.5), "+4.5%");
    assert_eq!(signed_percent(-7.5), "-7.5%");
    assert_eq!(share_label(0.004), "<1%");
    assert_eq!(share_label(0.6), "60%");
}

#[test]
fn treemap_tiles_keep_order_and_fill_the_area() {
    let rects = treemap_layout(
        &[30.0, 50.0, 20.0],
        Rect {
            x: 0.0,
            y: 0.0,
            w: 100.0,
            h: 100.0,
        },
    );
    let area: f64 = rects.iter().map(|r| r.w * r.h).sum();
    assert!((area - 10_000.0).abs() < 1e-6);
    assert_eq!(rects.len(), 3);
    assert!(rects[1].w * rects[1].h > rects[2].w * rects[2].h);
}

#[test]
fn non_negative_and_share_guard_bad_input() {
    assert_eq!(non_negative(f64::NAN), 0.0);
    assert_eq!(non_negative(-3.0), 0.0);
    assert_eq!(share(5.0, 0.0), 0.0);
}

fn trend_app() -> Element {
    rsx! {
        SeriesTrendChart {
            x_labels: (1..=7).map(|d| format!("D{d}")).collect::<Vec<_>>(),
            series: vec![
                TrendSeries { name: "A".into(), values: vec![Some(1.0), Some(2.0), None, Some(4.0), Some(5.0), Some(6.0), Some(7.0)], tone: SeriesTone::Ink, emphasis: true, is_earlier: false },
                TrendSeries { name: "B".into(), values: vec![Some(2.0); 7], tone: SeriesTone::Ok, emphasis: false, is_earlier: true },
            ],
            label: "Requests",
        }
    }
}

#[test]
fn trend_chart_draws_first_middle_last_labels_only() {
    let html = render(trend_app);
    assert!(html.contains("aria-label=\"Requests\""));
    assert!(html.contains(">D1<"));
    assert!(html.contains(">D4<"));
    assert!(html.contains(">D7<"));
    assert!(!html.contains(">D2<"));
    assert!(!html.contains(">D5<"));
}

fn trend_empty_app() -> Element {
    rsx! {
        SeriesTrendChart {
            x_labels: vec!["a".to_string(), "b".to_string()],
            series: vec![TrendSeries { name: "Z".into(), values: vec![Some(0.0), Some(0.0)], tone: SeriesTone::Ink, emphasis: false, is_earlier: false }],
            empty_message: "Nothing yet",
        }
    }
}

#[test]
fn trend_chart_shows_empty_message_for_zeros_only() {
    let html = render(trend_empty_app);
    assert!(html.contains("Nothing yet"));
    assert!(!html.contains("kit-trend__stroke"));
}

fn sparkline_app() -> Element {
    rsx! {
        SeriesTrendChart {
            x_labels: vec!["a".to_string(), "b".to_string(), "c".to_string()],
            series: vec![TrendSeries { name: "S".into(), values: vec![Some(1.0), Some(3.0), Some(2.0)], tone: SeriesTone::Ink, emphasis: false, is_earlier: false }],
            variant: ChartVariant::Sparkline,
        }
    }
}

#[test]
fn sparkline_has_no_axis() {
    let html = render(sparkline_app);
    assert!(!html.contains("kit-trend__date"));
    assert!(!html.contains("kit-trend__tick"));
}

#[test]
fn fixture_reads_38_percent_of_the_window() {
    assert_eq!(share_label(share(76_500.0, 200_000.0)), "38%");
}

#[test]
fn default_token_format_is_compact() {
    assert_eq!(compact_number(200_000.0), "200k");
    assert_eq!(compact_number(1_200_000.0), "1.2M");
}

#[test]
fn provider_model_under_one_percent_reads_less_than_one() {
    assert_eq!(share_label(share(50_000.0, 10_000_000.0)), "<1%");
}
