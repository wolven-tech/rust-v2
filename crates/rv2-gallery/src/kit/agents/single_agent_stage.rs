use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn SingleAgentStageDemo() -> Element {
    use rv2_kit::agents::single_agent_stage::{
        DetailRow, FileItem, Requester, SingleAgentStage, ToolGrant, WorkStep, Worker, WorkerStage,
    };
    let mut last = use_signal(String::new);
    let detail = |label: &str, value: &str| DetailRow {
        field_label: label.into(),
        field_value: value.into(),
    };
    let grant =
        |key: &str, name: &str, text: &str, previous: Option<(&str, &str)>, live: Option<&str>| {
            ToolGrant {
                tool_key: key.into(),
                mark_source: None,
                display_name: name.into(),
                grant_text: text.into(),
                previous_action: previous.map(|(action, _)| action.to_string()),
                previous_when: previous.map(|(_, when)| when.to_string()),
                live_action: live.map(|l| l.to_string()),
                detail_rows: vec![detail("Scope", "Workspace")],
            }
        };
    rsx! {
        Item { slug: "single-agent-stage", name: "SingleAgentStage",
            SingleAgentStage {
                tool_grants: vec![
                    grant("search", "Search", "Read-only web search", Some(("Searched pricing", "2 min ago")), Some("Querying competitor sites")),
                    grant("mail", "Mail", "Drafts only", None, None),
                    grant("calendar", "Calendar", "Read only", Some(("Read Friday's agenda", "1 h ago")), None),
                    grant("docs", "Docs", "Comments only", Some(("Left two comments", "12 min ago")), None),
                    grant("sheets", "Sheets", "Read only", None, None),
                    grant("code", "Code", "No commits", Some(("Listed open issues", "5 min ago")), None),
                ],
                requester: Requester { display_name: "Maya".into(), message_text: "Can you tidy the onboarding copy before Friday? Keep it friendly and short.".into(), photo_url: None },
                worker: Worker {
                    worker_key: "w".into(),
                    display_name: "Copy agent".into(),
                    subtitle_text: Some("Editing".into()),
                    detail_rows: vec![detail("Model", "model A"), detail("Budget", "$2.00")],
                },
                worker_stage: WorkerStage::Working,
                file_items: vec![
                    FileItem { file_key: "f1".into(), display_name: "onboarding.md".into(), mark_source: None, meta_text: Some("4 KB".into()), detail_rows: vec![detail("Lines", "120")] },
                    FileItem { file_key: "f2".into(), display_name: "style-guide.md".into(), mark_source: None, meta_text: Some("12 KB".into()), detail_rows: vec![] },
                    FileItem { file_key: "f3".into(), display_name: "tone-examples.md".into(), mark_source: None, meta_text: Some("2 KB".into()), detail_rows: vec![] },
                    FileItem { file_key: "f4".into(), display_name: "glossary.csv".into(), mark_source: None, meta_text: Some("96 lines".into()), detail_rows: vec![] },
                    FileItem { file_key: "f5".into(), display_name: "release-notes.md".into(), mark_source: None, meta_text: None, detail_rows: vec![] },
                ],
                reading_file_key: Some("f1".to_string()),
                work_log: vec![
                    WorkStep { step_key: "k0".into(), text: "Read the style guide".into(), route_key: "files".into(), in_progress: false },
                    WorkStep { step_key: "k1".into(), text: "Checked terms against the glossary".into(), route_key: "sheets".into(), in_progress: false },
                    WorkStep { step_key: "k2".into(), text: "Rewrote the welcome paragraph".into(), route_key: "requester".into(), in_progress: false },
                    WorkStep { step_key: "k3".into(), text: "Checking search results for tone".into(), route_key: "search".into(), in_progress: true },
                ],
                on_open_change: move |k: Option<String>| last.set(format!("open {k:?}")),
            }
            div { class: "gl-out", "data-out": "single-agent-stage", "{last()}" }
        }
    }
}
