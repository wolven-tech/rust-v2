use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn BackgroundTaskInboxDemo() -> Element {
    use rv2_kit::agents::background_task_inbox::{
        BackgroundTaskInbox, InboxLayout, Job, JobStage, TimelineStep,
    };
    let mut last = use_signal(String::new);
    let job = |id: &str,
               owner: &str,
               heading: &str,
               summary: &str,
               stage: JobStage,
               elapsed: u64,
               steps: &[&str]| Job {
        id: id.into(),
        heading_text: heading.into(),
        summary_text: Some(summary.into()),
        owner_id: owner.into(),
        stage,
        started_at: Some(NOW_MS - elapsed),
        elapsed: Some(elapsed),
        tool_count: Some(4),
        source_count: Some(9),
        timeline: steps
            .iter()
            .map(|label| TimelineStep {
                label: (*label).into(),
                at: Some(NOW_MS - elapsed),
            })
            .collect(),
    };
    let jobs = vec![
        job(
            "j1",
            "indexer",
            "Index the docs folder",
            "Reading 14 files for the migration plan",
            JobStage::Running,
            42_000,
            &["Listed folder", "Read 9 of 14 files"],
        ),
        job(
            "j2",
            "approvals",
            "Confirm delete of staging rows",
            "1,204 rows in staging_orders match the purge rule",
            JobStage::Waiting,
            9_000,
            &["Matched purge rule"],
        ),
        job(
            "j3",
            "exporter",
            "Export usage report",
            "Wrote usage-2026-11.csv, 38 KB",
            JobStage::Done,
            120_000,
            &["Queried events", "Wrote CSV", "Uploaded"],
        ),
        job(
            "j4",
            "billing",
            "Sync billing events",
            "Upstream returned 503 after 3 retries",
            JobStage::Failed,
            15_000,
            &["Fetched page 1", "Retry 1", "Retry 2", "Retry 3"],
        ),
        job(
            "j5",
            "support",
            "Summarise support tickets",
            "Grouping 212 tickets by product area",
            JobStage::Running,
            201_000,
            &["Loaded tickets", "Clustered 150 of 212"],
        ),
        job(
            "j6",
            "writer",
            "Draft release email",
            "Two tone options ready, waiting on your choice",
            JobStage::Waiting,
            64_000,
            &["Drafted tone A", "Drafted tone B"],
        ),
    ];
    rsx! {
        Item { slug: "background-task-inbox", name: "BackgroundTaskInbox",
            BackgroundTaskInbox {
                jobs,
                initial_layout: InboxLayout::Board,
                clock_ms: Some(gallery_now()),
                on_confirm: move |j: Job| last.set(format!("confirm {}", j.id)),
                on_decline: move |j: Job| last.set(format!("decline {}", j.id)),
                on_restart: move |j: Job| last.set(format!("restart {}", j.id)),
                on_inspect: move |j: Job| last.set(format!("inspect {}", j.id)),
                on_layout_change: move |l: InboxLayout| last.set(format!("layout {l:?}")),
            }
            div { class: "gl-out", "data-out": "background-task-inbox", "{last()}" }
        }
    }
}
