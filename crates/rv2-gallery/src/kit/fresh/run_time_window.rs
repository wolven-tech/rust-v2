use dioxus::prelude::*;
use rv2_kit::components::run_time_window::{RunTimeWindow, WindowAgent};

use crate::kit::Item;

/// Minutes from midnight of the gallery's present moment: 09:20.
const NOW_MIN: f64 = 560.0;

#[component]
pub fn RunTimeWindowDemo() -> Element {
    let mut window = use_signal(|| (540.0_f64, 600.0_f64));
    let mut last = use_signal(String::new);
    let (start, end) = window();
    let agent = WindowAgent {
        id: "exporter".into(),
        name: "Exporter".into(),
    };
    rsx! {
        Item { slug: "run-time-window", name: "RunTimeWindow",
            RunTimeWindow {
                range: [480.0, 720.0],
                start,
                end,
                now: Some(NOW_MIN),
                step: 5.0,
                agent: Some(agent),
                label: "Export run",
                title: "Weekly export",
                action_label: "Details",
                on_action: move |_: ()| last.set("details opened".into()),
                on_change: move |(new_start, new_end): (f64, f64)| {
                    window.set((new_start, new_end));
                    last.set(format!("window {new_start:.0} to {new_end:.0}"));
                },
            }
            div { class: "gl-out", "data-out": "run-time-window", "{last()}" }
        }
    }
}
