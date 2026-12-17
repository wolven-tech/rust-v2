use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::motion::blur_swap_container::{
    BlurSwapContainer, BlurSwapStepCard, FOCUSABLE_SELECTOR, SWAP_DURATION_MS, StepBody,
    motion_allowed, next_step, swap_needed,
};

#[test]
fn swap_starts_only_when_the_key_changes() {
    assert!(swap_needed("step-1", "step-2"));
    assert!(!swap_needed("step-1", "step-1"));
}

#[test]
fn reduced_motion_preference_disables_motion_unless_overridden() {
    assert!(motion_allowed(None, false));
    assert!(!motion_allowed(None, true));
    assert!(!motion_allowed(Some(true), false));
    assert!(motion_allowed(Some(false), true));
}

#[test]
fn swap_duration_and_focus_selector_are_fixed_contract_values() {
    assert_eq!(SWAP_DURATION_MS, 480);
    assert!(FOCUSABLE_SELECTOR.contains("button:not([disabled])"));
    assert!(FOCUSABLE_SELECTOR.contains("[tabindex]"));
}

fn blur_swap_app() -> Element {
    rsx! {
        BlurSwapContainer { content_key: "step-1",
            p { "Step one body" }
        }
    }
}

#[test]
fn blur_swap_renders_one_settled_layer_with_no_outgoing_layer() {
    let html = render(blur_swap_app);
    assert!(html.contains("kit-blur-swap__current"));
    assert!(html.contains("data-swap=\"0\""));
    assert!(html.contains("Step one body"));
    assert!(!html.contains("kit-blur-swap__outgoing"));
}

fn step(tag: &str, sentence: &str) -> StepBody {
    StepBody {
        tag: tag.to_string(),
        sentence: sentence.to_string(),
    }
}

fn step_card_app() -> Element {
    let steps = vec![
        step("Live", "Offline mode now works on phones."),
        step("Up next", "Bulk export is ready for review."),
        step("Done", "Every change in this version has a named owner."),
    ];
    rsx! {
        BlurSwapStepCard {
            title: "Version 3.1",
            status: "2 changes · draft",
            primary_label: "Publish",
            steps,
            current: 0usize,
            on_next: move |_| {},
        }
    }
}

#[test]
fn step_card_shows_header_body_and_footer_with_step_one_current() {
    let html = render(step_card_app);
    assert!(html.contains("kit-blur-step__header"));
    assert!(html.contains("Version 3.1"));
    assert!(html.contains("Offline mode now works on phones."));
    assert!(html.contains("kit-blur-step__footer"));
    assert_eq!(html.matches("class=\"kit-blur-step__dot\"").count(), 3);
    assert_eq!(html.matches("data-current=\"true\"").count(), 1);
    assert!(html.contains(">Next<"));
    assert!(!html.contains("kit-blur-swap__outgoing"));
}

#[test]
fn next_step_advances_and_returns_to_the_first_step_after_the_last() {
    assert_eq!(next_step(0, 3), 1);
    assert_eq!(next_step(2, 3), 0);
    assert_eq!(next_step(0, 0), 0);
}
