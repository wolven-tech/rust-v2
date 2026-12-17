use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn BatonPassLogDemo() -> Element {
    use rv2_kit::agents::baton_pass_log::{
        Assignment, BatonPassLog, BatonStage, EntryType, PayloadItem, RelayAgent, Transfer,
    };
    let mut last = use_signal(String::new);
    let agents = vec![
        RelayAgent {
            id: "a1".into(),
            name: "Intake".into(),
            model_label: Some("model A".into()),
            role_text: Some("Logs the brief".into()),
        },
        RelayAgent {
            id: "a2".into(),
            name: "Drafter".into(),
            model_label: None,
            role_text: Some("Writes the first draft".into()),
        },
        RelayAgent {
            id: "a3".into(),
            name: "Checker".into(),
            model_label: Some("model B".into()),
            role_text: Some("Verifies claims".into()),
        },
    ];
    let assignments = vec![
        Assignment {
            id: "as1".into(),
            caption: "Interview notes".into(),
            stage: BatonStage::Done,
            holder_id: None,
            memo: None,
        },
        Assignment {
            id: "as2".into(),
            caption: "Q3 draft".into(),
            stage: BatonStage::Working,
            holder_id: Some("a2".into()),
            memo: Some("Use the 2024 numbers".into()),
        },
        Assignment {
            id: "as3".into(),
            caption: "Customer quotes".into(),
            stage: BatonStage::Todo,
            holder_id: Some("a3".into()),
            memo: None,
        },
        Assignment {
            id: "as4".into(),
            caption: "Q3 summary".into(),
            stage: BatonStage::Warning,
            holder_id: Some("a3".into()),
            memo: None,
        },
        Assignment {
            id: "as5".into(),
            caption: "Launch notes".into(),
            stage: BatonStage::Todo,
            holder_id: None,
            memo: None,
        },
        Assignment {
            id: "as6".into(),
            caption: "Press copy".into(),
            stage: BatonStage::Todo,
            holder_id: None,
            memo: Some("Hold until sources are in".into()),
        },
    ];
    let item = |id: &str, text: &str, kind: EntryType, dropped: Option<&str>| PayloadItem {
        id: id.into(),
        text: text.into(),
        entry_type: Some(kind),
        dropped: dropped.is_some(),
        drop_reason: dropped.map(Into::into),
    };
    let transfers = vec![
        Transfer {
            id: "t1".into(),
            from_agent_id: "a1".into(),
            to_agent_id: "a2".into(),
            task_ref: "Interview notes".into(),
            payload: vec![
                item("p1", "Interview transcript", EntryType::Source, None),
                item("p2", "Pricing quote", EntryType::Fact, None),
            ],
        },
        Transfer {
            id: "t2".into(),
            from_agent_id: "a1".into(),
            to_agent_id: "a2".into(),
            task_ref: "Q3 draft".into(),
            payload: vec![
                item("p3", "Opening paragraph", EntryType::Fact, None),
                item("p4", "Quote from 2019 report", EntryType::Source, None),
                item("p5", "Pricing table", EntryType::Source, None),
            ],
        },
        Transfer {
            id: "t3".into(),
            from_agent_id: "a2".into(),
            to_agent_id: "a3".into(),
            task_ref: "Customer quotes".into(),
            payload: vec![
                item("p6", "Three customer quotes", EntryType::Source, None),
                item("p7", "Churn figure", EntryType::Fact, None),
                item(
                    "p8",
                    "Stale churn note",
                    EntryType::Fact,
                    Some("Superseded by 2024 data"),
                ),
            ],
        },
        Transfer {
            id: "t4".into(),
            from_agent_id: "a2".into(),
            to_agent_id: "a3".into(),
            task_ref: "Q3 summary".into(),
            payload: vec![
                item("p9", "Headline figures", EntryType::Fact, None),
                item("p10", "Chart captions", EntryType::Note, None),
            ],
        },
    ];
    let mut assignment_state = use_signal(|| assignments);
    rsx! {
        Item { slug: "baton-pass-log", name: "BatonPassLog",
            BatonPassLog {
                relay_agents: agents,
                assignments: assignment_state(),
                transfers,
                on_hand_over: move |(a, r): (Assignment, RelayAgent)| {
                    last.set(format!("hand over {} to {}", a.id, r.name));
                    assignment_state.with_mut(|list| {
                        for item in list.iter_mut().filter(|item| item.id == a.id) {
                            item.holder_id = Some(r.id.clone());
                        }
                    });
                },
                on_reinstate: move |(t, p): (Transfer, PayloadItem)| last.set(format!("reinstate {} {}", t.id, p.id)),
            }
            div { class: "gl-out", "data-out": "baton-pass-log", "{last()}" }
        }
    }
}
