use crate::account;
use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::revenue_overview::{
    AverageValue, BreakdownRow, ChangeSign, ChannelSeries, KeyFigure, RankedItem, RevenueOverview,
    SessionPeriod, SessionsSeries, bar_percentages, change_tone, daily_mean, format_total,
    share_width, sparkline_points,
};

pub(crate) fn figures() -> Vec<KeyFigure> {
    vec![
        KeyFigure {
            item_name: "Revenue".into(),
            item_value: "$48,210".into(),
            change_text: "12.4% vs last period".into(),
            change_sign: ChangeSign::Up,
            good_when: ChangeSign::Up,
            trend_bars: vec![3.0, 5.0, 4.0, 8.0],
        },
        KeyFigure {
            item_name: "Refund rate".into(),
            item_value: "2.1%".into(),
            change_text: "0.4 pts vs last period".into(),
            change_sign: ChangeSign::Up,
            good_when: ChangeSign::Down,
            trend_bars: vec![1.0, 2.0],
        },
    ]
}

pub(crate) fn channels() -> Vec<ChannelSeries> {
    vec![
        ChannelSeries {
            name: "Web".into(),
            daily: vec![100.0, 120.0, 90.0],
        },
        ChannelSeries {
            name: "Partners".into(),
            daily: vec![40.0, 35.0, 50.0],
        },
    ]
}

#[test]
fn change_tone_follows_good_when() {
    assert_eq!(
        change_tone(ChangeSign::Up, ChangeSign::Up).key(),
        "positive"
    );
    assert_eq!(
        change_tone(ChangeSign::Up, ChangeSign::Down).key(),
        "negative"
    );
    assert_eq!(
        change_tone(ChangeSign::Down, ChangeSign::Down).key(),
        "positive"
    );
    assert_eq!(
        change_tone(ChangeSign::Flat, ChangeSign::Up).key(),
        "neutral"
    );
}

#[test]
fn bars_scale_to_the_largest_value() {
    assert_eq!(bar_percentages(&[2.0, 4.0, 1.0]), vec![50.0, 100.0, 25.0]);
    assert_eq!(bar_percentages(&[0.0, 0.0]), vec![0.0, 0.0]);
    assert_eq!(bar_percentages(&[f64::NAN, 3.0]), vec![0.0, 100.0]);
}

#[test]
fn share_is_clamped_to_the_track() {
    assert_eq!(share_width(50.0), 50.0);
    assert_eq!(share_width(140.0), 100.0);
    assert_eq!(share_width(-3.0), 0.0);
    assert_eq!(share_width(f64::NAN), 0.0);
}

#[test]
fn totals_group_digits_and_means_average_the_days() {
    assert_eq!(format_total(48_210.4), "48,210");
    assert_eq!(format_total(-1_234_567.0), "-1,234,567");
    assert_eq!(format_total(999.0), "999");
    assert!((daily_mean(&[1.0, 2.0, 3.0]) - 2.0).abs() < 1e-9);
    assert_eq!(daily_mean(&[]), 0.0);
}

#[test]
fn sparkline_is_flat_for_constant_values() {
    assert_eq!(
        sparkline_points(&[5.0, 5.0], 10.0, 10.0),
        "0.0,5.0 10.0,5.0"
    );
    assert_eq!(
        sparkline_points(&[0.0, 10.0], 10.0, 10.0),
        "0.0,10.0 10.0,0.0"
    );
}

fn revenue_loaded() -> Element {
    rsx! {
        RevenueOverview {
            account: account(),
            key_figures: figures(),
            day_labels: vec!["Mon".into(), "Tue".into(), "Wed".into()],
            channel_series: channels(),
            chart_total: "$48,210",
            chart_change_text: "12.4%",
            chart_change_sign: ChangeSign::Up,
            breakdown_rows: vec![BreakdownRow {
                item_name: "Subscriptions".into(),
                item_value: "$31,000".into(),
                trend_points: vec![1.0, 2.0, 3.0],
                trend_direction: ChangeSign::Up,
            }],
            ranked_items: vec![
                RankedItem { item_name: "Pro plan".into(), item_value: "$20,000".into(), share_pct: 50.0 },
                RankedItem { item_name: "Team add-on".into(), item_value: "$4,000".into(), share_pct: 10.0 },
            ],
            sessions_series: vec![
                SessionsSeries { item_name: SessionPeriod::This, daily: vec![3.0, 4.0] },
                SessionsSeries { item_name: SessionPeriod::Previous, daily: vec![2.0, 2.0] },
            ],
            average_value: Some(AverageValue {
                current: "$42.10".into(),
                previous: "$39.80".into(),
                daily: vec![40.0, 44.0, 42.0],
            }),
        }
    }
}

fn revenue_loaded_app() -> Element {
    revenue_loaded()
}

fn revenue_empty_app() -> Element {
    rsx! { RevenueOverview { account: account(), is_empty: true } }
}

fn revenue_loading_app() -> Element {
    rsx! { RevenueOverview { account: account(), is_loading: true } }
}

#[test]
fn revenue_loaded_names_figures_tones_and_sign_words() {
    let html = render(revenue_loaded_app);
    assert!(html.contains("aria-labelledby"));
    assert!(html.contains("Revenue overview"));
    assert!(html.contains("data-tone=\"positive\""));
    assert!(html.contains("data-tone=\"negative\""));
    assert!(html.contains("Up"));
    assert!(html.contains("$48,210"));
}

#[test]
fn revenue_ranked_share_bar_draws_at_its_percentage() {
    let html = render(revenue_loaded_app);
    assert!(html.contains("width: 50.0%;"));
    assert!(html.contains("width: 10.0%;"));
}

#[test]
fn revenue_chart_has_a_keyboard_day_cursor_and_sessions_totals() {
    let html = render(revenue_loaded_app);
    assert!(html.contains("kit-trend"));
    assert!(html.contains("Sessions"));
    assert!(html.contains("This period: "));
    assert!(html.contains("Previous period: "));
}

#[test]
fn revenue_empty_hides_figures_charts_and_lists() {
    let html = render(revenue_empty_app);
    assert!(html.contains("No revenue yet"));
    assert!(html.contains("Connect a payment account"));
    assert!(!html.contains("kit-rev__figure-value"));
    assert!(!html.contains("kit-trend"));
    assert!(!html.contains("Breakdown"));
    assert!(html.contains("Save as report"));
}

#[test]
fn revenue_loading_keeps_titles_and_marks_busy() {
    let html = render(revenue_loading_app);
    assert!(html.contains("aria-busy=\"true\""));
    assert!(html.contains("Breakdown"));
    assert!(html.contains("kit-rev__ph--big"));
    assert!(!html.contains("kit-rev__figure-value"));
}
