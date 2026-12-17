use crate::kit::{Item, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn QuotaUsagePanelDemo() -> Element {
    use rv2_kit::components::quota_usage_panel::{
        ActionState, CapMeter, DayPoint, PeriodChoice, QuotaUsagePanel, SpendPart,
    };
    let mut last = use_signal(String::new);
    let now = gallery_now() as i64;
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
    let daily: Vec<DayPoint> = day_values
        .iter()
        .enumerate()
        .map(|(i, day_value)| DayPoint {
            day_label: format!("{}", i + 1),
            day_value: *day_value,
        })
        .collect();
    rsx! {
        Item { slug: "quota-usage-panel", name: "QuotaUsagePanel",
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
                period_choices: vec![PeriodChoice { period_id: "cycle".into(), period_label: "Cycle to date".into() }, PeriodChoice { period_id: "previous".into(), period_label: "Previous cycle".into() }],
                shown_period: Some("cycle".to_string()),
                resets_at_ms: Some(now + 774_000_000),
                now_ms: Some(now),
                daily_trend: daily,
                on_action: move |a: ActionState| last.set(format!("action {a:?}")),
                on_period_pick: move |p: String| last.set(format!("period {p}")),
            }
            div { class: "gl-out", "data-out": "quota-usage-panel", "{last()}" }
        }
    }
}
