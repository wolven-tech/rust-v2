use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::agents::work_queue_flow::{
    JobKind, JobRow, JobState, Priority, SlotRow, WorkQueueFlow, depth_at, line_order, next_index,
    p95_wait_ms, step_slots, throughput_per_min,
};

fn job(
    key: &str,
    state: JobState,
    enqueued: u64,
    started: Option<u64>,
    priority: Priority,
) -> JobRow {
    JobRow {
        job_key: key.to_string(),
        job_label: key.to_string(),
        job_kind: JobKind::ModelCall,
        job_state: state,
        enqueued_at_ms: enqueued,
        started_at_ms: started,
        ended_at_ms: None,
        slot_key: None,
        lane_priority: priority,
        progress_fraction: None,
        expected_run_ms: None,
        attempt_number: 1,
        max_attempts: None,
        detail_text: None,
        job_mark: None,
        error_text: None,
    }
}

#[test]
fn urgent_job_moves_to_the_front_of_the_line() {
    let jobs = vec![
        job("early", JobState::Enqueued, 1, None, Priority::Standard),
        job("urgent", JobState::Enqueued, 5, None, Priority::Urgent),
    ];
    assert_eq!(line_order(&jobs), vec![1, 0]);
}

#[test]
fn queue_metrics_depth_and_slot_steps() {
    let jobs = vec![
        job("a", JobState::Enqueued, 0, Some(10), Priority::Standard),
        job("b", JobState::Enqueued, 0, Some(40), Priority::Standard),
    ];
    assert_eq!(depth_at(&jobs, 5), 2);
    assert_eq!(depth_at(&jobs, 20), 1);
    assert_eq!(p95_wait_ms(&jobs), Some(40));
    assert_eq!(throughput_per_min(&jobs, 60_000), 0);
    assert_eq!(step_slots(8, 1, 1, 8), 8);
    assert_eq!(step_slots(1, -1, 1, 8), 1);
    assert_eq!(next_index(3, 2, "ArrowDown"), Some(2));
}

#[test]
fn queue_renders_stats_and_chart_summary() {
    let html = render(|| {
        let slots = vec![SlotRow {
            slot_key: "s1".to_string(),
            slot_label: "Slot 1".to_string(),
            slot_detail: None,
        }];
        let jobs = vec![job("q", JobState::Enqueued, 0, None, Priority::Standard)];
        rsx! { WorkQueueFlow { job_rows: jobs, slot_rows: slots, clock_ms: 1_000u64 } }
    });
    assert!(html.contains("Backlog 1"));
    assert!(html.contains("1 slots"));
}
