//! Lane screens-a: SSR and pure-logic tests for the assistant and workspace screens.

use crate::common::render;
use crate::domains;
use dioxus::prelude::*;
use rv2_kit::screens::assistant_persona_step::{ReplyLength, VoiceTone};
use rv2_kit::screens::assistant_ready_step::{
    also_answers_to, handover_summary, learns_from, status_word, voice_summary,
};

#[test]
fn ready_summary_rows_read_plainly() {
    assert_eq!(
        learns_from(&domains(&[
            "harbor-lane.com",
            "docs.harbor-lane.com",
            "help.x.org"
        ])),
        "harbor-lane.com and 2 more"
    );
    assert_eq!(learns_from(&[]), "No websites yet");
    assert_eq!(
        voice_summary(VoiceTone::Friendly, ReplyLength::Balanced),
        "Friendly, balanced replies"
    );
    assert_eq!(handover_summary("  "), "nobody; it answers itself");
    assert_eq!(also_answers_to(&domains(&["HL", " "])), Some("HL".into()));
    assert_eq!(also_answers_to(&[]), None);
    assert_eq!(status_word(false), "Draft");
    assert_eq!(status_word(true), "Live");
}

fn ready_app() -> Element {
    rsx! {
        rv2_kit::screens::assistant_ready_step::AssistantReadyStep {
            source_domains: domains(&["harbor-lane.com"]),
            brand: "Harbor lane",
            assistant_name: "Harbor lane Assistant",
            on_finish: move |_| {},
            on_edit: move |_: u8| {},
        }
    }
}

#[test]
fn ready_step_lists_each_row_with_a_named_edit_control() {
    let html = render(ready_app);
    assert!(html.contains("Edit voice"), "{html}");
    assert!(html.contains("Edit learns from"), "{html}");
    assert!(html.contains("nobody; it answers itself"), "{html}");
    assert!(
        html.contains("Draft"),
        "first paint is Draft until the glide ends: {html}"
    );
}
