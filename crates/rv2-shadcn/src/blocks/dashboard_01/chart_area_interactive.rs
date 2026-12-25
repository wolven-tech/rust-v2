//! The visitors chart of shadcn's `dashboard-01` block.

use dioxus::prelude::*;

use super::data::VISITORS;
use crate::components::calendar::Date;
use crate::components::card::{
    Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle,
};
use crate::components::chart::{
    AreaChart, ChartContainer, ChartRow, ChartSeries, ChartTooltip, ChartTooltipContent,
};
use crate::components::select::{
    Select, SelectContent, SelectItem, SelectSize, SelectTrigger, SelectValue,
};
use crate::components::sidebar::use_is_mobile;
use crate::components::toggle_group::{ToggleGroup, ToggleGroupItem, ToggleVariant};

/// The visitors within `range` days of `reference`, as chart rows labelled
/// every `label_every` points.
pub fn visitors(range: i64, reference: Date, label_every: usize) -> Vec<ChartRow> {
    let start = reference.add_days(-range);
    VISITORS
        .iter()
        .filter(|(date, _, _)| Date::parse(date).is_some_and(|day| day >= start))
        .enumerate()
        .map(|(at, (date, desktop, mobile))| ChartRow {
            label: if at % label_every.max(1) == 0 {
                date[5..].to_string()
            } else {
                String::new()
            },
            values: vec![("desktop".into(), *desktop), ("mobile".into(), *mobile)],
        })
        .collect()
}

fn days(range: &str) -> i64 {
    match range {
        "30d" => 30,
        "7d" => 7,
        _ => 90,
    }
}

/// Total visitors by device over 7, 30 or 90 days, picked with a toggle
/// group (a select on narrow cards).
#[component]
pub fn ChartAreaInteractive() -> Element {
    let is_mobile = use_is_mobile();
    let mut range = use_signal(|| {
        if is_mobile() {
            "7d".to_string()
        } else {
            "90d".to_string()
        }
    });
    let reference = Date {
        year: 2024,
        month: 6,
        day: 30,
    };
    let span = days(&range());
    let rows = visitors(
        span,
        reference,
        if span > 30 {
            15
        } else if span > 7 {
            5
        } else {
            1
        },
    );
    let config = vec![
        ChartSeries::new("desktop", "Desktop", "var(--sh-color-primary)"),
        ChartSeries::new("mobile", "Mobile", "var(--sh-color-primary)"),
    ];
    rsx! {
        Card { class: "sh:@container/card",
            CardHeader {
                CardTitle { "Total Visitors" }
                CardDescription {
                    span { class: "sh:hidden sh:@[540px]/card:block", "Total for the last 3 months" }
                    span { class: "sh:@[540px]/card:hidden", "Last 3 months" }
                }
                CardAction {
                    ToggleGroup {
                        value: Some(vec![range()]),
                        on_value_change: move |next: Vec<String>| {
                            if let Some(value) = next.first() {
                                range.set(value.clone());
                            }
                        },
                        variant: ToggleVariant::Outline,
                        class: "sh:hidden sh:*:data-[slot=toggle-group-item]:px-4! sh:@[767px]/card:flex",
                        ToggleGroupItem { value: "90d", "Last 3 months" }
                        ToggleGroupItem { value: "30d", "Last 30 days" }
                        ToggleGroupItem { value: "7d", "Last 7 days" }
                    }
                    Select { value: Some(range()), on_value_change: move |value| range.set(value),
                        SelectTrigger { size: SelectSize::Sm, aria_label: "Select a value", class: "sh:flex sh:w-40 sh:**:data-[slot=select-value]:block sh:**:data-[slot=select-value]:truncate sh:@[767px]/card:hidden",
                            SelectValue { placeholder: "Last 3 months" }
                        }
                        SelectContent { class: "sh:rounded-xl",
                            SelectItem { value: "90d", text_value: "Last 3 months", class: "sh:rounded-lg", "Last 3 months" }
                            SelectItem { value: "30d", text_value: "Last 30 days", class: "sh:rounded-lg", "Last 30 days" }
                            SelectItem { value: "7d", text_value: "Last 7 days", class: "sh:rounded-lg", "Last 7 days" }
                        }
                    }
                }
            }
            CardContent { class: "sh:px-2 sh:pt-4 sh:sm:px-6 sh:sm:pt-6",
                ChartContainer { config, class: "sh:aspect-auto sh:h-[250px] sh:w-full",
                    ChartTooltip { data: rows.clone(),
                        AreaChart { data: rows, keys: vec!["mobile".into(), "desktop".into()], stacked: true }
                        ChartTooltipContent {}
                    }
                }
            }
        }
    }
}
