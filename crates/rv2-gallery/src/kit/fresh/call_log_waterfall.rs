use dioxus::prelude::*;

use rv2_kit::agents::call_log_waterfall::{
    Agent, Call, CallKind, CallLogWaterfall, CallPhases, CallStatus, Payload, Retry,
};

use crate::kit::Item;

#[component]
pub fn CallLogWaterfallDemo() -> Element {
    let mut calls = use_signal(seed_calls);
    let mut added = use_signal(|| 0u64);
    let mut last = use_signal(String::new);
    let agents = vec![
        Agent {
            id: "plan".into(),
            name: "Planner".into(),
            color: None,
        },
        Agent {
            id: "research".into(),
            name: "Researcher".into(),
            color: None,
        },
        Agent {
            id: "edit".into(),
            name: "Editor".into(),
            color: None,
        },
        Agent {
            id: "check".into(),
            name: "Checker".into(),
            color: None,
        },
    ];
    rsx! {
        Item { slug: "call-log-waterfall", name: "CallLogWaterfall",
            div { class: "gl-row",
                button {
                    r#type: "button",
                    onclick: move |_| {
                        let n = added() + 1;
                        added.set(n);
                        let start = 8_000 + n * 150;
                        let mut call = Call::new(
                            &format!("extra-{n}"),
                            "tool.invoke",
                            CallKind::Tool,
                            CallStatus::Running,
                            "research",
                            start,
                        );
                        call.detail = Some(format!("Extra lookup {n}"));
                        let mut next = calls();
                        next.push(call);
                        calls.set(next);
                    },
                    "Add a call"
                }
                button {
                    r#type: "button",
                    onclick: move |_| {
                        let mut next = calls();
                        for call in next.iter_mut().filter(|c| c.status == CallStatus::Running) {
                            call.status = CallStatus::Done;
                            call.end = Some(8_400);
                        }
                        calls.set(next);
                    },
                    "Finish running calls"
                }
            }
            CallLogWaterfall {
                calls: calls(),
                agents,
                rows: 10usize,
                title: "Calls in this run",
                on_open_change: move |change: rv2_kit::agents::call_log_waterfall::OpenChange| {
                    let state = if change.open { "opened" } else { "closed" };
                    last.set(format!("{state} {}", change.id));
                },
            }
            div { class: "gl-out", "data-out": "call-log-waterfall", "{last()}" }
        }
    }
}

fn seed_calls() -> Vec<Call> {
    let mut draft = Call::new(
        "draft",
        "model-large",
        CallKind::Llm,
        CallStatus::Done,
        "plan",
        0,
    );
    draft.detail = Some("Draft a three-step plan".into());
    draft.end = Some(3_800);
    draft.phases = CallPhases {
        queued: Some(150),
        waiting: Some(1_000),
    };
    draft.tokens_in = Some(2_100);
    draft.tokens_out = Some(520);
    draft.request = Some(Payload::Json(serde_json::json!({
        "task": "outline the launch note",
        "steps": 3
    })));
    draft.response = Some(Payload::Text(
        "1. Gather notes. 2. Draft sections. 3. Review.".into(),
    ));

    let mut notes = Call::new(
        "notes",
        "search.query",
        CallKind::Tool,
        CallStatus::Done,
        "research",
        1_200,
    );
    notes.detail = Some("Look up prior notes".into());
    notes.end = Some(4_100);
    notes.bytes = Some(36_400);
    notes.retries = vec![Retry {
        start: 1_200,
        duration: 700,
        code: Some("timeout".into()),
        error: Some("upstream timed out".into()),
    }];

    let mut outline = Call::new(
        "outline",
        "files.read",
        CallKind::Tool,
        CallStatus::Done,
        "research",
        2_600,
    );
    outline.detail = Some("Read the outline".into());
    outline.end = Some(3_300);
    outline.bytes = Some(9_800);

    let mut tighten = Call::new(
        "tighten",
        "model-small",
        CallKind::Llm,
        CallStatus::Done,
        "edit",
        4_000,
    );
    tighten.detail = Some("Tighten the summary".into());
    tighten.end = Some(7_200);
    tighten.phases = CallPhases {
        queued: Some(80),
        waiting: Some(500),
    };
    tighten.tokens_in = Some(1_400);
    tighten.tokens_out = Some(980);

    let mut mail = Call::new(
        "mail",
        "mail.draft",
        CallKind::Tool,
        CallStatus::Failed,
        "edit",
        7_300,
    );
    mail.detail = Some("Save the draft to the inbox".into());
    mail.end = Some(7_900);
    mail.bytes = Some(1_200);
    mail.error = Some("Mail service rejected the draft".into());

    let mut check = Call::new(
        "check",
        "model-large",
        CallKind::Llm,
        CallStatus::Running,
        "check",
        7_400,
    );
    check.detail = Some("Check claims against sources".into());
    check.phases = CallPhases {
        queued: Some(60),
        waiting: Some(900),
    };
    check.tokens_in = Some(3_000);

    let mut store = Call::new(
        "store",
        "db.write",
        CallKind::Tool,
        CallStatus::Queued,
        "check",
        7_600,
    );
    store.detail = Some("Record the verdict".into());
    store.phases = CallPhases {
        queued: Some(400),
        waiting: None,
    };

    vec![draft, notes, outline, tighten, mail, check, store]
}
