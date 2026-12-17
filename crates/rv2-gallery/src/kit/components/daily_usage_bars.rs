use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn DailyUsageBarsDemo() -> Element {
    use rv2_kit::components::daily_usage_bars::{DailyUsageBars, DayValue, Figure};
    let days: Vec<DayValue> = (1..=21)
        .map(|d: u32| DayValue {
            day_label: format!("Nov {d}"),
            day_value: Some((d * 37 % 90 + 10) as f64),
        })
        .collect();
    let total: f64 = days.iter().filter_map(|d| d.day_value).sum();
    let average = total / days.len() as f64;
    rsx! {
        Item { slug: "daily-usage-bars", name: "DailyUsageBars",
            DailyUsageBars {
                chart_heading: "Daily usage",
                day_values: days,
                total_figures: vec![Figure { figure_label: "Total".into(), figure_value: total }, Figure { figure_label: "Average".into(), figure_value: average }],
                period_text: "Nov 1 – Nov 21",
                is_today_live: true,
            }
        }
    }
}
