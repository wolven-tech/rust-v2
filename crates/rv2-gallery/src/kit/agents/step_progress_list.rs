use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn StepProgressListDemo() -> Element {
    use rv2_kit::agents::step_progress_list::{
        AgentBadge, ItemState, ProgressItem, ProgressWording, StepProgressList, SubItem, SubState,
        ToolBadge,
    };
    let mut last = use_signal(String::new);
    let items = vec![
        ProgressItem {
            item_key: "p1".into(),
            title_text: "Read the brief".into(),
            item_state: ItemState::Finished,
            took_ms: Some(1_200),
            began_at_ms: None,
            live_note: None,
            needs_approval: false,
            tool_badge: Some(ToolBadge {
                display_name: "Files".into(),
                mark_source: None,
            }),
            approval_request: None,
            sub_items: vec![SubItem {
                sub_key: "s1".into(),
                text: "Open brief.md".into(),
                sub_state: Some(SubState::Finished),
                fact_text: Some("3 sections".into()),
            }],
        },
        ProgressItem {
            item_key: "p2".into(),
            title_text: "Send the email to legal".into(),
            item_state: ItemState::AwaitingApproval,
            took_ms: None,
            began_at_ms: None,
            live_note: Some("Waiting for you".into()),
            needs_approval: true,
            tool_badge: Some(ToolBadge {
                display_name: "Mail".into(),
                mark_source: None,
            }),
            approval_request: Some("Send to legal@example.com?".into()),
            sub_items: vec![],
        },
        ProgressItem {
            item_key: "p3".into(),
            title_text: "Update the tracker".into(),
            item_state: ItemState::Queued,
            took_ms: None,
            began_at_ms: None,
            live_note: None,
            needs_approval: false,
            tool_badge: None,
            approval_request: None,
            sub_items: vec![],
        },
        ProgressItem {
            item_key: "p4".into(),
            title_text: "Draft the summary".into(),
            item_state: ItemState::InProgress,
            took_ms: None,
            began_at_ms: Some(NOW_MS - 20_000),
            live_note: None,
            needs_approval: false,
            tool_badge: Some(ToolBadge {
                display_name: "Files".into(),
                mark_source: None,
            }),
            approval_request: None,
            sub_items: vec![
                SubItem {
                    sub_key: "p4a".into(),
                    text: "Load the three outlines".into(),
                    sub_state: Some(SubState::Finished),
                    fact_text: Some("3 files".into()),
                },
                SubItem {
                    sub_key: "p4b".into(),
                    text: "Merge the shared sections".into(),
                    sub_state: Some(SubState::InProgress),
                    fact_text: Some("2 of 4".into()),
                },
                SubItem {
                    sub_key: "p4c".into(),
                    text: "Tighten the opening paragraph".into(),
                    sub_state: Some(SubState::Queued),
                    fact_text: None,
                },
            ],
        },
        ProgressItem {
            item_key: "p5".into(),
            title_text: "Pick the release date".into(),
            item_state: ItemState::AwaitingPerson,
            took_ms: None,
            began_at_ms: None,
            live_note: Some("Which date?".into()),
            needs_approval: false,
            tool_badge: None,
            approval_request: None,
            sub_items: vec![],
        },
        ProgressItem {
            item_key: "p6".into(),
            title_text: "Upload the press kit".into(),
            item_state: ItemState::Errored,
            took_ms: Some(8_400),
            began_at_ms: None,
            live_note: None,
            needs_approval: false,
            tool_badge: Some(ToolBadge {
                display_name: "Files".into(),
                mark_source: None,
            }),
            approval_request: None,
            sub_items: vec![],
        },
    ];
    rsx! {
        Item { slug: "step-progress-list", name: "StepProgressList",
            StepProgressList {
                list_heading: Some("Steps".to_string()),
                agent_badge: Some(AgentBadge { display_name: "Planner".into(), mark_source: None }),
                progress_items: items,
                clock_ms: Some(gallery_now()),
                wording: ProgressWording::default(),
                on_confirm: move |p: ProgressItem| last.set(format!("confirm {}", p.item_key)),
                on_refuse: move |p: ProgressItem| last.set(format!("refuse {}", p.item_key)),
            }
            div { class: "gl-out", "data-out": "step-progress-list", "{last()}" }
        }
    }
}
