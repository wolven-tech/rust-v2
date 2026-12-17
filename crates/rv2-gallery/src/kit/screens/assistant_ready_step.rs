use crate::kit::Item;
use crate::kit::screens::{domains, frame};
use dioxus::prelude::*;
use rv2_kit::screens::assistant_ready_step::AssistantReadyStep;

#[component]
pub fn ReadyDemo() -> Element {
    let mut no_handover = use_signal(|| false);
    let mut last = use_signal(|| "no action yet".to_string());
    let no_handover_on = no_handover();
    let handover_on = !no_handover_on;
    let handover_to = if no_handover_on {
        String::new()
    } else {
        "support@harbor-lane.com".to_string()
    };
    rsx! {
        Item { slug: "assistant-ready-step", name: "AssistantReadyStep",
            div { style: "display: flex; gap: 8px; align-items: center; flex-wrap: wrap; margin-bottom: 8px;",
                button { r#type: "button", "aria-pressed": "{handover_on}", onclick: move |_| no_handover.set(false), "Hands over" }
                button { r#type: "button", "aria-pressed": "{no_handover_on}", onclick: move |_| no_handover.set(true), "Nobody takes over" }
                div { class: "gl-out", "data-out": "assistant-ready-step", "{last}" }
            }
            {frame(760, rsx! {
                AssistantReadyStep {
                    source_domains: domains(&["harbor-lane.com", "docs.harbor-lane.com"]),
                    brand: "Harbor lane",
                    aliases: domains(&["HL"]),
                    assistant_name: "Harbor lane Assistant",
                    handover_to,
                    on_finish: move |_| last.set("open dashboard".to_string()),
                    on_edit: move |step: u8| last.set(format!("edit step {step}")),
                    on_back: move |_| last.set("back".to_string()),
                    account_email: "ana@harbor-lane.com",
                }
            })}
        }
    }
}
