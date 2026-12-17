use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn PeriodPickerDemo() -> Element {
    use rv2_affect::date_picker::Day;
    use rv2_kit::components::period_picker::{
        ComparisonMode, DateRange, PeriodPicker, resolve_builtin,
    };
    let mut last = use_signal(String::new);
    let day = |d: u8| Day {
        year: 2026,
        month: 11,
        day: d,
    };
    rsx! {
        Item { slug: "period-picker", name: "PeriodPicker",
            div { class: "gl-out", "data-out": "period-picker", "{last()}" }
            div { class: "gl-open-demo", style: "min-height: 560px;",
                PeriodPicker {
                    selected_range: Some(resolve_builtin("last_30", day(21))),
                    anchor_today: Some(day(21)),
                    starting_comparison: ComparisonMode::PreviousPeriod,
                    on_apply: move |(r, cmp, mode): (DateRange, Option<DateRange>, ComparisonMode)| {
                        last.set(format!("apply {}-{} vs {} {mode:?}", r.from.day, r.to.day, cmp.is_some()));
                    },
                    start_expanded: true,
                }
            }
        }
    }
}
