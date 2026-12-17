use crate::common::render;
use crate::{close, run};
use dioxus::prelude::*;
use rv2_kit::components::quota_load_scheduler::{
    DayKind, Deadline, LoadStatus, PlannedRun, QuotaLoadScheduler, RunDays, active_at, clamp_start,
    clock as quota_clock, combined_curve, is_locked, move_run, overflow_path, peak_of, run_load,
    spread, status,
};
use rv2_kit::components::session_packing_planner::{Slot, refusal};

#[test]
fn quota_load_rises_then_halves_each_half_life() {
    let r = run("a", 100.0, 1000.0);
    assert!(close(run_load(&r, 100.0), 0.0));
    assert!(close(run_load(&r, 110.0), 1000.0));
    assert!(close(run_load(&r, 130.0), 500.0));
    assert!(close(run_load(&run("n", 0.0, f64::NAN), 5.0), 0.0));
}

#[test]
fn quota_status_thresholds_and_overflow() {
    assert_eq!(status(900.0, 1000.0, 0.75), LoadStatus::Close);
    assert_eq!(status(1200.0, 1000.0, 0.75), LoadStatus::Over);
    assert_eq!(status(500.0, 1000.0, 0.75), LoadStatus::Under);
    let curve = vec![0.0, 2000.0, 0.0];
    assert!(!overflow_path(&curve, 1000.0, 2000.0, 40.0).is_empty());
}

#[test]
fn quota_locked_runs_cannot_move_and_spread_never_raises_peak() {
    let runs = vec![run("early", 60.0, 1000.0), run("late", 600.0, 1000.0)];
    assert!(move_run(&runs, "early", 300.0, Some(120.0)).is_none());
    assert!(is_locked(&runs[0], Some(120.0)));
    let before = peak_of(&combined_curve(&runs, DayKind::Weekdays)).1;
    let starts = spread(&runs, DayKind::Weekdays, Some(0.0));
    let moved: Vec<PlannedRun> = runs
        .iter()
        .zip(starts.iter())
        .map(|(r, s)| PlannedRun {
            start_minute: *s,
            ..r.clone()
        })
        .collect();
    let after = peak_of(&combined_curve(&moved, DayKind::Weekdays)).1;
    assert!(after <= before + 1e-9);
}

#[test]
fn quota_weekend_runs_excluded_from_weekday_curve() {
    let mut weekend = run("w", 0.0, 1000.0);
    weekend.run_days = RunDays::Weekend;
    let curve = combined_curve(&[weekend], DayKind::Weekdays);
    assert!(curve.iter().all(|v| *v == 0.0));
    assert_eq!(quota_clock(65.0), "01:05");
    assert!(close(clamp_start(-5.0), 0.0));
    assert!(active_at(&[run("x", 0.0, 1.0)], 5.0).contains(&"x".to_string()));
}

#[test]
fn quota_renders_status_summary() {
    fn app() -> Element {
        rsx! { QuotaLoadScheduler { starting_runs: vec![run("nightly", 540.0, 5000.0)], provider_ceiling_per_min: 80000.0 } }
    }
    let html = render(app);
    assert!(html.contains("Under limit"));
    assert!(html.contains("nightly"));
}

fn demo_run(id: &str, name: &str, start: f64, peak: f64) -> PlannedRun {
    PlannedRun {
        run_name: name.to_string(),
        ..run(id, start, peak)
    }
}

/// The gallery's four runs. Peaks sit far enough apart that the day's peak is the 13:10 index rebuild.
fn quota_demo_runs() -> Vec<PlannedRun> {
    vec![
        demo_run("ledger", "Ledger sync", 540.0, 40_000.0),
        demo_run("index", "Index rebuild", 780.0, 90_000.0),
        demo_run("report", "Report writer", 930.0, 50_000.0),
        demo_run("invoice", "Invoice render", 1140.0, 30_000.0),
    ]
}

/// Measured tokens per minute from 06:00 to 10:30, one sample per minute.
fn quota_measured() -> Vec<f64> {
    (0..271)
        .map(|i| 1_500.0 + 1_200.0 * ((i as f64) / 25.0).sin().abs())
        .collect()
}

fn quota_instance_a() -> Element {
    rsx! {
        QuotaLoadScheduler {
            run_list: Some(quota_demo_runs()),
            provider_ceiling_per_min: 100_000.0,
            safety_ratio: 0.8,
            window_start_hour: 6.0,
            now_minute: Some(630.0),
            deadline_marker: Some(Deadline { at_minute: 1380.0, marker_label: "Nightly close".to_string() }),
            measured_load: Some(quota_measured()),
            board_title: "Rate limit",
        }
    }
}

fn quota_instance_b() -> Element {
    rsx! {
        QuotaLoadScheduler {
            run_list: Some(quota_demo_runs()),
            provider_ceiling_per_min: 60_000.0,
            safety_ratio: 0.8,
            window_start_hour: 6.0,
            now_minute: Some(630.0),
            deadline_marker: Some(Deadline { at_minute: 1380.0, marker_label: "Nightly close".to_string() }),
            board_title: "Rate limit",
        }
    }
}

#[test]
fn quota_instance_a_at_rest_reads_close_with_four_rows_one_locked() {
    let html = render(quota_instance_a);
    assert!(html.contains("Close to limit"));
    assert!(html.contains("4 runs"));
    assert!(html.contains("ceiling 100000/min"));
    assert_eq!(html.matches("data-run-id=").count(), 4);
    assert_eq!(html.matches("aria-disabled=\"true\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-quota__run\"").count(), 4);
}

#[test]
fn quota_instance_a_draws_measured_load_solid_and_the_plan_dashed_after_now() {
    let html = render(quota_instance_a);
    assert!(html.contains("kit-quota__measured"));
    assert!(html.contains("data-part=\"forward\""));
    assert!(html.contains("Nightly close 23:00"));
}

#[test]
fn quota_instance_b_reads_over_limit_with_hatched_overflow_and_expected_peak() {
    let html = render(quota_instance_b);
    assert!(html.contains("Over limit"));
    assert!(html.contains("kit-quota__overflow"));
    assert!(html.contains("Expected peak 90010/min at 13:10. Above the 60000/min ceiling."));
    assert!(!html.contains("kit-quota__measured"));
}

#[test]
fn quota_started_run_is_announced_disabled_and_keeps_its_controls() {
    let html = render(quota_instance_a);
    assert!(html.contains("aria-label=\"Remove Ledger sync\""));
    assert!(html.contains("aria-label=\"Settings for Ledger sync\""));
    assert!(html.contains("aria-disabled=\"true\""));
}

#[test]
fn quota_at_rest_is_one_chart_with_a_now_line_over_the_rows() {
    let html = render(quota_instance_a);
    assert_eq!(html.matches("class=\"kit-quota__chart\"").count(), 1);
    assert!(html.contains("kit-quota__guide--now"));
    assert!(html.contains("Now 10:30"));
    assert!(html.contains("Ceiling 100000/min"));
}

#[test]
fn quota_index_bar_starts_on_the_thirteen_hundred_guide() {
    let html = render(quota_instance_a);
    // 13:00 is index 420 of the 06:00 window, 420 / 1439 of the axis.
    assert!(html.contains("* 0.29187);"));
    assert!(html.contains("left: 29.19%; width:"));
}

#[test]
fn refusal_names_reason_for_full_or_elapsed_session() {
    let slot = Slot {
        day_index: 0,
        session_index: 0,
    };
    assert!(refusal(slot, 0.5, &[], 1.0, None).is_none());
    assert!(
        refusal(slot, 2.0, &[], 1.0, None)
            .unwrap()
            .contains("Not enough room")
    );
    let later = Slot {
        day_index: 0,
        session_index: 2,
    };
    assert!(
        refusal(slot, 0.1, &[], 1.0, Some(later))
            .unwrap()
            .contains("already run")
    );
}
