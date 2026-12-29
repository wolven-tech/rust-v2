use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::assistant_persona_step::{
    ReplyLength, VoiceTone, can_continue as persona_can_continue, default_handover_email,
    handover_email_valid, handover_line, sample_reply,
};

#[test]
fn handover_address_needs_a_dotted_domain() {
    assert!(!handover_email_valid("support@harbor-lane"));
    assert!(handover_email_valid("support@harbor-lane.com"));
    assert!(!handover_email_valid("support@a..com"));
    assert_eq!(
        default_handover_email("harbor-lane.com"),
        "support@harbor-lane.com"
    );
    assert!(!persona_can_continue(
        "Assistant",
        true,
        "support@harbor-lane"
    ));
    assert!(persona_can_continue("Assistant", false, ""));
    assert!(!persona_can_continue("  ", false, ""));
}

#[test]
fn persona_reply_follows_tone_and_length() {
    let formal = sample_reply(VoiceTone::Formal, ReplyLength::Short);
    let friendly = sample_reply(VoiceTone::Friendly, ReplyLength::Detailed);
    assert_ne!(formal, friendly);
    assert!(friendly.len() > sample_reply(VoiceTone::Friendly, ReplyLength::Short).len());
    assert_eq!(
        handover_line(false, "x@y.com"),
        "Nobody takes over; the assistant answers itself."
    );
    assert_eq!(
        handover_line(true, "support@harbor-lane.com"),
        "Hands over to support@harbor-lane.com when unsure."
    );
}

fn persona_app() -> Element {
    rsx! {
        rv2_kit::screens::assistant_persona_step::AssistantPersonaStep {
            website_domain: "harbor-lane.com",
            on_continue: move |_| {},
        }
    }
}

#[test]
fn persona_step_defaults_to_neutral_balanced_and_handover_on() {
    let html = render(persona_app);
    assert!(html.contains("value=\"neutral\""), "{html}");
    assert!(
        html.contains("Hands over to support@harbor-lane.com when unsure."),
        "{html}"
    );
    assert!(
        html.contains("Harbor Assistant") || html.contains("Harbor lane Assistant"),
        "{html}"
    );
}

#[test]
fn an_empty_name_greets_as_your_assistant_in_the_preview() {
    fn app() -> Element {
        rsx! {
            rv2_kit::screens::assistant_persona_step::AssistantPersonaStep {
                website_domain: "harbor-lane.com",
                default_name: Some(String::new()),
                on_continue: move |_| {},
            }
        }
    }
    let html = render(app);
    assert!(
        !html.contains("Hi, I&#39;m . How") && !html.contains("Hi, I'm . How"),
        "{html}"
    );
    assert!(html.contains("your assistant. How can I help?"), "{html}");
}
