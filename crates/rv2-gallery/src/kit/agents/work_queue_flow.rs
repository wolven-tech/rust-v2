use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn WorkQueueFlowDemo() -> Element {
    use rv2_kit::agents::work_queue_flow::{
        JobKind, JobRow, JobState, Priority, SlotRow, ThrottleWindow, WorkQueueFlow,
    };
    let mut last = use_signal(String::new);
    let mut paused = use_signal(|| false);
    let mut slots = use_signal(|| 3usize);
    let now = gallery_now();
    let job = |key: &str, label: &str, state: JobState, kind: JobKind, pri: Priority| JobRow {
        job_key: key.into(),
        job_label: label.into(),
        job_kind: kind,
        started_at_ms: matches!(state, JobState::Active).then_some(NOW_MS - 60_000),
        job_state: state,
        enqueued_at_ms: NOW_MS - 120_000,
        ended_at_ms: None,
        slot_key: Some("slot-1".into()),
        lane_priority: pri,
        progress_fraction: Some(0.4),
        expected_run_ms: Some(30_000),
        attempt_number: 1,
        max_attempts: Some(3),
        detail_text: None,
        job_mark: None,
        error_text: None,
    };
    let mut jobs = vec![
        job(
            "j1",
            "Summarise thread",
            JobState::Active,
            JobKind::ModelCall,
            Priority::Urgent,
        ),
        job(
            "j2",
            "Fetch invoices",
            JobState::Enqueued,
            JobKind::ToolCall,
            Priority::Standard,
        ),
        job(
            "j3",
            "Review refund",
            JobState::Enqueued,
            JobKind::HumanReview,
            Priority::Deferred,
        ),
        job(
            "j4",
            "Draft summary",
            JobState::Succeeded,
            JobKind::ModelCall,
            Priority::Standard,
        ),
        job(
            "j5",
            "Sync CRM",
            JobState::Errored,
            JobKind::ToolCall,
            Priority::Urgent,
        ),
        job(
            "j6",
            "Tag inbox",
            JobState::Enqueued,
            JobKind::ModelCall,
            Priority::Standard,
        ),
    ];
    jobs[4].error_text = Some("Timeout after 30 s".into());
    let slot_rows: Vec<SlotRow> = (1..=slots())
        .map(|n| SlotRow {
            slot_key: format!("slot-{n}"),
            slot_label: format!("Slot {n}"),
            slot_detail: Some("model A".into()),
        })
        .collect();
    rsx! {
        Item { slug: "work-queue-flow", name: "WorkQueueFlow",
            WorkQueueFlow {
                queue_title: "Agent queue",
                queue_name: Some("default".to_string()),
                job_rows: jobs,
                slot_rows,
                clock_ms: Some(now),
                throttle_windows: vec![ThrottleWindow { from_ms: now - 30_000, until_ms: now + 90_000, reason_label: Some("Rate limit".into()) }],
                is_paused: Some(paused()),
                on_paused_change: move |p: bool| {
                    last.set(format!("paused {p}"));
                    paused.set(p);
                },
                on_slot_count_change: move |n: usize| {
                    last.set(format!("slots {n}"));
                    slots.set(n);
                },
                on_promote: move |j: JobRow| last.set(format!("promote {}", j.job_key)),
                on_withdraw: move |j: JobRow| last.set(format!("withdraw {}", j.job_key)),
                backlog_line: Some(2),
            }
            div { class: "gl-out", "data-out": "work-queue-flow", "{last()} slots={slots()}" }
        }
    }
}
