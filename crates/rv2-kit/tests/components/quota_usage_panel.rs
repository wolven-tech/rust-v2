//! Chart lane tests: pure chart maths and SSR renders of each chart component.

use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::quota_usage_panel::{
    ActionState, CapMeter, DayPoint, QuotaUsagePanel, SpendPart, cap_ratio, countdown_text,
    date_label, meter_state,
};

#[test]
fn quota_state_and_cap_ratio() {
    assert_eq!(meter_state(3015.0, 5000.0, 0.85), ActionState::Ok);
    assert_eq!(meter_state(4300.0, 5000.0, 0.85), ActionState::Warn);
    assert_eq!(meter_state(5000.0, 5000.0, 0.85), ActionState::Limit);
    assert_eq!(cap_ratio(3.0, None), None);
    assert_eq!(cap_ratio(3.0, Some(4.0)), Some(0.75));
}

#[test]
fn quota_countdown_and_date() {
    assert_eq!(countdown_text(3 * 86_400_000 + 4 * 3_600_000), "3d 4h");
    assert_eq!(countdown_text(5 * 3_600_000 + 12 * 60_000), "5h 12m");
    assert_eq!(countdown_text(42 * 60_000), "42m");
    assert_eq!(countdown_text(0), "now");
    assert_eq!(date_label(0), "Jan 1");
    // Day 11017 since the epoch is 2000-03-01.
    assert_eq!(date_label(11_017 * 86_400_000), "Mar 1");
}

fn quota_app() -> Element {
    rsx! {
        QuotaUsagePanel {
            plan_total: 5000.0,
            spend_breakdown: vec![
                SpendPart { spend_label: "Search".into(), spend_value: 2015.0, spend_emphasis: None },
                SpendPart { spend_label: "Code".into(), spend_value: 1000.0, spend_emphasis: None },
            ],
            cap_list: vec![CapMeter { cap_label: "Seats".into(), cap_used: 3.0, cap_total: None, unit: None, decimals: None }],
            daily_trend: vec![DayPoint { day_label: "Mon".into(), day_value: None }],
        }
    }
}

#[test]
fn quota_meter_reads_consumed_of_total_and_open_cap() {
    let html = render(quota_app);
    assert!(html.contains("3,015 of 5,000 credits"));
    assert!(html.contains("Open-ended"));
    assert!(html.contains("data-stub=\"true\""));
}

fn quota_rest_app() -> Element {
    use rv2_kit::components::quota_usage_panel::PeriodChoice;
    let day_values: [Option<f64>; 14] = [
        Some(18.0),
        Some(22.0),
        Some(15.0),
        Some(27.0),
        Some(31.0),
        Some(19.0),
        Some(24.0),
        Some(33.0),
        Some(17.0),
        Some(29.0),
        Some(21.0),
        None,
        None,
        None,
    ];
    rsx! {
        QuotaUsagePanel {
            panel_heading: "Studio usage",
            plan_label: "Studio plan",
            meter_unit: "jobs",
            plan_total: 500.0,
            headroom_action: "Raise limit",
            spend_breakdown: vec![
                SpendPart { spend_label: "Batch extraction".into(), spend_value: 150.0, spend_emphasis: None },
                SpendPart { spend_label: "Live answers".into(), spend_value: 120.0, spend_emphasis: None },
                SpendPart { spend_label: "Index rebuilds".into(), spend_value: 90.0, spend_emphasis: None },
                SpendPart { spend_label: "Exports".into(), spend_value: 60.0, spend_emphasis: None },
            ],
            cap_list: vec![
                CapMeter { cap_label: "Members".into(), cap_used: 7.0, cap_total: Some(12.0), unit: None, decimals: Some(0) },
                CapMeter { cap_label: "Archive".into(), cap_used: 2.4, cap_total: Some(8.0), unit: Some("GB".into()), decimals: Some(1) },
                CapMeter { cap_label: "Shared spaces".into(), cap_used: 31.0, cap_total: None, unit: None, decimals: Some(0) },
            ],
            period_choices: vec![
                PeriodChoice { period_id: "cycle".into(), period_label: "Cycle to date".into() },
                PeriodChoice { period_id: "previous".into(), period_label: "Previous cycle".into() },
            ],
            shown_period: Some("cycle".to_string()),
            resets_at_ms: Some(774_000_000),
            now_ms: Some(0),
            daily_trend: day_values
                .iter()
                .enumerate()
                .map(|(i, day_value)| DayPoint { day_label: format!("{}", i + 1), day_value: *day_value })
                .collect(),
        }
    }
}

#[test]
fn quota_rest_reads_consumed_of_plan_with_four_category_rows() {
    let html = render(quota_rest_app);
    assert!(html.contains("420 of 500 jobs"), "{html}");
    assert_eq!(
        html.matches("class=\"kit-qup__legend-row\"").count(),
        4,
        "{html}"
    );
    let rows = [
        "Batch extraction",
        "Live answers",
        "Index rebuilds",
        "Exports",
    ];
    let positions: Vec<usize> = rows.iter().map(|r| html.find(r).expect(r)).collect();
    assert!(positions.windows(2).all(|w| w[0] < w[1]), "{html}");
    for shown in ["150 · 36%", "120 · 29%", "90 · 21%", "60 · 14%"] {
        assert!(html.contains(shown), "{html}");
    }
    assert!(html.contains("84%"), "{html}");
}

#[test]
fn quota_rest_footer_holds_two_slim_caps_and_an_open_marker() {
    let html = render(quota_rest_app);
    assert!(html.contains("kit-qup__foot"), "{html}");
    assert!(html.contains("7 of 12"), "{html}");
    assert!(html.contains("2.4 of 8 GB"), "{html}");
    assert!(html.contains("31 · Open-ended"), "{html}");
    assert_eq!(html.matches("data-open=\"true\"").count(), 1, "{html}");
    assert_eq!(
        html.matches("class=\"kit-qup__cap-track\"").count(),
        3,
        "{html}"
    );
}

#[test]
fn quota_rest_is_neutral_with_raise_limit_and_remaining_jobs() {
    let html = render(quota_rest_app);
    assert!(html.contains("Raise limit"), "{html}");
    assert!(html.contains("80 jobs left"), "{html}");
    assert!(!html.contains("Approaching the cap"), "{html}");
    assert!(!html.contains("Cap reached"), "{html}");
    assert!(html.contains("Refreshes in 8d 23h"), "{html}");
}

#[test]
fn quota_rest_daily_strip_has_fourteen_cells_with_three_stubs() {
    let html = render(quota_rest_app);
    assert_eq!(html.matches("class=\"kit-qup__day\"").count(), 14, "{html}");
    assert_eq!(html.matches("data-stub=\"true\"").count(), 3, "{html}");
}

#[test]
fn quota_rest_period_switch_selects_cycle_to_date_only() {
    let html = render(quota_rest_app);
    assert_eq!(html.matches("aria-checked=\"true\"").count(), 1, "{html}");
    assert!(html.contains("Previous cycle"), "{html}");
}

#[test]
fn quota_rest_categories_take_distinct_series_tones() {
    let html = render(quota_rest_app);
    for tone in ["ink", "ok", "fault", "muted"] {
        assert!(html.contains(&format!("data-tone=\"{tone}\"")), "{html}");
    }
}
