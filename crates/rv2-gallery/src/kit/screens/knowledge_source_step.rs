use crate::kit::Item;
use crate::kit::screens::{domains, frame};
use dioxus::prelude::*;
use rv2_kit::screens::knowledge_source_step::KnowledgeSourceStep;

#[component]
pub fn KnowledgeDemo() -> Element {
    let mut last = use_signal(|| "no action yet".to_string());
    rsx! {
        Item { slug: "knowledge-source-step", name: "KnowledgeSourceStep",
            div { class: "gl-out", "data-out": "knowledge-source-step", "{last}" }
            {frame(760, rsx! {
                KnowledgeSourceStep {
                    default_domains: domains(&["harbor-lane.com"]),
                    on_continue: move |list: Vec<String>| last.set(format!("continue {}", list.join(", "))),
                    on_logout: move |_| last.set("log out".to_string()),
                    account_email: "ana@harbor-lane.com",
                    auto_focus: true,
                }
            })}
        }
    }
}
