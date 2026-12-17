use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::consent_request_card::{
    DecisionState, DeclineCause, format_clock, format_countdown, outcome_word, tick,
};

#[test]
fn countdown_ticks_once_per_second_and_freezes_while_paused() {
    assert_eq!(tick(3, false), (2, false));
    assert_eq!(tick(1, false), (0, true));
    assert_eq!(tick(5, true), (5, false));
    assert_eq!(format_countdown(65), "1:05");
    assert_eq!(
        outcome_word(DecisionState::Declined, DeclineCause::Timeout),
        "Expired"
    );
    assert_eq!(format_clock(3_600 + 125), "01:02");
}

#[test]
fn consent_pending_card_renders_group_and_countdown() {
    fn app() -> Element {
        rsx! {
            rv2_kit::components::consent_request_card::ConsentRequestCard {
                request_title: "Send the weekly digest",
                context_line: "To 12 recipients",
                timeout_seconds: 45u32,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("role=\"group\""));
    assert!(html.contains("Send the weekly digest"));
    assert!(html.contains("0:45"));
}

#[test]
fn consent_request_wraps_its_full_sentence_and_puts_expiry_on_its_own_line() {
    fn app() -> Element {
        rsx! {
            rv2_kit::components::consent_request_card::ConsentRequestCard {
                request_title: "Send the weekly digest",
                context_line: "Uses the Monday template to send the weekly digest to every workspace member",
                timeout_seconds: 40u32,
            }
        }
    }
    let html = render(app);
    assert!(
        html.contains(
            "Uses the Monday template to send the weekly digest to every workspace member"
        )
    );
    assert!(html.contains("kit-ccr__expiry-text"));
    assert!(html.contains("Expires in 40 seconds"));
    assert!(html.contains("aria-describedby=\"kit-ccr-"));
}
