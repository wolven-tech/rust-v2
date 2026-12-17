use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn PartOfTotalCardDemo() -> Element {
    use rv2_kit::components::part_of_total_card::{Part, PartOfTotalCard, PeriodOption};
    use rv2_kit::components::series_trend_chart::SeriesTone;
    let mut last = use_signal(String::new);
    let mut period = use_signal(|| Some("month".to_string()));
    let part = |key: &str, name: &str, amount: f64, tone: SeriesTone| Part {
        part_key: Some(key.into()),
        part_name: name.into(),
        part_amount: amount,
        part_color: Some(tone),
    };
    rsx! {
        Item { slug: "part-of-total-card", name: "PartOfTotalCard",
            PartOfTotalCard {
                part_entries: vec![part("api", "API", 4_200.0, SeriesTone::Ink), part("seats", "Seats", 1_800.0, SeriesTone::Ok), part("storage", "Storage", 600.0, SeriesTone::Warn), part("support", "Support", 340.0, SeriesTone::Fault)],
                card_title: "Spend by line",
                period_options: vec![PeriodOption { period_key: "month".into(), period_name: "This month".into() }, PeriodOption { period_key: "quarter".into(), period_name: "This quarter".into() }],
                active_period: period(),
                on_period_change: move |k: String| {
                    last.set(format!("period {k}"));
                    period.set(Some(k));
                },
                change_pct: Some(6.4),
            }
            div { class: "gl-out", "data-out": "part-of-total-card", "{last()}" }
        }
    }
}
