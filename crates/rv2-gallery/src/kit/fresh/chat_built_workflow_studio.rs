//! Gallery demo of the chat-built workflow studio: a newsletter workflow the assistant builds from one prompt.
//! Test runs, the live-test answer, publish and the composer's slash commands all update the screen, and the
//! line above it names the last call the host received.

use dioxus::prelude::*;
use rv2_kit::screens::chat_built_workflow_studio::{
    Chat, ChatBuiltWorkflowStudio, ChatMessage, ChatState, Edge, Group, GroupTone, LogRow,
    MessageBody, Question, QuestionAction, Run, RunMode, RunState, Sheet, Speaker, Step,
    StepResult, StepState, Table, Workflow, WorkflowStatus,
};

const PROMPT: &str = "Every Friday, turn the pitches in my Story pitches sheet into newsletter blurbs and queue them for the send list.";

fn table(columns: &[&str], rows: &[&[&str]]) -> Table {
    Table {
        columns: columns.iter().map(|c| c.to_string()).collect(),
        rows: rows
            .iter()
            .map(|row| row.iter().map(|cell| cell.to_string()).collect())
            .collect(),
    }
}

fn step(key: &str, title: &str, kind: &str, provider: &str, icon: &str) -> Step {
    Step {
        step_key: key.into(),
        title: title.into(),
        kind: kind.into(),
        provider: provider.into(),
        icon: icon.into(),
        ..Step::default()
    }
}

fn steps() -> Vec<Step> {
    let mut pull = step("pull", "Pull pitches", "Read", "Sheets", "▤");
    pull.state = StepState::Done;
    pull.items_out = 6;
    pull.duration_ms = Some(640);
    pull.summary = "Read 6 rows from the sheet".into();
    pull.source = Some("Story pitches".into());
    pull.output_rows = table(
        &["pitch", "headline", "status", "send_date"],
        &[
            &["Harbour rents", "", "Open", ""],
            &["Night buses", "Routes return", "Open", ""],
        ],
    );

    let mut blurb = step("blurb", "Write blurb", "Draft", "AI model", "✦");
    blurb.state = StepState::Done;
    blurb.items_in = 6;
    blurb.items_out = 4;
    blurb.duration_ms = Some(3_900);
    blurb.summary = "One blurb per pitch".into();
    blurb.input_rows = table(
        &["pitch", "headline"],
        &[&["Harbour rents", ""], &["Night buses", "Routes return"]],
    );
    blurb.output_rows = table(
        &["pitch", "blurb"],
        &[&["Harbour rents", "Rents rose again this quarter."]],
    );
    blurb.changed = true;

    let mut ask = step("ask", "Ask for a headline", "Draft", "Email", "✉");
    ask.state = StepState::Done;
    ask.items_in = 2;
    ask.items_out = 2;
    ask.duration_ms = Some(1_200);
    ask.summary = "Asked the writers for 2 headlines".into();

    let mut length = step("length", "Length check", "Check", "Code", "{ }");
    length.state = StepState::Done;
    length.items_in = 4;
    length.items_out = 3;
    length.duration_ms = Some(210);
    length.summary = "3 passed, 1 failed the word count".into();
    length.input_rows = table(
        &["pitch", "word_count", "result"],
        &[&["Harbour rents", "62", ""]],
    );

    let mut queue = step("queue", "Write to send list", "Queue", "Sheets", "▣");
    queue.state = StepState::Done;
    queue.items_in = 3;
    queue.items_out = 3;
    queue.duration_ms = Some(1_100);
    queue.summary = "Set status and send date".into();
    queue.input_rows = table(
        &["pitch", "word_count", "result"],
        &[
            &["Harbour rents", "62", "passed"],
            &["Night buses", "48", "passed"],
            &["Tram depot", "71", "passed"],
        ],
    );
    queue.output_rows = table(
        &["pitch", "headline", "status", "send_date"],
        &[
            &["Harbour rents", "Rents rose again", "Queued", "2026-12-04"],
            &["Night buses", "Routes return", "Queued", "2026-12-04"],
            &["Tram depot", "Depot reopens", "Queued", "2026-12-04"],
        ],
    );
    queue.source = Some("Story pitches".into());

    let mut flag = step("flag", "Flag for editor", "Check", "Chat", "▭");
    flag.state = StepState::Skipped;
    flag.skip_reason = Some("no items on this branch".into());

    vec![pull, blurb, ask, length, queue, flag]
}

fn workflow(status: WorkflowStatus) -> Workflow {
    let edge = |from: &str, to: &str, label: &str, branch: Option<&str>| Edge {
        from: from.into(),
        to: to.into(),
        label: label.into(),
        branch: branch.map(str::to_string),
    };
    let group = |name: &str, tone: GroupTone| Group {
        name: name.into(),
        tone,
    };
    Workflow {
        title: "Weekly newsletter drafts".into(),
        path: vec!["Team / Editorial".into(), "Weekly newsletter drafts".into()],
        status,
        steps: steps(),
        groups: vec![
            group("Read", GroupTone::One),
            group("Draft", GroupTone::Two),
            group("Check", GroupTone::Three),
            group("Queue", GroupTone::Four),
        ],
        edges: vec![
            edge("pull", "blurb", "6 pitches", None),
            edge("blurb", "length", "4 with a headline", None),
            edge("blurb", "ask", "2 without", Some("No headline")),
            edge("length", "queue", "3 passed", None),
            edge("length", "flag", "1 failed", Some("Failed checks")),
        ],
    }
}

fn run(mode: RunMode, started_at_ms: u64) -> Run {
    let result = |key: &str, state: StepState, items: (u32, u32)| StepResult {
        step_key: key.into(),
        state,
        items_in: items.0,
        items_out: items.1,
        duration_ms: None,
    };
    Run {
        mode,
        started_at_ms,
        state: RunState::Passed,
        results: vec![
            result("pull", StepState::Done, (0, 6)),
            result("blurb", StepState::Done, (6, 4)),
            result("ask", StepState::Done, (2, 2)),
            result("length", StepState::Done, (4, 3)),
            result("queue", StepState::Done, (3, 3)),
            result("flag", StepState::Skipped, (0, 0)),
        ],
    }
}

fn logs() -> Vec<LogRow> {
    let row = |key: &str, title: &str, group: &str, ms: Option<u64>| LogRow {
        step_key: key.into(),
        title: title.into(),
        group: group.into(),
        duration_ms: ms,
    };
    vec![
        row("pull", "Pull pitches", "Read", Some(640)),
        row("blurb", "Write blurb", "Draft", Some(3_900)),
        row("ask", "Ask for a headline", "Draft", Some(1_200)),
        row("length", "Length check", "Check", Some(210)),
        row("queue", "Write to send list", "Queue", Some(1_100)),
        row("flag", "Flag for editor", "Check", None),
    ]
}

fn sheets() -> Vec<Sheet> {
    vec![Sheet {
        name: "Story pitches".into(),
        at_label: "Read before Pull pitches".into(),
        table: table(
            &["pitch", "headline", "status", "send_date"],
            &[
                &["Harbour rents", "", "Open", ""],
                &["Night buses", "Routes return", "Open", ""],
                &["Tram depot", "", "Open", ""],
            ],
        ),
    }]
}

fn live_question() -> Question {
    Question {
        block_id: "live-test".into(),
        text: "Run a live test on Story pitches?".into(),
        note: Some("Overwrites status and send date on 3 rows".into()),
        action_list: vec![
            QuestionAction {
                action_id: "run-live".into(),
                label: "Run live test".into(),
                run: Some(RunMode::Live),
            },
            QuestionAction {
                action_id: "not-yet".into(),
                label: "Not yet".into(),
                run: None,
            },
        ],
        answered: None,
    }
}

fn messages() -> Vec<ChatMessage> {
    let assistant = |id: &str, body: MessageBody| ChatMessage {
        id: id.into(),
        speaker: Speaker::Assistant,
        body,
    };
    vec![
        assistant(
            "m1",
            MessageBody::Text("Built: 6 steps. I will test with sample rows first.".into()),
        ),
        assistant(
            "m2",
            MessageBody::Text(
                "Test passed. The blurb step first read a column the sheet does not have and wrote placeholders. It now reads the pitch column."
                    .into(),
            ),
        ),
        assistant(
            "m3",
            MessageBody::SheetCard {
                sheet_name: "Story pitches".into(),
                caption: "Rows read before Pull pitches".into(),
            },
        ),
        assistant(
            "m4",
            MessageBody::List(vec![
                "Pull pitches".into(),
                "Write blurb".into(),
                "Length check".into(),
                "Write to send list".into(),
            ]),
        ),
        assistant(
            "m5",
            MessageBody::Text("Test passed on sample rows. Nothing was read from or written to the real sheet.".into()),
        ),
    ]
}

fn chats() -> Vec<Chat> {
    vec![
        Chat {
            id: "c1".into(),
            title: "Newsletter drafts".into(),
            scope: "Editorial".into(),
            state: ChatState::NeedsYou,
        },
        Chat {
            id: "c2".into(),
            title: "Pitch sorting".into(),
            scope: "Editorial".into(),
            state: ChatState::Done,
        },
        Chat {
            id: "c3".into(),
            title: "Weekly digest".into(),
            scope: "Team".into(),
            state: ChatState::Idle,
        },
    ]
}

#[component]
pub fn ChatBuiltWorkflowStudioDemo() -> Element {
    let mut thread = use_signal(messages);
    let mut question = use_signal(|| Some(live_question()));
    let mut runs = use_signal(|| vec![run(RunMode::Sample, 1_000)]);
    let mut status = use_signal(|| WorkflowStatus::NeedsYou);
    let mut last = use_signal(|| "none yet".to_string());

    let current_status = status();
    rsx! {
        div { style: "display: flex; flex-direction: column; height: 640px; min-height: 0;",
            p { style: "margin: 0 0 8px; font-size: 12px; color: var(--kit-ink-muted);",
                "Last host call: {last}"
            }
            div { style: "flex: 1 1 auto; min-height: 0;",
                ChatBuiltWorkflowStudio {
                    prompt: PROMPT,
                    chats: chats(),
                    workspace: "Editorial",
                    assistant_name: "Studio",
                    initials: "DD",
                    workflow: workflow(current_status),
                    runs: runs(),
                    logs: logs(),
                    sheets: sheets(),
                    messages: thread(),
                    question: question(),
                    on_prompt: move |text: String| {
                        let next = thread.read().len();
                        thread.write().push(ChatMessage {
                            id: format!("p{next}"),
                            speaker: Speaker::Assistant,
                            body: MessageBody::Text(format!("Noted: {text}")),
                        });
                        last.set(format!("prompt, {} characters", text.chars().count()));
                    },
                    on_run: move |mode: RunMode| {
                        let started = (runs.read().len() as u64 + 1) * 1_000;
                        runs.write().push(run(mode, started));
                        if mode == RunMode::Live {
                            question.set(None);
                        }
                        last.set(format!("run, {}", mode.word()));
                    },
                    on_resolve: move |(block, action): (String, String)| {
                        last.set(format!("resolve, {block}, {action}"));
                    },
                    on_publish: move |_| {
                        status.set(WorkflowStatus::Published);
                        question.set(None);
                        last.set("publish".to_string());
                    },
                    on_navigate: move |label: String| last.set(format!("navigate, {label}")),
                }
            }
        }
    }
}
