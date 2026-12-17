use crate::kit::screens::tool;
use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::html::FileData;
use dioxus::prelude::*;
use rv2_kit::screens::orchestrator_thread::{
    Attachment, Connection, Decision, DecisionOption, Delivery, OrchestratorThread, Part, RowState,
    ThreadMessage, ToolRow, UploadState,
};

const MINUTE: u64 = 60_000;

const STREAM_TEXT: &str = "Pulling the renewal list now. I found fourteen accounts due this month, checked each contract end date, and drafted a reminder for the six that renew before 30 March.";

fn main_thread() -> Vec<ThreadMessage> {
    vec![
        ThreadMessage::User {
            id: "u1".into(),
            text: "Draft the Q3 summary and ask me before sending.".into(),
            delivery: Delivery::Sent,
        },
        ThreadMessage::Agent {
            id: "a1".into(),
            name: "Orchestrator".into(),
            time_label: "09:12".into(),
            parts: vec![
                Part::Text("I will start with the support tickets.".into()),
                Part::Tools(vec![
                    ToolRow {
                        id: "x1".into(),
                        entry_label: "Read tickets".into(),
                        row_state: RowState::Done,
                        duration_ms: Some(820),
                        error_text: None,
                    },
                    ToolRow {
                        id: "x2".into(),
                        entry_label: "Count topics".into(),
                        row_state: RowState::Done,
                        duration_ms: Some(430),
                        error_text: None,
                    },
                ]),
                Part::Task {
                    id: "task-1".into(),
                    entry_title: "Q3 summary".into(),
                    status: "running".into(),
                    done: 2,
                    total: 4,
                },
                Part::Error {
                    text: "The CRM did not answer.".into(),
                    retry_allowed: true,
                },
            ],
            is_streaming: false,
            is_stopped: false,
        },
        ThreadMessage::User {
            id: "u2".into(),
            text: "Use plain language.".into(),
            delivery: Delivery::Queued,
        },
        ThreadMessage::User {
            id: "u3".into(),
            text: "Send the Harbor reminder.".into(),
            delivery: Delivery::Failed,
        },
    ]
}

fn main_decisions() -> Vec<Decision> {
    vec![
        Decision {
            id: "d1".into(),
            question_text: "Which tone should the summary use?".into(),
            task_name: "Q3 summary".into(),
            option_list: vec![
                DecisionOption {
                    id: "o1".into(),
                    entry_title: "Plain".into(),
                    summary: Some("Short sentences".into()),
                    is_recommended: true,
                },
                DecisionOption {
                    id: "o2".into(),
                    entry_title: "Formal".into(),
                    summary: None,
                    is_recommended: false,
                },
            ],
        },
        Decision {
            id: "d2".into(),
            question_text: "Include churn figures?".into(),
            task_name: "Q3 summary".into(),
            option_list: vec![
                DecisionOption {
                    id: "yes".into(),
                    entry_title: "Yes".into(),
                    summary: None,
                    is_recommended: false,
                },
                DecisionOption {
                    id: "no".into(),
                    entry_title: "No".into(),
                    summary: None,
                    is_recommended: true,
                },
            ],
        },
    ]
}

fn option_title(decisions: &[Decision], decision_id: &str, option_id: &str) -> Option<String> {
    decisions
        .iter()
        .find(|d| d.id == decision_id)?
        .option_list
        .iter()
        .find(|o| o.id == option_id)
        .map(|o| o.entry_title.clone())
}

fn seed_attachments() -> Vec<Attachment> {
    vec![
        Attachment {
            id: "f1".into(),
            name: "brief.docx".into(),
            upload_state: UploadState::Done,
        },
        Attachment {
            id: "f2".into(),
            name: "notes.pdf".into(),
            upload_state: UploadState::Failed,
        },
    ]
}

/// Walks one attachment from 0 to done, as a host upload reports progress.
fn run_upload(mut attachments: Signal<Vec<Attachment>>, id: String) {
    spawn(async move {
        for step in 1..=5u8 {
            let tick = "await new Promise((resolve) => setTimeout(resolve, 400)); return true;";
            if document::eval(tick).await.is_err() {
                return;
            }
            let state = if step == 5 {
                UploadState::Done
            } else {
                UploadState::Uploading(step * 20)
            };
            attachments.with_mut(|list| {
                if let Some(item) = list.iter_mut().find(|a| a.id == id) {
                    item.upload_state = state;
                }
            });
        }
    });
}

fn rest_thread() -> Vec<ThreadMessage> {
    vec![
        ThreadMessage::Agent {
            id: "r0".into(),
            name: "Orchestrator".into(),
            time_label: "08:57".into(),
            parts: vec![Part::Text(
                "Pulled the Harbor and Dune contracts. Both end dates are in the calendar, so I can check the rest against them.".into(),
            )],
            is_streaming: false,
            is_stopped: false,
        },
        ThreadMessage::User {
            id: "r1".into(),
            text: "Check which renewals are due this month.".into(),
            delivery: Delivery::Sent,
        },
        ThreadMessage::Agent {
            id: "r2".into(),
            name: "Orchestrator".into(),
            time_label: "09:02".into(),
            parts: vec![
                Part::Tools(vec![
                    tool("r2a", "Read renewal calendar", RowState::Done, Some(1_200)),
                    tool("r2b", "Match contacts", RowState::Done, Some(800)),
                ]),
                Part::Text(
                    "Two renewals close this month: Harbor Legal on 18 Nov and Dune Freight on 27 Nov. I have a draft reminder for each and will not send either until you approve it.".into(),
                ),
                Part::Artifacts(vec!["renewals.csv".into(), "Harbor draft".into()]),
            ],
            is_streaming: false,
            is_stopped: false,
        },
        ThreadMessage::User {
            id: "r3".into(),
            text: "Draft both reminders and wait for my approval before sending.".into(),
            delivery: Delivery::Sent,
        },
        ThreadMessage::Agent {
            id: "r4".into(),
            name: "Orchestrator".into(),
            time_label: "09:05".into(),
            parts: vec![Part::Tools(vec![
                tool("r4a", "Open Harbor contract", RowState::Running, Some(300)),
                tool("r4b", "Open Dune contract", RowState::Running, Some(300)),
                tool("r4c", "Draft reminder email", RowState::Running, Some(300)),
            ])],
            is_streaming: false,
            is_stopped: false,
        },
    ]
}

fn streaming_thread(streaming: bool) -> Vec<ThreadMessage> {
    vec![
        ThreadMessage::User {
            id: "q1".into(),
            text: "Check which renewals are due this month.".into(),
            delivery: Delivery::Sent,
        },
        ThreadMessage::Agent {
            id: "a2".into(),
            name: "Orchestrator".into(),
            time_label: "09:14".into(),
            parts: vec![Part::Text(STREAM_TEXT.into())],
            is_streaming: streaming,
            is_stopped: !streaming,
        },
    ]
}

#[component]
pub fn OrchestratorThreadDemo() -> Element {
    let now = gallery_now();
    let mut messages = use_signal(main_thread);
    let mut decisions = use_signal(main_decisions);
    let mut attachments = use_signal(seed_attachments);
    let mut next_file = use_signal(|| 3usize);
    let mut last = use_signal(|| "no callback yet".to_string());
    let mut stream = use_signal(|| streaming_thread(true));
    let mut stream_last = use_signal(|| "no callback yet".to_string());
    let mut away_last = use_signal(|| "no callback yet".to_string());
    let mut rest = use_signal(rest_thread);
    let mut rest_last = use_signal(|| "no callback yet".to_string());
    rsx! {
        Item { slug: "orchestrator-thread", name: "OrchestratorThread",
            div { style: "height: 720px;",
                OrchestratorThread {
                    message_list: rest(),
                    running_count: 9,
                    needs_count: 5,
                    clock_ms: Some(now),
                    approval_chip: Some("Needs approval".to_string()),
                    on_send: move |(text, _ids): (String, Vec<String>)| {
                        let count = rest.read().len();
                        rest.with_mut(|list| {
                            list.push(ThreadMessage::User {
                                id: format!("s{count}"),
                                text: text.clone(),
                                delivery: Delivery::Sent,
                            })
                        });
                        rest_last.set(format!("send {text}"));
                    },
                    on_stop: move |_: ()| rest_last.set("stop".to_string()),
                    on_open_inbox: move |_: ()| rest_last.set("open inbox".to_string()),
                    on_toggle_panel: move |_: ()| rest_last.set("toggle panel".to_string()),
                }
            }
            div { class: "gl-out", "data-out": "orchestrator-thread", "{rest_last()}" }
        }
        Item { slug: "orchestrator-thread-docked", name: "OrchestratorThread (docked)",
            div { style: "height: 720px;",
                OrchestratorThread {
                    message_list: messages(),
                    decision_queue: decisions(),
                    attachment_list: attachments(),
                    running_count: 2,
                    needs_count: 1,
                    new_below_count: 3,
                    clock_ms: Some(now),
                    connection_state: None,
                    on_send: move |(text, ids): (String, Vec<String>)| {
                        let count = messages.read().len();
                        messages.with_mut(|list| {
                            list.push(ThreadMessage::User {
                                id: format!("s{count}"),
                                text: text.clone(),
                                delivery: Delivery::Sent,
                            })
                        });
                        attachments.with_mut(|list| list.retain(|a| !ids.contains(&a.id)));
                        last.set(format!("send {text} · {} files", ids.len()));
                    },
                    on_stop: move |_: ()| last.set("stop".to_string()),
                    on_retry: move |id: String| {
                        messages.with_mut(|list| {
                            for message in list.iter_mut() {
                                if let ThreadMessage::User { id: message_id, delivery, .. } = message && *message_id == id {
                                    *delivery = Delivery::Sent;
                                }
                            }
                        });
                        last.set(format!("retry {id}"));
                    },
                    on_answer: move |(decision_id, option_id): (String, String)| {
                        let title = option_title(&decisions.peek(), &decision_id, &option_id)
                            .unwrap_or_else(|| option_id.clone());
                        decisions.with_mut(|list| list.retain(|d| d.id != decision_id));
                        messages.with_mut(|list| {
                            list.push(ThreadMessage::User {
                                id: format!("answer-{decision_id}"),
                                text: format!("Answered: {title}"),
                                delivery: Delivery::Sent,
                            })
                        });
                        last.set(format!("answer {decision_id} {option_id}"));
                    },
                    on_later: move |id: String| last.set(format!("later {id}")),
                    on_open_task: move |id: String| last.set(format!("open task {id}")),
                    on_open_inbox: move |_: ()| last.set("open inbox".to_string()),
                    on_mark_read: move |_: ()| last.set("mark read".to_string()),
                    on_navigate: move |target: String| last.set(format!("navigate {target}")),
                    on_attach: move |file: FileData| {
                        let number = next_file();
                        next_file.set(number + 1);
                        let id = format!("f{number}");
                        let name = file.name();
                        attachments.with_mut(|list| {
                            list.push(Attachment {
                                id: id.clone(),
                                name: name.clone(),
                                upload_state: UploadState::Uploading(0),
                            })
                        });
                        run_upload(attachments, id);
                        last.set(format!("attach {name}"));
                    },
                    on_retry_attachment: move |id: String| {
                        attachments.with_mut(|list| {
                            if let Some(item) = list.iter_mut().find(|a| a.id == id) {
                                item.upload_state = UploadState::Uploading(0);
                            }
                        });
                        run_upload(attachments, id.clone());
                        last.set(format!("retry upload {id}"));
                    },
                    on_remove_attachment: move |id: String| {
                        attachments.with_mut(|list| list.retain(|a| a.id != id));
                        last.set(format!("remove {id}"));
                    },
                    on_voice_clip: move |seconds: u64| last.set(format!("voice {seconds} s")),
                }
            }
            div { class: "gl-out", "data-out": "orchestrator-thread-docked", "{last()}" }
        }
        Item { slug: "orchestrator-thread-streaming", name: "OrchestratorThread (streaming)",
            div { style: "height: 520px;",
                OrchestratorThread {
                    message_list: stream(),
                    running_count: 1,
                    needs_count: 0,
                    clock_ms: Some(now),
                    on_stop: move |_: ()| {
                        stream.set(streaming_thread(false));
                        stream_last.set("stop".to_string());
                    },
                }
            }
            div { class: "gl-out", "data-out": "orchestrator-thread-streaming", "{stream_last()}" }
        }
        Item { slug: "orchestrator-thread-away", name: "OrchestratorThread (away)",
            div { style: "height: 720px;",
                OrchestratorThread {
                    message_list: main_thread(),
                    decision_queue: main_decisions(),
                    running_count: 2,
                    needs_count: 1,
                    clock_ms: Some(now),
                    last_seen_at: Some(NOW_MS - 45 * MINUTE),
                    away_after_minutes: 30,
                    on_open_inbox: move |_: ()| away_last.set("open inbox".to_string()),
                    on_mark_read: move |_: ()| away_last.set("mark read".to_string()),
                }
            }
            div { class: "gl-out", "data-out": "orchestrator-thread-away", "{away_last()}" }
        }
        Item { slug: "orchestrator-thread-reconnecting", name: "OrchestratorThread (reconnecting)",
            div { style: "height: 420px;",
                OrchestratorThread {
                    message_list: main_thread(),
                    connection_state: Some(Connection::Reconnecting),
                    retry_at_ms: Some(NOW_MS + 12_000),
                    clock_ms: Some(now),
                }
            }
        }
        Item { slug: "orchestrator-thread-empty", name: "OrchestratorThread (empty)",
            div { style: "height: 420px;",
                OrchestratorThread { is_empty: true, clock_ms: Some(now), on_navigate: move |target: String| last.set(format!("navigate {target}")) }
            }
        }
        Item { slug: "orchestrator-thread-loading", name: "OrchestratorThread (loading)",
            div { style: "height: 420px;",
                OrchestratorThread { is_loading: true, clock_ms: Some(now) }
            }
        }
    }
}
