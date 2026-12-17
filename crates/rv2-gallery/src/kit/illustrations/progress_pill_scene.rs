use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn PillDemo() -> Element {
    use rv2_kit::illustrations::progress_pill_scene::ProgressPillScene;
    let mut progress = use_signal(|| 0.33f64);
    rsx! {
        Item { slug: "progress-pill-scene", name: "ProgressPillScene",
            div { class: "gl-row",
                button { r#type: "button", "data-action": "advance", onclick: move |_| progress.set((progress() + 0.1).min(1.0)), "Advance 10%" }
                button { r#type: "button", "data-action": "reset", onclick: move |_| progress.set(0.0), "Reset" }
            }
            ProgressPillScene {
                title: "Q3 revenue report",
                agent_label: "Analyst",
                source_line: "24 sources read",
                progress: progress(),
            }
        }
    }
}
