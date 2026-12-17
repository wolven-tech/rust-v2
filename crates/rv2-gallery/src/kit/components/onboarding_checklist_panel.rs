use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn OnboardingChecklistPanelDemo() -> Element {
    use rv2_kit::components::onboarding_checklist_panel::{
        CheckGroup, CheckItem, OnboardingChecklistPanel,
    };
    let mut last = use_signal(String::new);
    let item = |id: &str, text: &str, done: bool, locked: bool| CheckItem {
        item_id: id.into(),
        item_text: text.into(),
        is_done: done,
        is_locked: locked,
    };
    let groups = vec![
        CheckGroup {
            group_id: "setup".into(),
            group_title: "Set up".into(),
            task_list: vec![
                item("a", "Connect a model", true, false),
                item("b", "Invite a teammate", true, false),
                item("c", "Import the first document set", false, false),
            ],
        },
        CheckGroup {
            group_id: "safety".into(),
            group_title: "Safety".into(),
            task_list: vec![
                item("d", "Review permissions", false, true),
                item("e", "Set a spend limit", false, false),
            ],
        },
        CheckGroup {
            group_id: "team".into(),
            group_title: "Team".into(),
            task_list: vec![item("f", "Name the workspace owner", true, false)],
        },
    ];
    rsx! {
        Item { slug: "onboarding-checklist-panel", name: "OnboardingChecklistPanel",
            OnboardingChecklistPanel {
                group_list: groups,
                on_change: move |ids: Vec<String>| last.set(format!("checked {}", ids.join(","))),
                on_edit: move |_| last.set("edit".into()),
                on_dismiss: move |_| last.set("dismiss".into()),
            }
            div { class: "gl-out", "data-out": "onboarding-checklist-panel", "{last()}" }
        }
    }
}
