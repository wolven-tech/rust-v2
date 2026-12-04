//! Run time window: SSR renders of the main states, and the pure logic behind them.

use dioxus::prelude::*;
use rv2_kit::components::run_time_window::{
    RunTimeWindow, WindowAgent, WindowPhase, clock_label, drag_end, drag_start, fit_window,
    identity_index, joined_edge_label, joins_edge_times, label_anchor, label_steps_aside,
    length_label, move_window, nudge_minutes, phase, phase_phrase, ruler_marks, ruler_spacing,
    snap,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn count(html: &str, needle: &str) -> usize {
    html.matches(needle).count()
}

fn exporter() -> Option<WindowAgent> {
    Some(WindowAgent {
        id: "exporter".into(),
        name: "Exporter".into(),
    })
}

/// Movable, running: 09:00 to 10:00 with now at 09:20.
fn running_app() -> Element {
    rsx! {
        RunTimeWindow {
            range: [480.0, 720.0],
            start: 540.0,
            end: 600.0,
            now: Some(560.0),
            on_change: move |_: (f64, f64)| {},
            agent: exporter(),
            label: "Export run",
            title: "Weekly export",
            on_action: move |_: ()| {},
            action_label: "Details",
        }
    }
}

/// Fixed: no `on_change`, so no grips and no movable block.
fn fixed_app() -> Element {
    rsx! {
        RunTimeWindow {
            range: [480.0, 720.0],
            start: 540.0,
            end: 600.0,
            now: Some(560.0),
            agent: exporter(),
            label: "Export run",
        }
    }
}

fn before_app() -> Element {
    rsx! {
        RunTimeWindow {
            range: [480.0, 720.0],
            start: 540.0,
            end: 600.0,
            now: Some(500.0),
            on_change: move |_: (f64, f64)| {},
        }
    }
}

fn done_app() -> Element {
    rsx! {
        RunTimeWindow {
            range: [480.0, 720.0],
            start: 540.0,
            end: 600.0,
            now: Some(700.0),
            on_change: move |_: (f64, f64)| {},
        }
    }
}

/// The acceptance range: 08:30 to 11:30 with a window from 09:00 to 10:00.
fn acceptance_app() -> Element {
    rsx! {
        RunTimeWindow {
            range: [510.0, 690.0],
            start: 540.0,
            end: 600.0,
            on_change: move |_: (f64, f64)| {},
        }
    }
}

/// A span past midnight: 22:00 to 02:00, window 23:00 to 00:00.
fn midnight_app() -> Element {
    rsx! {
        RunTimeWindow {
            range: [1320.0, 1560.0],
            start: 1380.0,
            end: 1440.0,
            now: Some(1400.0),
            on_change: move |_: (f64, f64)| {},
        }
    }
}

/// A window whose edges fall on ruler labels: the interior labels at 09:00 and 10:00 step aside.
fn collide_app() -> Element {
    rsx! {
        RunTimeWindow {
            range: [480.0, 720.0],
            start: 540.0,
            end: 600.0,
        }
    }
}

fn no_action_app() -> Element {
    rsx! {
        RunTimeWindow {
            range: [480.0, 720.0],
            start: 540.0,
            end: 600.0,
            on_change: move |_: (f64, f64)| {},
            action_label: "Details",
        }
    }
}

#[test]
fn movable_window_exposes_block_and_both_grips_as_sliders() {
    let html = render(running_app);
    assert_eq!(count(&html, "role=\"slider\""), 3);
    assert_eq!(count(&html, "data-edge=\"start\""), 2);
    assert_eq!(count(&html, "data-edge=\"end\""), 2);
    assert!(html.contains("aria-valuetext=\"09:00 to 10:00\""));
    assert!(html.contains("aria-label=\"Window start\""));
    assert!(html.contains("aria-label=\"Window end\""));
}

#[test]
fn fixed_window_has_no_grips_and_no_tab_stop() {
    let html = render(fixed_app);
    assert_eq!(count(&html, "role=\"slider\""), 0);
    assert_eq!(count(&html, "kit-run-window__grip"), 0);
    assert!(html.contains("role=\"img\""));
    assert!(html.contains("aria-label=\"Export run window, 09:00 to 10:00\""));
    assert!(!html.contains("tabindex"));
    assert!(!html.contains("data-movable"));
}

#[test]
fn header_holds_title_and_action_in_that_order() {
    let html = render(running_app);
    let title = html.find("Weekly export").expect("title");
    let action = html.find(">Details<").expect("action");
    assert!(title < action);
    assert!(html.contains("kit-run-window__action"));
}

#[test]
fn action_button_is_absent_without_on_action() {
    let html = render(no_action_app);
    assert_eq!(count(&html, "kit-run-window__action"), 0);
    assert!(!html.contains(">Details<"));
}

#[test]
fn surfaces_appear_in_reading_order_header_ruler_track_status() {
    let html = render(running_app);
    let head = html.find("kit-run-window__head").expect("head");
    let ruler = html.find("kit-run-window__ruler").expect("ruler");
    let track = html.find("kit-run-window__track").expect("track");
    let status = html.find("kit-run-window__status").expect("status");
    assert!(head < ruler && ruler < track && track < status);
}

#[test]
fn running_status_states_remaining_time_not_a_start_time() {
    let html = render(running_app);
    assert!(html.contains("Export run: 1 h from 09:00"));
    assert!(html.contains("40 min left"));
    assert!(!html.contains("Starts at"));
    assert!(html.contains("data-phase=\"running\""));
}

#[test]
fn running_window_draws_the_sweep_and_the_now_line() {
    let html = render(running_app);
    assert_eq!(count(&html, "kit-run-window__sweep"), 1);
    assert_eq!(count(&html, "kit-run-window__now"), 1);
}

#[test]
fn before_window_states_its_start_time() {
    let html = render(before_app);
    assert!(html.contains("Starts at 09:00"));
    assert!(html.contains("data-phase=\"before\""));
    assert_eq!(count(&html, "kit-run-window__sweep"), 0);
}

#[test]
fn finished_window_reads_done_and_runs_no_sweep() {
    let html = render(done_app);
    assert!(html.contains(">Done<"));
    assert!(html.contains("data-phase=\"done\""));
    assert_eq!(count(&html, "kit-run-window__sweep"), 0);
}

#[test]
fn no_now_draws_no_now_line_and_no_phrase() {
    let html = render(collide_app);
    assert_eq!(count(&html, "kit-run-window__now"), 0);
    assert_eq!(count(&html, "kit-run-window__phase"), 0);
}

#[test]
fn acceptance_range_labels_read_0830_and_1130_at_the_ends() {
    let html = render(acceptance_app);
    assert!(html.contains("data-anchor=\"start\""));
    assert!(html.contains("data-anchor=\"end\""));
    assert!(html.contains(">08:30<"));
    assert!(html.contains(">11:30<"));
    assert!(html.contains("09:00 to 10:00"));
}

#[test]
fn midnight_span_wraps_end_labels_and_the_window() {
    let html = render(midnight_app);
    assert!(html.contains(">22:00<"));
    assert!(html.contains(">02:00<"));
    assert!(html.contains("23:00 to 00:00"));
}

#[test]
fn interior_ruler_label_on_a_window_edge_steps_aside() {
    let html = render(collide_app);
    assert_eq!(count(&html, "class=\"kit-run-window__time\""), 3);
    assert!(html.contains(">11:00<"));
    assert!(html.contains(">08:00<") && html.contains(">12:00<"));
}

#[test]
fn narrow_block_joins_edge_times_only_when_measured_narrow() {
    assert!(joins_edge_times(60.0));
    assert!(!joins_edge_times(240.0));
    assert_eq!(joined_edge_label(1430.0, 1440.0), "23:50–00:00");
    // SSR has no width measurement, so the two edge labels render.
    let html = render(running_app);
    assert_eq!(count(&html, "kit-run-window__edges--joined"), 0);
    assert_eq!(count(&html, "class=\"kit-run-window__edge\""), 2);
}

#[test]
fn agent_mark_and_name_are_rendered_with_identity_index() {
    let html = render(running_app);
    assert!(html.contains("Exporter"));
    assert!(html.contains(">E<"));
    assert!(html.contains("kit-run-window__agent-name"));
    let index = identity_index("exporter");
    assert!(html.contains(&format!("data-identity=\"{index}\"")));
}

#[test]
fn clock_label_wraps_past_midnight_and_pads() {
    assert_eq!(clock_label(540.0), "09:00");
    assert_eq!(clock_label(1560.0), "02:00");
    assert_eq!(clock_label(-30.0), "23:30");
    assert_eq!(clock_label(5.0), "00:05");
}

#[test]
fn length_label_uses_hours_minutes_or_both() {
    assert_eq!(length_label(60.0), "1 h");
    assert_eq!(length_label(45.0), "45 min");
    assert_eq!(length_label(90.0), "1 h 30 min");
    assert_eq!(length_label(0.0), "0 min");
}

#[test]
fn phase_follows_now_against_the_window() {
    assert_eq!(phase(Some(500.0), 540.0, 600.0), Some(WindowPhase::Before));
    assert_eq!(phase(Some(560.0), 540.0, 600.0), Some(WindowPhase::Running));
    assert_eq!(phase(Some(700.0), 540.0, 600.0), Some(WindowPhase::Done));
    assert_eq!(phase(None, 540.0, 600.0), None);
}

#[test]
fn phase_phrase_states_start_remaining_or_done() {
    assert_eq!(
        phase_phrase(Some(500.0), 540.0, 600.0).as_deref(),
        Some("Starts at 09:00")
    );
    assert_eq!(
        phase_phrase(Some(560.0), 540.0, 600.0).as_deref(),
        Some("40 min left")
    );
    assert_eq!(
        phase_phrase(Some(700.0), 540.0, 600.0).as_deref(),
        Some("Done")
    );
    assert_eq!(phase_phrase(None, 540.0, 600.0), None);
}

#[test]
fn fit_window_keeps_the_window_inside_the_ruler_and_two_steps_long() {
    assert_eq!(
        fit_window(540.0, 600.0, [480.0, 720.0], 5.0),
        (540.0, 600.0)
    );
    assert_eq!(
        fit_window(700.0, 710.0, [480.0, 720.0], 5.0),
        (700.0, 710.0)
    );
    assert_eq!(
        fit_window(715.0, 725.0, [480.0, 720.0], 5.0),
        (710.0, 720.0)
    );
    assert_eq!(
        fit_window(540.0, 541.0, [480.0, 720.0], 5.0),
        (540.0, 550.0)
    );
    assert_eq!(
        fit_window(100.0, 200.0, [480.0, 720.0], 5.0),
        (480.0, 580.0)
    );
}

#[test]
fn move_window_keeps_length_snaps_and_clamps_at_the_ruler_edges() {
    assert_eq!(
        move_window(540.0, 600.0, 12.0, [480.0, 720.0], 5.0),
        (550.0, 610.0)
    );
    assert_eq!(
        move_window(540.0, 600.0, 500.0, [480.0, 720.0], 5.0),
        (660.0, 720.0)
    );
    assert_eq!(
        move_window(540.0, 600.0, -500.0, [480.0, 720.0], 5.0),
        (480.0, 540.0)
    );
}

#[test]
fn start_grip_never_passes_end_minus_two_steps() {
    assert_eq!(
        drag_start(540.0, 600.0, 900.0, [480.0, 720.0], 5.0),
        (590.0, 600.0)
    );
    assert_eq!(
        drag_start(540.0, 600.0, 530.0, [480.0, 720.0], 5.0),
        (530.0, 600.0)
    );
}

#[test]
fn end_grip_never_passes_start_plus_two_steps() {
    assert_eq!(
        drag_end(540.0, 600.0, 0.0, [480.0, 720.0], 5.0),
        (540.0, 550.0)
    );
    assert_eq!(
        drag_end(540.0, 600.0, 1000.0, [480.0, 720.0], 5.0),
        (540.0, 720.0)
    );
}

#[test]
fn shift_nudges_thirty_minutes_and_plain_nudges_one_step() {
    assert_eq!(nudge_minutes(5.0, false), 5.0);
    assert_eq!(nudge_minutes(5.0, true), 30.0);
}

#[test]
fn snap_rounds_to_the_nearest_step() {
    assert_eq!(snap(541.0, 5.0), 540.0);
    assert_eq!(snap(543.0, 5.0), 545.0);
    assert_eq!(snap(f64::NAN, 5.0), 0.0);
}

#[test]
fn tick_spacing_follows_the_span_band() {
    assert_eq!(ruler_spacing(180.0), (15.0, 60.0));
    assert_eq!(ruler_spacing(600.0), (60.0, 60.0));
    assert_eq!(ruler_spacing(1200.0), (180.0, 180.0));
}

#[test]
fn ruler_marks_always_include_both_labelled_ends() {
    let marks = ruler_marks([510.0, 690.0]);
    assert!(
        marks
            .first()
            .is_some_and(|m| m.edge && m.labelled && m.minutes == 510.0)
    );
    assert!(
        marks
            .last()
            .is_some_and(|m| m.edge && m.labelled && m.minutes == 690.0)
    );
    let hourly: Vec<f64> = marks
        .iter()
        .filter(|m| m.labelled && !m.edge)
        .map(|m| m.minutes)
        .collect();
    assert_eq!(hourly, vec![540.0, 600.0, 660.0]);
}

#[test]
fn label_near_a_window_edge_steps_aside_and_far_labels_stay() {
    assert!(label_steps_aside(600.0, 540.0, 600.0, [480.0, 720.0]));
    assert!(!label_steps_aside(660.0, 540.0, 600.0, [480.0, 720.0]));
}

#[test]
fn labels_lean_inward_near_either_end_of_the_frame() {
    assert_eq!(label_anchor(0.0), "start");
    assert_eq!(label_anchor(50.0), "middle");
    assert_eq!(label_anchor(100.0), "end");
}

#[test]
fn identity_index_is_stable_and_within_six_marks() {
    let index = identity_index("exporter");
    assert_eq!(index, identity_index("exporter"));
    assert!((1..=6).contains(&index));
}
