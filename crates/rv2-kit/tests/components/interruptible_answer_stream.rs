use crate::common::{count, render};
use dioxus::prelude::*;
use rv2_kit::components::interruptible_answer_stream::{
    AgentRef, Bend, BodyPart, InterruptibleAnswerStream, Steer, SteerKind, StreamMeta,
    StreamStatus, announcement, body_parts, completed_sentences, fold_steers, held_back, meta_line,
    plain_text, steer_tag, visible_text,
};

#[test]
fn streaming_turn_at_rest_has_question_bubble_and_only_the_stop_control() {
    fn app() -> Element {
        rsx! {
            InterruptibleAnswerStream {
                text: "Rounding moves to one helper.",
                question: Some("How does rounding change?".to_string()),
                status: StreamStatus::Streaming,
                agent: AgentRef { id: "writer".into(), name: "Writer".into(), color: None },
                on_regenerate: move |_| {},
            }
        }
    }
    let html = render(app);
    assert_eq!(count(&html, "class=\"kit-isa__question\""), 1);
    assert!(html.contains("Stop answer"));
    assert!(html.contains("Esc also stops"));
    assert_eq!(count(&html, "Copy answer"), 0);
    assert_eq!(count(&html, "Regenerate answer"), 0);
    assert_eq!(count(&html, "aria-busy=\"true\""), 1);
}

#[test]
fn held_back_hides_a_partial_word_until_its_end_is_written() {
    assert_eq!(held_back("Hello wor"), "Hello ");
    assert_eq!(held_back("Hello"), "");
    assert_eq!(held_back("Hi there "), "Hi there ");
    assert_eq!(visible_text("Hello wor", StreamStatus::Streaming), "Hello ");
    assert_eq!(
        visible_text("Hello wor", StreamStatus::Stopped),
        "Hello wor"
    );
}

#[test]
fn stopped_offers_continue_and_dismiss_and_streaming_offers_stop_with_the_hint() {
    let streaming = render(|| {
        rsx! { InterruptibleAnswerStream { text: "Hello there", status: StreamStatus::Streaming } }
    });
    assert!(streaming.contains("Stop answer"));
    assert!(streaming.contains("Esc also stops"));
    assert!(!streaming.contains("Copy answer"));
    let stopped = render(|| {
        rsx! { InterruptibleAnswerStream { text: "Hello there", status: StreamStatus::Stopped } }
    });
    assert!(stopped.contains("Continue answer"));
    assert!(stopped.contains("Dismiss answer"));
    assert!(!stopped.contains("Stop answer"));
}

#[test]
fn failed_keeps_the_text_and_shows_the_error_with_retry() {
    let html = render(|| {
        rsx! {
            InterruptibleAnswerStream {
                text: "The first part.",
                status: StreamStatus::Failed,
                error_message: "The connection timed out.".to_string(),
            }
        }
    });
    assert!(html.contains("part. "));
    assert!(html.contains("The connection timed out."));
    assert!(html.contains("Retry answer"));
    assert!(!html.contains("Continue answer"));
}

#[test]
fn finished_shows_meta_copy_and_regenerate_only_when_supplied() {
    let meta = StreamMeta {
        tokens: Some(1240),
        duration_ms: Some(4200),
    };
    let plain = render(|| {
        let meta = StreamMeta {
            tokens: Some(1240),
            duration_ms: Some(4200),
        };
        rsx! { InterruptibleAnswerStream { text: "Done.", status: StreamStatus::Done, meta } }
    });
    assert!(plain.contains("1,240 tokens · 4.2 s"));
    assert!(plain.contains("Copy answer"));
    assert!(!plain.contains("Regenerate answer"));
    assert_eq!(meta_line(&meta).as_deref(), Some("1,240 tokens · 4.2 s"));

    let regen = render(|| {
        rsx! {
            InterruptibleAnswerStream {
                text: "Done.",
                status: StreamStatus::Done,
                on_regenerate: |_: ()| {},
            }
        }
    });
    assert!(regen.contains("Regenerate answer"));
}

#[test]
fn copied_text_carries_no_markup() {
    let text = "**Bold** and `code`\n```\nlet x = 1;\n```\n- item";
    assert_eq!(plain_text(text), "Bold and code\nlet x = 1;\nitem");
}

#[test]
fn steers_fold_past_three_and_the_first_queued_reads_next() {
    let steers: Vec<Steer> = (0..5)
        .map(|n| Steer {
            id: format!("s{n}"),
            text: format!("steer {n}"),
            kind: if n < 2 {
                SteerKind::Steer
            } else {
                SteerKind::Queued
            },
        })
        .collect();
    assert_eq!(fold_steers(&steers, false), (3, 2));
    assert_eq!(fold_steers(&steers, true), (5, 0));
    assert_eq!(steer_tag(&steers, "s2"), "Next");
    assert_eq!(steer_tag(&steers, "s3"), "Queued");
    assert_eq!(steer_tag(&steers, "s0"), "Steer");
}

#[test]
fn bend_splits_the_paragraph_it_falls_in() {
    let bends = vec![Bend {
        at: 8,
        text: Some("use a table".to_string()),
    }];
    let parts = body_parts("one two three four", &bends);
    assert_eq!(parts.len(), 3);
    assert!(matches!(parts[0], BodyPart::Paragraph(_)));
    assert_eq!(
        parts[1],
        BodyPart::Divider {
            at: 8,
            text: Some("use a table".to_string())
        }
    );
    assert!(matches!(parts[2], BodyPart::Paragraph(_)));
}

#[test]
fn bend_past_the_visible_text_waits_for_the_text_to_reach_it() {
    let bends = vec![Bend {
        at: 100,
        text: None,
    }];
    assert!(
        !body_parts("short", &bends)
            .iter()
            .any(|p| matches!(p, BodyPart::Divider { .. }))
    );
    assert!(
        body_parts(&"word ".repeat(30), &bends)
            .iter()
            .any(|p| matches!(p, BodyPart::Divider { .. }))
    );
}

#[test]
fn fenced_block_becomes_a_code_block_between_paragraphs() {
    let parts = body_parts("Intro\n```rust\nlet x = 1;\n```\nafter", &[]);
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[1], BodyPart::Code("let x = 1;".to_string()));
}

#[test]
fn sentences_are_announced_once_each_and_only_when_complete() {
    assert_eq!(
        completed_sentences("Hello there. How", 0, false),
        Some(("Hello there.".to_string(), 12))
    );
    assert_eq!(
        completed_sentences("Hello there. How are you? ", 12, false),
        Some(("How are you?".to_string(), 25))
    );
    assert_eq!(completed_sentences("Hello there", 0, false), None);
    assert_eq!(
        completed_sentences("Done.", 0, true),
        Some(("Done.".to_string(), 5))
    );
}

#[test]
fn status_changes_are_announced_with_their_reason() {
    assert_eq!(announcement(StreamStatus::Stopped, None), "Stopped.");
    assert_eq!(
        announcement(StreamStatus::Failed, Some("Timed out")),
        "Failed: Timed out"
    );
    assert_eq!(announcement(StreamStatus::Done, None), "Finished.");
    assert_eq!(announcement(StreamStatus::Streaming, None), "");
}

#[test]
fn code_block_scrolls_inside_itself_in_the_stream_stylesheet() {
    let css = include_str!("../../assets/interruptible-answer-stream.css");
    let code = css
        .split(".kit-isa__code {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .expect("code rule");
    assert!(code.contains("overflow-x: auto"));
    assert!(css.contains("@media (prefers-reduced-motion: reduce)"));
}
