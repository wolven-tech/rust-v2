//! SSR markup, summary wording and stylesheet text. Layout at 390 and colour contrast are checked in
//! the browser.

use crate::common::render;
use crate::domains;
use dioxus::prelude::*;
use rv2_kit::screens::assistant_persona_step::{ReplyLength, VoiceTone};
use rv2_kit::screens::assistant_ready_step::{
    also_answers_to, handover_summary, learns_from, status_word, voice_summary,
};

fn ready_app() -> Element {
    rsx! {
        rv2_kit::screens::assistant_ready_step::AssistantReadyStep {
            source_domains: vec!["example.com".to_string()],
            on_finish: move |_| {},
            on_edit: move |_| {},
        }
    }
}

fn ready_long_handover_app() -> Element {
    rsx! {
        rv2_kit::screens::assistant_ready_step::AssistantReadyStep {
            source_domains: vec!["example.com".to_string()],
            handover_to: "desk.route.nine@support.example.com/queue/priority/overflow",
            on_finish: move |_| {},
            on_edit: move |_| {},
        }
    }
}

#[test]
fn ready_summary_shows_each_default_value_in_full_beside_its_edit_control() {
    let html = render(ready_app);
    assert!(html.contains("nobody; it answers itself"));
    assert!(html.contains("example.com"));
    assert!(html.contains("aria-label=\"Edit hands over to\""));
}

#[test]
fn ready_long_handover_address_is_present_in_full() {
    let html = render(ready_long_handover_app);
    assert!(html.contains("desk.route.nine@support.example.com/queue/priority/overflow"));
}

#[test]
fn ready_preview_follows_the_open_dashboard_button_and_is_hidden_from_assistive_tech() {
    let html = render(ready_app);
    let button = html.find("Open dashboard").expect("button");
    let preview = html.find("kit-onb__preview-wrap").expect("preview");
    assert!(button < preview);
    assert!(html[preview..].contains("aria-hidden=\"true\""));
}

#[test]
fn ready_values_wrap_at_phone_width_and_the_summary_is_edged_in_dark() {
    let css = include_str!("../../assets/assistant-ready-step.css");
    assert!(css.contains("overflow-wrap: anywhere"));
    assert!(css.contains("[data-theme=\"dark\"] .kit-rd"));
}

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

fn ready_brand_app() -> Element {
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
    let html = render(ready_brand_app);
    assert!(html.contains("Edit voice"), "{html}");
    assert!(html.contains("Edit learns from"), "{html}");
    assert!(html.contains("nobody; it answers itself"), "{html}");
    assert!(
        html.contains("Draft"),
        "first paint is Draft until the glide ends: {html}"
    );
}
