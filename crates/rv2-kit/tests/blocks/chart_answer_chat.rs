use crate::common::render;
use crate::css_rule;
use dioxus::prelude::*;
use rv2_kit::blocks::chart_answer_chat::{
    AnswerBlock, BreakdownGroup, ChartAnswerChat, ChatMessage, EscapeAction, Figure, Prompt, Role,
    TrendPoint, breakdown_shares, escape_action, range_bounds, range_summary, selection_anchor,
    x_pct, y_pct,
};

const CHAT_CSS: &str = include_str!("../../assets/chart-answer-chat.css");

#[test]
fn chart_axes_map_the_first_point_to_eight_percent_and_the_last_to_ninety_six() {
    assert_eq!(x_pct(0, 12), 8.0);
    assert!((x_pct(12, 12) - 96.0).abs() < 1e-9);
    assert_eq!(y_pct(10.0, 0.0, 10.0), 14.0);
    assert_eq!(y_pct(0.0, 0.0, 10.0), 78.0);
}

#[test]
fn chart_stage_is_one_point_one_five_to_one_and_the_column_spans_nine_to_ninety_one_percent() {
    assert!(CHAT_CSS.contains("aspect-ratio: 1.15 / 1;"));
    let log = css_rule(CHAT_CSS, ".kit-chat__log");
    assert!(log.contains("left: 9%"));
    assert!(log.contains("width: 82%"));
}

#[test]
fn chart_trend_card_is_36_point_2_cqh_tall_and_has_its_legend_at_the_top_right() {
    assert!(CHAT_CSS.contains("height: 36.2cqh;"));
    assert!(css_rule(CHAT_CSS, ".kit-chat__legend").contains("top: 3%"));
}

fn chat_app() -> Element {
    let points: Vec<TrendPoint> = (27..=39)
        .map(|w| TrendPoint {
            x_label: format!("W{w}"),
            value: if w == 36 { 1640.0 } else { 1200.0 },
            comparison_value: Some(1000.0),
        })
        .collect();
    let prompts = [
        "Break it down by region",
        "Forecast next quarter",
        "Why did week 36 jump?",
    ]
    .iter()
    .enumerate()
    .map(|(i, l)| Prompt {
        id: format!("p{i}"),
        label: l.to_string(),
    })
    .collect();
    rsx! {
        ChartAnswerChat {
            messages: vec![ChatMessage {
                id: "a1".into(),
                role: Role::Assistant,
                text: Some("Signups closed at 18.4k, 11% ahead of last year.".into()),
                blocks: vec![
                    AnswerBlock::Figures(vec![Figure {
                        label: "Signups".into(),
                        value: "18.4k".into(),
                        delta_percent: 11.0,
                    }]),
                    AnswerBlock::Trend {
                        block_id: "t1".into(),
                        series_label: "This period".into(),
                        comparison_label: "Last period".into(),
                        points,
                        hint: Some("Drag across the chart to ask about a span of weeks.".into()),
                    },
                ],
                failed: false,
            }],
            suggested_prompts: prompts,
            sources: vec!["CRM".to_string(), "Billing".to_string()],
        }
    }
}

#[test]
fn chart_at_rest_has_three_suggestions_two_sources_and_four_icon_buttons() {
    let html = render(chat_app);
    assert_eq!(html.matches("class=\"kit-chat__action\"").count(), 3);
    assert_eq!(html.matches("class=\"kit-chat__source-chip\"").count(), 2);
    assert_eq!(html.matches("class=\"kit-chat__icon-btn\"").count(), 4);
    assert!(html.contains("kit-chat__source-chip\">CRM<"));
}

#[test]
fn chart_peak_tooltip_shows_week_and_both_series_at_rest() {
    let html = render(chat_app);
    assert!(html.contains("kit-chat__tip"));
    assert!(html.contains("W36"));
    assert!(html.contains("This period 1,640"));
    assert!(html.contains("Last period 1,000"));
}

#[test]
fn chart_has_three_value_labels_three_week_labels_and_a_legend() {
    let html = render(chat_app);
    assert_eq!(html.matches("class=\"kit-chat__axis ").count(), 3);
    assert_eq!(html.matches("class=\"kit-chat__week ").count(), 3);
    assert!(html.contains("kit-chat__legend"));
}

#[test]
fn chart_composer_puts_the_model_picker_right_of_the_text_area_and_the_send_control_last() {
    let html = render(chat_app);
    let plus = html.find("kit-chat__plus").expect("plus");
    let approval = html.find("kit-chat__approval").expect("approval");
    let model = html.find("kit-chat__model\"").expect("model");
    let send = html.find("kit-chat__send").expect("send");
    let input = html.find("kit-chat__input").expect("input");
    assert!(plus < approval && approval < model && model < send);
    assert!(
        input < model,
        "the model picker sits right of the text area"
    );
}

#[test]
fn chart_suggestion_row_sits_before_the_composer_box() {
    let html = render(chat_app);
    let prompts = html.find("kit-chat__prompts").expect("prompts");
    let box_at = html.find("kit-chat__box").expect("box");
    assert!(prompts < box_at);
}

#[test]
fn chart_range_bounds_and_summary() {
    assert_eq!(range_bounds(4, 1), (1, 4));
    let (change, sum) = range_summary(&[10.0, 12.0, 15.0], 0, 2);
    assert!((change - 50.0).abs() < 1e-9);
    assert!((sum - 37.0).abs() < 1e-9);
    assert_eq!(selection_anchor(None, 3), 3);
    assert_eq!(selection_anchor(Some(1), 3), 1);
}

#[test]
fn chart_escape_clears_selection_before_text() {
    assert_eq!(escape_action(true, true), EscapeAction::ClearSelection);
    assert_eq!(escape_action(false, true), EscapeAction::ClearText);
    assert_eq!(escape_action(false, false), EscapeAction::None);
}

#[test]
fn chart_breakdown_shares_sum_to_total_share() {
    let groups = vec![
        BreakdownGroup {
            label: "a".into(),
            value: 3.0,
        },
        BreakdownGroup {
            label: "b".into(),
            value: 1.0,
        },
    ];
    let shares = breakdown_shares(&groups);
    assert!((shares[0] - 75.0).abs() < 1e-9);
    assert!((shares.iter().sum::<f64>() - 100.0).abs() < 1e-9);
}

#[test]
fn forecast_band_geometry_covers_forecast_points() {
    use rv2_kit::blocks::chart_answer_chat::{ForecastPoint, forecast_geometry};
    let points = vec![
        ForecastPoint {
            x_label: "a".into(),
            value: 1.0,
            band_low: None,
            band_high: None,
        },
        ForecastPoint {
            x_label: "b".into(),
            value: 2.0,
            band_low: Some(1.5),
            band_high: Some(2.5),
        },
        ForecastPoint {
            x_label: "c".into(),
            value: 3.0,
            band_low: Some(2.5),
            band_high: Some(3.5),
        },
    ];
    let geo = forecast_geometry(&points, 1);
    assert!(!geo.actual.is_empty());
    assert!(!geo.band.is_empty());
    assert_eq!(geo.forecast.split(' ').count(), 3);
}

#[test]
fn chat_forecast_band_is_absent_when_no_point_has_band_values() {
    use rv2_kit::blocks::chart_answer_chat::{ForecastPoint, forecast_geometry};
    let points = vec![
        ForecastPoint {
            x_label: "W1".into(),
            value: 1.0,
            band_low: None,
            band_high: None,
        },
        ForecastPoint {
            x_label: "W2".into(),
            value: 2.0,
            band_low: None,
            band_high: None,
        },
    ];
    let geometry = forecast_geometry(&points, 1);
    assert!(geometry.band.is_empty());
    assert!(!geometry.forecast.is_empty());
}
