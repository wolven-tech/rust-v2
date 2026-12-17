use crate::kit::Item;
use crate::kit::screens::{domains, frame};
use dioxus::prelude::*;
use rv2_kit::screens::assistant_naming_step::AssistantNamingStep;

#[component]
pub fn NamingDemo() -> Element {
    let mut known = use_signal(|| true);
    let mut last = use_signal(|| "no action yet".to_string());
    let known_on = known();
    let proposed_on = !known_on;
    rsx! {
        Item { slug: "assistant-naming-step", name: "AssistantNamingStep",
            div { style: "display: flex; gap: 8px; align-items: center; flex-wrap: wrap; margin-bottom: 8px;",
                button { r#type: "button", "aria-pressed": "{proposed_on}", onclick: move |_| known.set(false), "Proposed name" }
                button { r#type: "button", "aria-pressed": "{known_on}", onclick: move |_| known.set(true), "Known names" }
                div { class: "gl-out", "data-out": "assistant-naming-step", "{last}" }
            }
            {frame(700, rsx! {
                AssistantNamingStep {
                    key: "{known_on}",
                    website_domain: "northwind.com",
                    default_names: if known_on { domains(&["Northwind", "Northwind Co."]) } else { Vec::new() },
                    on_continue: move |names: Vec<String>| last.set(format!("continue {}", names.join(" | "))),
                    on_back: move |_| last.set("back".to_string()),
                    on_logout: move |_| last.set("log out".to_string()),
                    account_email: "ana@northwind.com",
                }
            })}
        }
    }
}
