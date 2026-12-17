use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::daily_usage_bars::{
    DailyUsageBars, DayValue, Figure, bar_fraction, has_usage, live_text, palette_tone,
};
use rv2_kit::components::series_trend_chart::SeriesTone;

fn usage_app() -> Element {
    rsx! {
        DailyUsageBars {
            chart_heading: "API calls",
            day_values: (1..=21)
                .map(|d| DayValue { day_label: format!("Sep {d}"), day_value: if d == 5 { None } else { Some(d as f64 * 10.0) } })
                .collect::<Vec<_>>(),
            total_figures: vec![Figure { figure_label: "Total".into(), figure_value: 1284.0 }],
            is_today_live: true,
        }
    }
}

#[test]
fn daily_usage_draws_one_bar_per_day_and_the_live_badge() {
    let html = render(usage_app);
    assert_eq!(html.matches("class=\"kit-usage__bar").count(), 21);
    assert!(html.contains("Real-time"));
    assert!(html.contains("kit-usage__bar--live"));
    assert!(html.contains("1,284"));
}

fn usage_empty_app() -> Element {
    rsx! { DailyUsageBars { chart_heading: "Empty", day_values: vec![DayValue { day_label: "a".into(), day_value: None }], total_figures: vec![] } }
}

#[test]
fn daily_usage_empty_shows_message_and_no_bars() {
    let html = render(usage_empty_app);
    assert!(html.contains("No usage yet"));
    assert!(!html.contains("kit-usage__bar"));
}

#[test]
fn daily_usage_empty_renders_no_axis_and_no_day_labels() {
    let html = render(usage_empty_app);
    assert!(!html.contains("kit-usage__tick"));
    assert!(!html.contains("kit-usage__date"));
}

fn usage_titled_app() -> Element {
    rsx! {
        DailyUsageBars {
            chart_heading: "API calls",
            day_values: (1..=21)
                .map(|d| DayValue { day_label: format!("Sep {d}"), day_value: Some(d as f64 * 10.0) })
                .collect::<Vec<_>>(),
            total_figures: vec![
                Figure { figure_label: "Total".into(), figure_value: 1284.0 },
                Figure { figure_label: "Average".into(), figure_value: 61.0 },
            ],
            period_text: "Sep 1 – Sep 21",
            is_today_live: true,
            live_badge_text: "Live",
        }
    }
}

#[test]
fn daily_usage_title_row_holds_heading_badge_and_period_above_the_totals() {
    let html = render(usage_titled_app);
    let heading = html.find("API calls").expect("heading");
    let badge = html.find("Live</span>").expect("badge");
    let period = html.find("Sep 1 – Sep 21").expect("period");
    let totals = html.find("kit-usage__totals").expect("totals");
    assert!(heading < badge && badge < period && period < totals);
}

#[test]
fn daily_usage_labels_only_the_first_middle_and_last_of_21_days() {
    let html = render(usage_titled_app);
    assert_eq!(
        html.matches("class=\"kit-usage__date kit-usage__date--")
            .count(),
        3
    );
    assert!(html.contains(">Sep 1<"));
    assert!(html.contains(">Sep 11<"));
    assert!(html.contains(">Today<"));
    assert!(!html.contains(">Sep 21<"));
    assert!(!html.contains(">Sep 2<"));
}

#[test]
fn daily_usage_live_bar_is_the_last_bar_and_it_is_marked_live() {
    let html = render(usage_titled_app);
    assert_eq!(html.matches("kit-usage__bar--live").count(), 1);
    let last_bar = html.rfind("class=\"kit-usage__bar").expect("bars");
    let live = html.find("kit-usage__bar--live").expect("live bar");
    assert_eq!(live - last_bar, "class=\"kit-usage__bar ".len());
}

#[test]
fn daily_usage_at_rest_has_no_tag_open() {
    let html = render(usage_titled_app);
    assert!(!html.contains("kit-usage__tag"));
}

#[test]
fn daily_usage_helpers_handle_invalid_days_and_live_text() {
    assert_eq!(bar_fraction(Some(-1.0), 10.0), 0.0);
    assert_eq!(bar_fraction(None, 10.0), 0.0);
    assert_eq!(bar_fraction(Some(5.0), 10.0), 0.5);
    assert!(!has_usage(&[DayValue {
        day_label: "a".into(),
        day_value: Some(0.0)
    }]));
    assert_eq!(live_text(true, ""), Some("Real-time".to_string()));
    assert_eq!(live_text(false, "x"), None);
    assert_eq!(
        palette_tone(&[SeriesTone::Ink, SeriesTone::Ok], 0, 4),
        SeriesTone::Ink
    );
    assert_eq!(
        palette_tone(&[SeriesTone::Ink, SeriesTone::Ok], 3, 4),
        SeriesTone::Ok
    );
}

fn today_app() -> Element {
    rsx! {
        DailyUsageBars {
            chart_heading: "Usage",
            day_values: vec![
                DayValue { day_label: "Mon".into(), day_value: Some(3.0) },
                DayValue { day_label: "Tue".into(), day_value: Some(5.0) },
                DayValue { day_label: "Wed".into(), day_value: Some(4.0) },
            ],
            total_figures: vec![Figure { figure_label: "Total".into(), figure_value: 12.0 }],
            is_today_live: true,
        }
    }
}

#[test]
fn daily_usage_bars_label_the_live_bar_as_today_on_the_axis() {
    let html = render(today_app);
    assert!(html.contains(">Today<"), "{html}");
    assert!(!html.contains(">Wed<"), "{html}");
}
