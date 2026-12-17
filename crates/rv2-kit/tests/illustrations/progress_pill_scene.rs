use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::illustrations::progress_pill_scene::{
    PillState, ProgressPillScene, clamp_progress, percent_text, percent_value,
};

#[test]
fn progress_clamps_and_rounds_for_the_percentage() {
    assert_eq!(clamp_progress(1.7), 1.0);
    assert_eq!(clamp_progress(-0.2), 0.0);
    assert_eq!(clamp_progress(f64::NAN), 0.0);
    assert_eq!(percent_value(0.426), 43);
    assert_eq!(percent_text(0.5, PillState::Working), "50%");
    assert_eq!(percent_text(0.5, PillState::Paused), "50%");
    assert_eq!(percent_text(1.0, PillState::Done), "Done");
}

fn pill_working_app() -> Element {
    rsx! {
        ProgressPillScene {
            title: "Q3 pricing memo",
            agent_label: "Research agent",
            source_line: "12 sources",
            progress: 0.42,
            step_label: "Comparing competitor tiers",
        }
    }
}

#[test]
fn pill_renders_percentage_step_and_bar_value() {
    let html = render(pill_working_app);
    assert!(html.contains("data-state=\"working\""));
    assert!(html.contains("42%"));
    assert!(html.contains("aria-valuenow=\"42\""));
    assert!(html.contains("transform: scaleX(0.42);"));
    assert!(html.contains("role=\"status\""));
    assert!(html.contains("Comparing competitor tiers"));
    assert!(!html.contains("kit-pill-scene__button"));
}

fn pill_at_rest_app() -> Element {
    rsx! {
        ProgressPillScene {
            title: "Q3 revenue report",
            agent_label: "Analyst",
            source_line: "24 sources read",
            progress: 0.33,
        }
    }
}

#[test]
fn one_pill_at_rest_has_a_nine_dot_mark_and_no_step_line() {
    let html = render(pill_at_rest_app);
    assert_eq!(html.matches("class=\"kit-pill\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-pill__cell\"").count(), 9);
    assert!(!html.contains("role=\"status\""));
    assert!(html.contains("33%"));
    assert!(html.contains("Analyst"));
    assert!(html.contains("24 sources read"));
}

fn pill_done_app() -> Element {
    rsx! {
        ProgressPillScene {
            title: "Launch checklist",
            agent_label: "Ops agent",
            source_line: "3 sources",
            progress: 1.0,
            step_label: "Delivered",
            state: PillState::Done,
            interactive: true,
            on_open: |_| {},
        }
    }
}

#[test]
fn done_pill_reads_done_and_interactive_mode_is_a_named_button() {
    let html = render(pill_done_app);
    assert!(html.contains("Done"));
    assert!(html.contains("data-state=\"done\""));
    assert!(html.contains("<button"));
    assert!(html.contains("aria-label=\"Launch checklist, Done\""));
}
