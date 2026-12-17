use crate::kit::{Item, NOW_MS};
use dioxus::prelude::*;

#[component]
pub fn AccessGrantPromptDemo() -> Element {
    use rv2_kit::components::access_grant_prompt::{
        AccessGrantPrompt, Decision, ImpactItem, Requester, RiskLevel,
    };
    let mut last = use_signal(String::new);
    rsx! {
        Item { slug: "access-grant-prompt", name: "AccessGrantPrompt",
            AccessGrantPrompt {
                requester: Requester { name: "Research agent".into(), model_name: Some("Long-context model".into()), avatar: None },
                requested_action: "read files in ~/Projects/notes",
                target_label: Some("~/Projects/notes".to_string()),
                target_mark: Some("N".to_string()),
                risk_level: RiskLevel::Risky,
                agent_rationale: Some("The weekly summary needs the meeting notes from the last two weeks and the people list for attendee names.".to_string()),
                impact_items: vec![
                    ImpactItem { item_id: "1".into(), item_label: "2024-meetings.md".into(), item_meta: Some("12 KB".into()), item_mark: None },
                    ImpactItem { item_id: "2".into(), item_label: "roadmap.md".into(), item_meta: Some("4 KB".into()), item_mark: None },
                    ImpactItem { item_id: "3".into(), item_label: "people.csv".into(), item_meta: Some("38 KB".into()), item_mark: None },
                    ImpactItem { item_id: "4".into(), item_label: "drafts/".into(), item_meta: Some("9 files".into()), item_mark: None },
                    ImpactItem { item_id: "5".into(), item_label: "archive/2023/".into(), item_meta: Some("214 files".into()), item_mark: None },
                ],
                current_time: NOW_MS as i64 / 1000,
                on_decision_change: move |d: Option<Decision>| {
                    last.set(match d {
                        Some(d) => format!("allowed={} window={:?}", d.allowed, d.window),
                        None => "cleared".to_string(),
                    })
                },
            }
            div { class: "gl-out", "data-out": "access-grant-prompt", "{last()}" }
        }
    }
}
