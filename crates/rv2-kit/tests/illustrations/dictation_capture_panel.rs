use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::illustrations::dictation_capture_panel::{
    BAR_COUNT, DictationCapturePanel, DictationState, bar_heights, format_elapsed, loudness, taper,
};

#[test]
fn elapsed_time_reads_as_m_ss() {
    assert_eq!(format_elapsed(0), "0:00");
    assert_eq!(format_elapsed(42), "0:42");
    assert_eq!(format_elapsed(125), "2:05");
}

#[test]
fn waveform_bars_shrink_toward_the_left_edge() {
    assert!((taper(0, BAR_COUNT) - 0.35).abs() < 1e-9);
    assert!((taper(BAR_COUNT - 1, BAR_COUNT) - 1.0).abs() < 1e-9);
    assert!((0..BAR_COUNT - 1).all(|i| taper(i, BAR_COUNT) < taper(i + 1, BAR_COUNT)));
}

fn dictation_settled_app() -> Element {
    rsx! {
        DictationCapturePanel {
            state: DictationState::Listening,
            level_samples: vec![0.3; 40],
            elapsed_secs: 42,
            finish_label: "Done",
            on_finish: |_| {},
            on_cancel: |_| {},
        }
    }
}

#[test]
fn status_row_holds_time_and_both_actions_with_no_visible_state_label() {
    let html = render(dictation_settled_app);
    assert!(html.contains("0:42"));
    assert!(html.contains(">Done<"));
    assert!(html.contains(">Cancel<"));
    assert!(html.contains("Escape"));
    assert!(html.contains("kit-dict__sr"));
    assert!(!html.contains("kit-dict__state"));
    assert!(html.contains("kit-dict__light"));
    assert_eq!(html.matches("kit-dict__light\"").count(), 2);
}

#[test]
fn waveform_is_right_aligned_and_padded_with_zero_bars() {
    assert_eq!(bar_heights(&[0.2, 0.9], 4), vec![0.0, 0.0, 0.2, 0.9]);
    assert_eq!(bar_heights(&[1.5, f64::NAN], 2), vec![1.0, 0.0]);
    assert_eq!(bar_heights(&[], 3), vec![0.0, 0.0, 0.0]);
}

#[test]
fn loudness_averages_the_recent_window() {
    assert_eq!(loudness(&[]), 0.0);
    assert_eq!(loudness(&[1.0; 10]), 1.0);
    assert!((loudness(&[0.0, 0.0, 0.5, 0.5]) - 0.25).abs() < 1e-9);
}

fn dictation_listening_app() -> Element {
    rsx! {
        DictationCapturePanel {
            state: DictationState::Listening,
            level_samples: vec![0.3, 0.7, 0.5],
            elapsed_secs: 65,
            on_finish: |_| {},
            on_cancel: |_| {},
        }
    }
}

#[test]
fn listening_panel_is_a_named_region_with_live_status_and_time() {
    let html = render(dictation_listening_app);
    assert!(html.contains("aria-label=\"Dictation\""));
    assert!(html.contains("data-state=\"listening\""));
    assert!(html.contains("1:05"));
    assert!(html.contains("Listening"));
    assert_eq!(html.matches("kit-dict__bar").count(), BAR_COUNT);
}

fn dictation_idle_app() -> Element {
    rsx! { DictationCapturePanel { elapsed_secs: 90 } }
}

#[test]
fn idle_panel_shows_zero_time_and_the_start_prompt() {
    let html = render(dictation_idle_app);
    assert!(html.contains("0:00"));
    assert!(html.contains("Ready to listen"));
    assert!(html.contains("disabled"));
}

#[test]
fn dictation_nan_samples_read_as_silence_in_the_glow() {
    assert_eq!(loudness(&[f64::NAN, f64::NAN]), 0.0);
    assert!((loudness(&[f64::NAN, 1.0]) - 0.5).abs() < 1e-9);
}
