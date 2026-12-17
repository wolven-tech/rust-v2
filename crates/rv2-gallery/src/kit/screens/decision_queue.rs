use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick};
use dioxus::prelude::*;
use rv2_kit::screens::decision_queue::{
    AnswerRecord, AnswerValue, Artifact, DecisionQueue, Paragraph, ParagraphKind, Request,
    RequestKind, RequestOption, Run, TaskDetail, TaskStep,
};
use std::collections::BTreeMap;

fn answer_label(answer: &AnswerValue) -> String {
    match answer {
        AnswerValue::Option { option_id } => format!("option {option_id}"),
        AnswerValue::Text { free_text } => format!("text {free_text}"),
        AnswerValue::Approve => "approve".to_string(),
        AnswerValue::Decline => "decline".to_string(),
    }
}

#[component]
pub fn DecisionQueueDemo() -> Element {
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "no action yet".to_string());
    let loading = mode() == Mode::Loading;
    let empty = mode() == Mode::Empty;
    let option = |id: &str, title: &str, recommended: bool| RequestOption {
        id: id.into(),
        entry_title: title.into(),
        summary: Some(format!("{title} for this order.")),
        is_recommended: recommended,
        advantages: vec!["Fast to settle".into()],
        drawbacks: vec!["Costs more".into()],
        preview_text: None,
    };
    let request = |id: &str,
                   kind: RequestKind,
                   question: &str,
                   options: Vec<RequestOption>,
                   answered: bool| Request {
        id: id.into(),
        request_kind: kind,
        question_text: question.into(),
        context_text: Some("The customer disputes a late delivery.".into()),
        task_name: "Refund batch".into(),
        asked_at: "12 min ago".into(),
        is_unread: !answered,
        option_list: options,
        fact_rows: Vec::new(),
        suggested_answers: vec!["Yes, go ahead".into()],
        answer_record: answered.then(|| AnswerRecord {
            answer_text: "Refund in full".into(),
            answered_at: "5 min ago".into(),
            entry_label: None,
        }),
    };
    let task_details = BTreeMap::from([(
        "Refund batch".to_string(),
        TaskDetail {
            goal: Some("Settle the late delivery claim".into()),
            project_name: Some("Refund batch".into()),
            task_state: Some("Waiting on you".into()),
            step_list: vec![
                TaskStep {
                    label: "Check the tracking record".into(),
                    done: true,
                },
                TaskStep {
                    label: "Pick a refund amount".into(),
                    done: false,
                },
            ],
            artifact_names: vec!["Claim summary".into(), "Refund sheet".into()],
        },
    )]);
    let artifact_store = BTreeMap::from([
        (
            "Claim summary".to_string(),
            Artifact::Document {
                paragraphs: vec![
                    Paragraph {
                        kind: ParagraphKind::Plain,
                        runs: vec![
                            Run {
                                text: "Order 1042 arrived ".into(),
                                ..Default::default()
                            },
                            Run {
                                text: "nine days".into(),
                                bold: true,
                                ..Default::default()
                            },
                            Run {
                                text: " late.".into(),
                                ..Default::default()
                            },
                        ],
                    },
                    Paragraph::plain("The customer asks for a full refund."),
                    Paragraph {
                        kind: ParagraphKind::Bullet,
                        runs: vec![Run {
                            text: "Policy: refunds over $500 need a second approver.".into(),
                            italic: true,
                            link: Some("https://example.com/refund-policy".into()),
                            ..Default::default()
                        }],
                    },
                    Paragraph {
                        kind: ParagraphKind::Checklist { done: true },
                        runs: vec![Run {
                            text: "Confirm the tracking record".into(),
                            ..Default::default()
                        }],
                    },
                    Paragraph {
                        kind: ParagraphKind::Checklist { done: false },
                        runs: vec![Run {
                            text: "Send the revised amount".into(),
                            ..Default::default()
                        }],
                    },
                ],
            },
        ),
        (
            "Refund sheet".to_string(),
            Artifact::Sheet {
                columns: vec!["Item".into(), "Amount".into()],
                rows: vec![vec!["Order 1042".into(), "$640".into()]],
            },
        ),
        (
            "Customer email".to_string(),
            Artifact::Document {
                paragraphs: vec![Paragraph::plain(
                    "Hi, the parcel reached us nine days after the promised date.",
                )],
            },
        ),
        (
            "Attachments".to_string(),
            Artifact::Folder {
                items: vec!["Receipt.pdf".into(), "Parcel photo.jpg".into()],
            },
        ),
    ]);
    rsx! {
        Item { slug: "decision-queue", name: "DecisionQueue",
            ModePick { slug: "decision-queue", mode, last: last() }
            div { style: "height: 760px; overflow: hidden; border: 1px solid var(--kit-rule-soft);",
                DecisionQueue {
                    request_list: vec![
                        request("q1", RequestKind::Decision, "Refund in full or partially?", vec![option("full", "Refund in full", true), option("part", "Partial refund", false)], false),
                        request("q2", RequestKind::Question, "Which address should the invoice use?", Vec::new(), false),
                        request("q3", RequestKind::Approval, "Approve the replacement shipment?", Vec::new(), true),
                    ],
                    task_details,
                    artifact_store,
                    running_count: 2,
                    is_loading: loading,
                    is_empty: empty,
                    on_answer: move |(id, answer): (String, AnswerValue)| last.set(format!("answer {id}: {}", answer_label(&answer))),
                    on_later: move |id: String| last.set(format!("later {id}")),
                    on_reopen: move |id: String| last.set(format!("reopen {id}")),
                    on_select: move |id: Option<String>| last.set(format!("select {}", id.unwrap_or_default())),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                    on_artifact_change: move |(name, artifact): (String, Artifact)| {
                        let detail = match &artifact {
                            Artifact::Document { paragraphs } => format!(
                                ", {} paragraphs, {} bold runs",
                                paragraphs.len(),
                                paragraphs.iter().flat_map(|p| p.runs.iter()).filter(|r| r.bold).count()
                            ),
                            _ => String::new(),
                        };
                        last.set(format!("artifact {name}{detail}"));
                    },
                }
            }
        }
    }
}
