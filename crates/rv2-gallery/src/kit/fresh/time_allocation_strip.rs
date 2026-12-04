use dioxus::prelude::*;

use crate::kit::Item;

#[component]
pub fn TimeAllocationStripDemo() -> Element {
    use rv2_kit::agents::time_allocation_strip::{TimeAllocationStrip, TimeSlice};
    use rv2_kit::components::series_trend_chart::SeriesTone;

    const MINUTE_MS: f64 = 60_000.0;
    const HOUR_MS: f64 = 60.0 * MINUTE_MS;

    let mut opened = use_signal(|| 0_u32);
    let mut working_ms = use_signal(|| 25.0 * HOUR_MS + 10.0 * MINUTE_MS);
    use_hook(move || {
        spawn(async move {
            loop {
                let _ = document::eval(
                    "await new Promise((resolve) => setTimeout(resolve, 2000)); return true;",
                )
                .await;
                working_ms.with_mut(|ms| *ms += MINUTE_MS);
            }
        });
    });

    rsx! {
        Item { slug: "time-allocation-strip", name: "TimeAllocationStrip",
            TimeAllocationStrip {
                title: "Support agent, this week",
                is_live: true,
                action_label: "Open",
                on_action: move |_| opened.with_mut(|n| *n += 1),
                slices: vec![
                    TimeSlice { id: "working".into(), label: "Working".into(), ms: Some(working_ms()), color: None },
                    TimeSlice { id: "tools".into(), label: "Tool calls".into(), ms: Some(6.5 * HOUR_MS), color: None },
                    TimeSlice { id: "waiting".into(), label: "Waiting on you".into(), ms: Some(10.0 * HOUR_MS + 40.0 * MINUTE_MS), color: None },
                    TimeSlice { id: "idle".into(), label: "Idle".into(), ms: Some(3.0 * HOUR_MS + 40.0 * MINUTE_MS), color: Some(SeriesTone::Muted) },
                ],
            }
            div { class: "gl-out", "data-out": "time-allocation-strip", "Opened {opened()} times" }
        }
    }
}
