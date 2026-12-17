use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn AgentQuestionCardDemo() -> Element {
    use rv2_kit::components::agent_question_card::{
        AgentQuestionCard, Answer, AnswerEvent, Choice, DetailRow, Question, QuestionKind,
    };
    let mut last = use_signal(String::new);
    let questions = vec![
        Question {
            question_id: "q1".into(),
            question_text: "Which export format should the report use?".into(),
            task_name: Some("Quarterly report".into()),
            question_kind: QuestionKind::Choice,
            answer_choices: vec![
                Choice {
                    choice_id: "pdf".into(),
                    choice_title: "PDF".into(),
                    choice_summary: Some("Print-ready, 14 pages".into()),
                    is_suggested: true,
                    preview_text: None,
                },
                Choice {
                    choice_id: "docx".into(),
                    choice_title: "Word (.docx)".into(),
                    choice_summary: Some("Editable by finance".into()),
                    is_suggested: false,
                    preview_text: None,
                },
                Choice {
                    choice_id: "md".into(),
                    choice_title: "Markdown".into(),
                    choice_summary: Some("Plain text, diffable".into()),
                    is_suggested: false,
                    preview_text: None,
                },
                Choice {
                    choice_id: "csv".into(),
                    choice_title: "CSV tables only".into(),
                    choice_summary: None,
                    is_suggested: false,
                    preview_text: None,
                },
            ],
            detail_rows: vec![DetailRow {
                row_name: "Pages".into(),
                row_text: "14".into(),
            }],
        },
        Question {
            question_id: "q2".into(),
            question_text: "Which chart style for the revenue slide?".into(),
            task_name: Some("Board deck".into()),
            question_kind: QuestionKind::Pick,
            answer_choices: vec![
                Choice {
                    choice_id: "bars".into(),
                    choice_title: "Bars".into(),
                    choice_summary: None,
                    is_suggested: false,
                    preview_text: Some("12 months, grouped".into()),
                },
                Choice {
                    choice_id: "line".into(),
                    choice_title: "Line".into(),
                    choice_summary: None,
                    is_suggested: true,
                    preview_text: Some("Trend with forecast".into()),
                },
                Choice {
                    choice_id: "table".into(),
                    choice_title: "Table".into(),
                    choice_summary: None,
                    is_suggested: false,
                    preview_text: Some("Exact figures".into()),
                },
            ],
            detail_rows: vec![],
        },
        Question {
            question_id: "q3".into(),
            question_text: "Send the draft to the finance team?".into(),
            task_name: Some("Quarterly report".into()),
            question_kind: QuestionKind::Approval,
            answer_choices: vec![],
            detail_rows: vec![
                DetailRow {
                    row_name: "Recipients".into(),
                    row_text: "3 finance leads".into(),
                },
                DetailRow {
                    row_name: "Attachment".into(),
                    row_text: "report-q3.pdf, 2.4 MB".into(),
                },
                DetailRow {
                    row_name: "Sends at".into(),
                    row_text: "09:30 UTC".into(),
                },
            ],
        },
    ];
    let mut pending = use_signal(|| questions);
    rsx! {
        Item { slug: "agent-question-card", name: "AgentQuestionCard",
            AgentQuestionCard {
                pending_questions: pending(),
                on_answer: move |e: AnswerEvent| {
                    last.set(match &e.answer {
                        Answer::Chosen(c) => format!("{} chose {c}", e.question_id),
                        Answer::FreeText(t) => format!("{} text {t}", e.question_id),
                        Answer::Approve => format!("{} approved", e.question_id),
                        Answer::Decline => format!("{} declined", e.question_id),
                    });
                    // A chosen option stays on screen so its selection can be seen; other answers close the question.
                    if !matches!(e.answer, Answer::Chosen(_)) {
                        pending.with_mut(|list| list.retain(|q| q.question_id != e.question_id));
                    }
                },
                on_fold: move |id: String| last.set(format!("fold {id}")),
            }
            div { class: "gl-out", "data-out": "agent-question-card", "{last()}" }
        }
    }
}
