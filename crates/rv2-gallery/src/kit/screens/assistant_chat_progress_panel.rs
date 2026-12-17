use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick, frame};
use dioxus::prelude::*;
use rv2_kit::components::prompt_input_bar::ApprovalPolicy;
use rv2_kit::screens::assistant_chat_progress_panel::{
    AssistantChatProgressPanel, CallState, Message, Output, OutputKind, Part, Step, StepState,
    ToolCall, UsageRecord,
};

/// A tool call that finished, with its arguments and result.
fn finished_call(id: &str, tool: &str, label: &str, result: &str, duration: u64) -> Part {
    Part::Tool(ToolCall {
        id: id.into(),
        tool_name: tool.into(),
        app_label: None,
        entry_label: label.into(),
        started_at: None,
        duration: Some(duration),
        arguments_data: format!("{{\"step\": \"{label}\"}}"),
        result_data: Some(result.into()),
        call_state: CallState::Done,
        error: None,
    })
}

#[component]
pub fn ProgressDemo() -> Element {
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "none".to_string());
    let chat = vec![
        Message::User {
            id: "u1".into(),
            text: "Compare last quarter's hosting costs and draft a reply.".into(),
        },
        Message::Assistant {
            id: "a1".into(),
            parts: vec![
                finished_call("t1", "read_sheet", "Read the hosting ledger", "40 rows read", 2_100),
                Part::Text("The ledger shows the vendor raised the Pro plan by 18% in October.".into()),
                finished_call("t2", "search_web", "Check the vendor's price page", "Price page read", 1_400),
                Part::Text("Three points for the reply: the new price, the renewal date, and the seat limit that changed.".into()),
            ],
        },
        Message::User {
            id: "u2".into(),
            text: "Keep it under 120 words and add the renewal date.".into(),
        },
        Message::Assistant {
            id: "a2".into(),
            parts: vec![
                finished_call("t3", "write_draft", "Draft the reply", "Draft saved, 96 words", 900),
                Part::Text("The draft is saved. It runs 96 words and names the renewal date, 30 March.".into()),
            ],
        },
    ];
    let steps = [
        "Read the ledger",
        "Collect price pages",
        "Check the seat limits",
        "Draft the reply",
        "Save the draft",
    ]
    .iter()
    .enumerate()
    .map(|(n, label)| Step {
        id: format!("s{}", n + 1),
        entry_label: label.to_string(),
        step_state: StepState::Done,
    })
    .collect::<Vec<_>>();
    let outputs = vec![
        Output {
            entry_name: "hosting-reply-november.docx".into(),
            output_kind: OutputKind::Document,
            app_name: Some("Docs".into()),
            preview_lines: vec![
                "Hi Harbor team, the Pro plan rises 18% on 1 December.".into(),
                "Reply by Friday to keep your current seats.".into(),
            ],
        },
        Output {
            entry_name: "hosting-ledger-q3.xlsx".into(),
            output_kind: OutputKind::Sheet,
            app_name: Some("Sheets".into()),
            preview_lines: vec![],
        },
        Output {
            entry_name: "vendor-terms-summary.docx".into(),
            output_kind: OutputKind::Document,
            app_name: Some("Word".into()),
            preview_lines: vec![],
        },
        Output {
            entry_name: "vendor-reply-draft.md".into(),
            output_kind: OutputKind::Markdown,
            app_name: None,
            preview_lines: vec![],
        },
    ];
    let usage = UsageRecord {
        upload_names: vec![
            "ledger-q3.csv".into(),
            "terms-2025.pdf".into(),
            "invoice-oct.pdf".into(),
        ],
        app_names: vec!["Sheets".into(), "Docs".into(), "Mail".into()],
        web_search_pages: Some(4),
        skill_names: vec!["Vendor letters".into()],
    };
    rsx! {
        Item { slug: "assistant-chat-progress-panel", name: "AssistantChatProgressPanel",
            ModePick { slug: "assistant-chat-progress-panel", mode, last: last() }
            {frame(720, rsx! {
                AssistantChatProgressPanel {
                    active_chat: chat,
                    step_list: steps,
                    output_list: outputs,
                    usage_record: usage,
                    is_loading: mode() == Mode::Loading,
                    is_empty: mode() == Mode::Empty,
                    approval_policy: ApprovalPolicy::AutoSafe,
                    on_send: move |text: String| last.set(format!("send: {text}")),
                    on_navigate: move |label: String| last.set(format!("navigate: {label}")),
                    on_open_output: move |name: String| last.set(format!("open output: {name}")),
                }
            })}
        }
    }
}
