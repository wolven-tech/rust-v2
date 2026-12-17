use crate::common::render;
use crate::css_rule;
use dioxus::prelude::*;
use rv2_kit::motion::flowing_gradient_text::{
    FlowingGradientText, GradientPhase, gradient_fill, last_words_range, split_emphasis, token_name,
};

const GRADIENT_CSS: &str = include_str!("../../assets/flowing-gradient-text.css");

#[test]
fn replay_control_sits_a_gap_below_the_headline_like_the_other_demos() {
    let replay = css_rule(GRADIENT_CSS, ".kit-gradient-text__replay");
    assert!(replay.contains("margin: var(--kit-space-3) auto 0"));
}

fn flowing_app() -> Element {
    rsx! {
        rv2_kit::motion::flowing_gradient_text::FlowingGradientText {
            text: "Build faster",
            emphasis_range: 6..12,
            replay_enabled: true,
            gradient_token: "accent",
        }
    }
}

#[test]
fn only_the_emphasised_span_carries_the_gradient_fill() {
    let html = render(flowing_app);
    assert_eq!(html.matches("kit-gradient-text__fill").count(), 1);
    assert!(html.contains("faster"));
}

#[test]
fn replay_control_has_a_dark_edge_and_a_touch_height_at_phone_width() {
    let css = include_str!("../../assets/flowing-gradient-text.css");
    assert!(css.contains("[data-theme=\"dark\"] .kit-gradient-text__replay"));
    assert!(css.contains("min-height: 44px"));
    assert!(css.contains("overflow-wrap: normal"));
}

#[test]
fn split_emphasis_defaults_to_the_whole_text() {
    let parts = split_emphasis("Build faster", None);
    assert_eq!(parts.before, "");
    assert_eq!(parts.emphasis, "Build faster");
    assert_eq!(parts.after, "");
}

#[test]
fn split_emphasis_cuts_by_characters_not_bytes() {
    let parts = split_emphasis("café latte", Some(0..4));
    assert_eq!(parts.emphasis, "café");
    assert_eq!(parts.after, " latte");
}

#[test]
fn split_emphasis_clamps_an_out_of_range_end() {
    let parts = split_emphasis("ship it", Some(5..99));
    assert_eq!(parts.before, "ship ");
    assert_eq!(parts.emphasis, "it");
    assert_eq!(parts.after, "");
}

#[test]
fn gradient_token_is_reduced_to_safe_characters() {
    assert_eq!(token_name("accent-2"), "accent-2");
    assert_eq!(token_name("a b;}\"x"), "abx");
    assert_eq!(
        gradient_fill("accent"),
        "var(--kit-gradient-accent, linear-gradient(var(--kit-ink), var(--kit-ink)))"
    );
}

#[test]
fn empty_gradient_token_falls_back_to_the_ink_gradient() {
    let fill = gradient_fill("!!!");
    assert!(!fill.contains("--kit-gradient-"));
    assert!(fill.starts_with("linear-gradient("));
}

#[test]
fn gradient_phases_have_stable_attribute_values() {
    assert_eq!(GradientPhase::default(), GradientPhase::Waiting);
    assert_eq!(GradientPhase::Waiting.as_str(), "waiting");
    assert_eq!(GradientPhase::Sweeping.as_str(), "sweeping");
    assert_eq!(GradientPhase::Flowing.as_str(), "flowing");
}

fn gradient_app() -> Element {
    rsx! {
        FlowingGradientText {
            text: "Build faster",
            emphasis_range: 6..12,
            replay_enabled: true,
            gradient_token: "accent",
        }
    }
}

fn gradient_no_view_app() -> Element {
    rsx! {
        FlowingGradientText { text: "Ship", play_on_view: false }
    }
}

#[test]
fn gradient_text_waits_for_view_and_names_its_replay_control() {
    let html = render(gradient_app);
    assert!(html.contains("data-phase=\"waiting\""));
    assert!(html.contains("aria-label=\"Replay animation\""));
    assert!(html.contains("kit-gradient-text__replay"));
    assert!(html.contains("--kit-flow-fill:"));
    assert!(html.contains("--kit-gradient-accent"));
}

#[test]
fn gradient_text_keeps_plain_text_outside_the_emphasised_range() {
    let html = render(gradient_app);
    let fill = html.find("kit-gradient-text__fill").expect("fill rendered");
    let plain = html.find("Build ").expect("leading text rendered");
    let emphasis = html.find("faster").expect("emphasis rendered");
    assert!(plain < fill && fill < emphasis);
}

#[test]
fn gradient_text_without_play_on_view_starts_its_sweep_at_mount() {
    let html = render(gradient_no_view_app);
    assert!(html.contains("data-phase=\"sweeping\""));
    assert!(!html.contains("kit-gradient-text__replay"));
}

#[test]
fn emphasis_covers_the_last_two_words_of_the_headline() {
    let text = "Every figure traces back to its source.";
    let range = last_words_range(text, 2);
    assert_eq!(split_emphasis(text, Some(range)).emphasis, "its source.");
}

fn headline_app() -> Element {
    rsx! {
        FlowingGradientText {
            text: "Every figure traces back to its source.",
            emphasis_range: Some(last_words_range("Every figure traces back to its source.", 2)),
            replay_enabled: true,
            class: "kit-gradient-text--display",
        }
    }
}

#[test]
fn headline_places_its_replay_control_after_the_text_as_a_block() {
    let html = render(headline_app);
    assert!(html.contains("kit-gradient-text--display"));
    assert!(html.contains("aria-label=\"Replay animation\""));
    let emphasis = html.find("its source.").expect("emphasis rendered");
    let replay = html
        .find("kit-gradient-text__replay")
        .expect("replay rendered");
    assert!(emphasis < replay);
}
