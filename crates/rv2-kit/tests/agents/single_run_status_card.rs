use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::agents::single_run_status_card::{
    RunAction, RunPhase, SingleRunStatusCard, StepKind, StepRow, StepState, WorkerIdentity,
    elapsed_ms, footer_actions, format_mm_ss, format_usd, initial_of, spoken_duration,
    step_duration_ms,
};

#[test]
fn spoken_durations_use_words_and_singular_units() {
    assert_eq!(spoken_duration(125_000), "2 minutes 5 seconds");
    assert_eq!(spoken_duration(61_000), "1 minute 1 second");
    assert_eq!(spoken_duration(0), "0 minutes 0 seconds");
}

#[test]
fn elapsed_excludes_paused_time_and_format_helpers_read_plainly() {
    assert_eq!(elapsed_ms(Some(1_000), None, 2_000, 10_000), 7_000);
    assert_eq!(elapsed_ms(None, None, 0, 10_000), 0);
    assert_eq!(format_mm_ss(75_000), "1:15");
    assert_eq!(format_usd(1.5), "$1.50");
    assert_eq!(initial_of("reviewer"), "R");
}

#[test]
fn footer_offers_grant_and_refuse_only_when_awaiting() {
    assert_eq!(
        footer_actions(RunPhase::AwaitingGrant),
        &[RunAction::Grant, RunAction::Refuse]
    );
    assert!(footer_actions(RunPhase::Complete).is_empty());
    let step = StepRow {
        step_key: "s".to_string(),
        step_label: "build".to_string(),
        step_kind: Some(StepKind::Execute),
        step_state: StepState::InProgress,
        started_at_ms: Some(100),
        elapsed_ms: None,
        tool_mark: None,
        tool_label: None,
        detail_text: None,
        target_text: None,
    };
    assert_eq!(step_duration_ms(&step, 400), 300);
}

#[test]
fn status_card_renders_phase_and_footer() {
    let html = render(|| {
        let identity = WorkerIdentity {
            display_label: "Builder".to_string(),
            role_label: None,
            mark: None,
        };
        rsx! { SingleRunStatusCard { run_phase: RunPhase::Held, worker_identity: identity } }
    });
    assert!(html.contains("data-phase=\"held\""));
    assert!(!html.contains("Grant"));
}

fn labelled_card(phase_label: Option<&'static str>) -> Element {
    let identity = WorkerIdentity {
        display_label: "Builder".to_string(),
        role_label: None,
        mark: None,
    };
    rsx! {
        SingleRunStatusCard {
            run_phase: RunPhase::Standby,
            worker_identity: identity,
            read_only: true,
            phase_label: phase_label.map(str::to_string),
        }
    }
}

#[test]
fn phase_label_replaces_the_phase_word_in_the_header_line_and_name() {
    let html = render(|| labelled_card(Some("Starting")));
    let region = html.split('>').next().unwrap_or_default();
    assert!(region.contains("Starting"), "the accessible name: {region}");
    assert!(!region.contains("Standby"), "{region}");
    assert!(!html.contains("Standby"), "{html}");
    assert!(!html.contains("Not started"), "the current line: {html}");

    let plain = render(|| labelled_card(None));
    assert!(plain.contains("Standby"), "{plain}");
    assert!(plain.contains("Not started"), "{plain}");
}
