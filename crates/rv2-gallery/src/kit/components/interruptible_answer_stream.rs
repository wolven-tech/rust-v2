use crate::kit::Item;
use dioxus::prelude::*;

const ANSWER: &str = "Rounding moves to one helper, so every invoice total is computed the same way. The helper rounds half to even at the last step, which matches the ledger export. Tests cover the .5 boundary and negative refunds.";

const QUESTION: &str = "How does rounding change across invoices?";

#[component]
pub fn InterruptibleAnswerStreamDemo() -> Element {
    use rv2_kit::components::interruptible_answer_stream::{
        AgentRef, InterruptibleAnswerStream, StreamMeta, StreamStatus,
    };
    let mut status = use_signal(|| StreamStatus::Streaming);
    let mut shown = use_signal(|| 0usize);
    let mut released = use_signal(|| false);
    let total = ANSWER.chars().count();
    let hold = ANSWER
        .find("refunds")
        .map_or(total, |byte| ANSWER[..byte].chars().count() + 3);
    let mut last = use_signal(String::new);

    use_hook(move || {
        spawn(async move {
            loop {
                if document::eval(
                    "await new Promise((resolve) => setTimeout(resolve, 90)); return true;",
                )
                .await
                .is_err()
                {
                    break;
                }
                if status() == StreamStatus::Streaming {
                    let limit = if released() { total } else { hold };
                    if shown() < limit {
                        shown.set((shown() + 4).min(limit));
                    } else if released() {
                        status.set(StreamStatus::Done);
                    }
                }
            }
        });
    });

    let text: String = ANSWER.chars().take(shown()).collect();
    let meta = StreamMeta {
        tokens: Some(1_240),
        duration_ms: Some(4_200),
    };
    let agent = AgentRef {
        id: "writer".into(),
        name: "Writer".into(),
        color: None,
    };
    rsx! {
        Item { slug: "interruptible-answer-stream", name: "InterruptibleAnswerStream",
            InterruptibleAnswerStream {
                text,
                question: QUESTION.to_string(),
                status: status(),
                agent,
                meta: Some(meta),
                error_message: "The connection dropped after 212 words.".to_string(),
                on_stop: move |_| {
                    last.set("stopped".to_string());
                    status.set(StreamStatus::Stopped);
                },
                on_continue: move |_| {
                    last.set("continued".to_string());
                    released.set(true);
                    status.set(StreamStatus::Streaming);
                },
                on_retry: move |_| {
                    last.set("retry".to_string());
                    released.set(true);
                    status.set(StreamStatus::Streaming);
                },
                on_dismiss: move |_| {
                    last.set("dismissed, restarting".to_string());
                    shown.set(0);
                    released.set(false);
                    status.set(StreamStatus::Streaming);
                },
                on_copy: move |plain: String| {
                    last.set(format!("copied {} characters", plain.chars().count()));
                },
                on_regenerate: move |_| {
                    last.set("regenerate".to_string());
                    shown.set(0);
                    released.set(false);
                    status.set(StreamStatus::Streaming);
                },
            }
            div { class: "gl-out", "data-out": "interruptible-answer-stream", "{last()}" }
            div { class: "gl-row",
                button { class: "gl-btn", r#type: "button", onclick: move |_| {
                    released.set(true);
                    status.set(StreamStatus::Failed);
                }, "Fail" }
                button { class: "gl-btn", r#type: "button", onclick: move |_| {
                    released.set(true);
                    shown.set(total);
                    status.set(StreamStatus::Done);
                }, "Finish" }
                button { class: "gl-btn", r#type: "button", onclick: move |_| {
                    shown.set(0);
                    released.set(false);
                    status.set(StreamStatus::Streaming);
                }, "Restart" }
            }
        }
    }
}
