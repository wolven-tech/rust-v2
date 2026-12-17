use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn TrustLevelSelectorDemo() -> Element {
    use rv2_kit::components::trust_level_selector::{Capability, RiskClass, TrustLevelSelector};
    let mut last = use_signal(String::new);
    let mut level = use_signal(|| Some(1u8));
    let cap = |id: &str, name: &str, risk: RiskClass| Capability {
        id: id.into(),
        capability_name: name.into(),
        capability_note: None,
        risk_class: risk,
        capability_mark: name.chars().next().map(|c| c.to_string()),
    };
    rsx! {
        Item { slug: "trust-level-selector", name: "TrustLevelSelector",
            TrustLevelSelector {
                capabilities: vec![
                    cap("read", "Read files", RiskClass::Routine),
                    cap("search", "Search the web", RiskClass::Routine),
                    cap("draft", "Draft replies", RiskClass::Routine),
                    cap("send", "Send email", RiskClass::Sensitive),
                    cap("spend", "Spend credits", RiskClass::Sensitive),
                    cap("delete", "Delete data", RiskClass::Irreversible),
                ],
                policy_level: level(),
                on_policy_change: move |l: u8| {
                    last.set(format!("level {l}"));
                    level.set(Some(l));
                },
                on_always_ask_change: move |ids: Vec<String>| last.set(format!("always ask {}", ids.len())),
            }
            div { class: "gl-out", "data-out": "trust-level-selector", "{last()}" }
        }
    }
}
