use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn WorkingTrailPanelDemo() -> Element {
    use rv2_kit::components::working_trail_panel::{TrailSource, TrailStep, WorkingTrailPanel};
    let mut last = use_signal(String::new);
    let mut run = use_signal(|| 0_u32);
    let mut finish = use_signal(|| false);
    let source = |label: &str, mark: &str| TrailSource {
        source_label: label.into(),
        source_href: None,
        source_mark: Some(mark.into()),
    };
    let steps = vec![
        TrailStep::Thinking {
            text: "The question is about pricing history across the last two plan changes.".into(),
        },
        TrailStep::Search {
            query_label: "pricing page changes 2025".into(),
            sources: vec![
                source("Pricing page", "P"),
                source("Changelog", "C"),
                source("Release notes", "R"),
            ],
            hidden_source_count: 1,
        },
        TrailStep::Thinking {
            text: "Comparing the Starter and Team tiers before and after March.".into(),
        },
        TrailStep::Thinking {
            text: "Summarising both changes with dates and sources.".into(),
        },
    ];
    rsx! {
        Item { slug: "working-trail-panel", name: "WorkingTrailPanel",
            WorkingTrailPanel {
                key: "{run()}",
                trail_steps: steps.clone(),
                step_pause: 600,
                auto_finish: false,
                finish_requested: finish(),
                on_finished: move |secs: f64| last.set(format!("finished {secs:.1}s")),
            }
            div { class: "gl-row",
                button {
                    r#type: "button",
                    class: "gl-btn",
                    onclick: move |_| {
                        finish.set(true);
                    },
                    "Finish"
                }
                button {
                    r#type: "button",
                    class: "gl-btn",
                    onclick: move |_| {
                        run.set(run() + 1);
                        finish.set(false);
                        last.set("restarted".into());
                    },
                    "Restart"
                }
            }
            div { class: "gl-out", "data-out": "working-trail-panel", "{last()}" }
        }
    }
}
