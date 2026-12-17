use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick};
use dioxus::prelude::*;
use rv2_kit::screens::revenue_overview::{
    Account, AverageValue, BreakdownRow, ChangeSign, ChannelSeries, KeyFigure as RevenueFigure,
    RankedItem, RevenueOverview, SessionPeriod, SessionsSeries,
};

#[component]
pub fn RevenueOverviewDemo() -> Element {
    let days = |a: &[f64]| a.to_vec();
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "no action yet".to_string());
    let loading = mode() == Mode::Loading;
    let empty = mode() == Mode::Empty;
    rsx! {
        Item { slug: "revenue-overview", name: "RevenueOverview",
            ModePick { slug: "revenue-overview", mode, last: last() }
            div { style: "border: 1px solid var(--kit-rule-soft);",
                RevenueOverview {
                    account: Account { name: "Ada Lovelace".into(), avatar_url: None },
                    is_loading: loading,
                    is_empty: empty,
                    key_figures: vec![
                        RevenueFigure { item_name: "Revenue".into(), item_value: "$48,210".into(), change_text: "12.4% vs last period".into(), change_sign: ChangeSign::Up, good_when: ChangeSign::Up, trend_bars: vec![3.0, 5.0, 4.0, 8.0, 6.0] },
                        RevenueFigure { item_name: "Refund rate".into(), item_value: "2.1%".into(), change_text: "0.4 pts vs last period".into(), change_sign: ChangeSign::Up, good_when: ChangeSign::Down, trend_bars: vec![2.0, 2.0, 3.0, 4.0] },
                        RevenueFigure { item_name: "Orders".into(), item_value: "412".into(), change_text: "3.1% vs last period".into(), change_sign: ChangeSign::Down, good_when: ChangeSign::Up, trend_bars: vec![6.0, 5.0, 5.0, 4.0] },
                        RevenueFigure { item_name: "Churn".into(), item_value: "1.8%".into(), change_text: "no change".into(), change_sign: ChangeSign::Flat, good_when: ChangeSign::Down, trend_bars: vec![2.0, 2.0, 2.0] },
                    ],
                    day_labels: vec!["Mon".into(), "Tue".into(), "Wed".into(), "Thu".into(), "Fri".into(), "Sat".into(), "Sun".into()],
                    channel_series: vec![
                        ChannelSeries { name: "Web".into(), daily: days(&[6200.0, 6900.0, 7100.0, 6800.0, 7400.0, 8100.0, 7700.0]) },
                        ChannelSeries { name: "Partners".into(), daily: days(&[2100.0, 2400.0, 1900.0, 2600.0, 2800.0, 3100.0, 2950.0]) },
                    ],
                    chart_total: "$48,210",
                    chart_change_text: "12.4%",
                    chart_change_sign: ChangeSign::Up,
                    breakdown_rows: vec![
                        BreakdownRow { item_name: "Subscriptions".into(), item_value: "$31,000".into(), trend_points: vec![1.0, 2.0, 2.0, 3.0], trend_direction: ChangeSign::Up },
                        BreakdownRow { item_name: "One-time".into(), item_value: "$9,800".into(), trend_points: vec![3.0, 2.0, 2.0, 1.0], trend_direction: ChangeSign::Down },
                        BreakdownRow { item_name: "Add-ons".into(), item_value: "$7,410".into(), trend_points: vec![2.0, 2.0, 2.0, 2.0], trend_direction: ChangeSign::Flat },
                    ],
                    ranked_items: vec![
                        RankedItem { item_name: "Pro plan".into(), item_value: "$20,000".into(), share_pct: 100.0 },
                        RankedItem { item_name: "Team add-on".into(), item_value: "$9,000".into(), share_pct: 45.0 },
                        RankedItem { item_name: "Support pack".into(), item_value: "$3,500".into(), share_pct: 17.5 },
                    ],
                    sessions_series: vec![
                        SessionsSeries { item_name: SessionPeriod::This, daily: vec![310.0, 342.0, 330.0, 360.0, 390.0, 401.0, 388.0] },
                        SessionsSeries { item_name: SessionPeriod::Previous, daily: vec![280.0, 300.0, 296.0, 310.0, 322.0, 340.0, 333.0] },
                    ],
                    average_value: Some(AverageValue { current: "$42.10".into(), previous: "$39.80".into(), daily: vec![40.0, 44.0, 42.0, 43.0, 41.0, 45.0, 42.0] }),
                    period_label: "Last 7 days",
                    on_connect: move |_| last.set("connect payment account".into()),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                    on_export: move |_| last.set("export".into()),
                    on_save_report: move |_| last.set("save as report".into()),
                    on_period_change: move |period: String| last.set(format!("period {period}")),
                }
            }
        }
    }
}
