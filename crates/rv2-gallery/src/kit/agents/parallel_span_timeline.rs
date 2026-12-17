use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ParallelSpanTimelineDemo() -> Element {
    use rv2_kit::agents::parallel_span_timeline::{
        ParallelSpanTimeline, Unit, UnitPhase, WorkerRow,
    };
    let mut last = use_signal(String::new);
    let unit =
        |key: &str, worker: &str, label: &str, phase: UnitPhase, begin: u64, end: Option<u64>| {
            Unit {
                unit_key: key.into(),
                worker_key: worker.into(),
                unit_label: label.into(),
                phase,
                begins_at_ms: begin,
                ends_at_ms: end,
                hands_off_to_key: None,
                decision_prompt: None,
                highlights: vec![],
            }
        };
    let mut scan = unit(
        "u3",
        "w2",
        "Scan repo",
        UnitPhase::Settled,
        60_000,
        Some(420_000),
    );
    scan.highlights = vec!["412 files indexed".into(), "no errors".into()];
    let mut migration = unit(
        "u4",
        "w3",
        "Draft migration",
        UnitPhase::Held,
        580_000,
        Some(800_000),
    );
    migration.decision_prompt = Some("Apply the ledger schema change?".into());
    let mut tests = unit(
        "u5",
        "w4",
        "Run tests",
        UnitPhase::Broken,
        360_000,
        Some(600_000),
    );
    tests.highlights = vec!["3 assertions failed".into(), "ledger_sync.rs:88".into()];
    let mut read = unit(
        "u1",
        "w1",
        "Read ledger",
        UnitPhase::Settled,
        320_000,
        Some(500_000),
    );
    read.highlights = vec!["18 tables".into()];
    let mut rank = unit(
        "u6",
        "w2",
        "Rank findings",
        UnitPhase::Settled,
        430_000,
        Some(560_000),
    );
    rank.hands_off_to_key = Some("u4".into());
    let units = vec![
        read,
        unit(
            "u2",
            "w1",
            "Summarise figures",
            UnitPhase::Active,
            520_000,
            None,
        ),
        scan,
        rank,
        migration,
        tests,
        unit("u7", "w4", "Rerun tests", UnitPhase::Active, 620_000, None),
    ];
    let workers = vec![
        WorkerRow {
            worker_key: "w1".into(),
            worker_label: "Reader".into(),
            model_label: Some("Large model".into()),
        },
        WorkerRow {
            worker_key: "w2".into(),
            worker_label: "Scout".into(),
            model_label: Some("Small model".into()),
        },
        WorkerRow {
            worker_key: "w3".into(),
            worker_label: "Planner".into(),
            model_label: Some("Large model".into()),
        },
        WorkerRow {
            worker_key: "w4".into(),
            worker_label: "Tester".into(),
            model_label: Some("Small model".into()),
        },
        WorkerRow {
            worker_key: "w5".into(),
            worker_label: "Notifier".into(),
            model_label: None,
        },
    ];
    rsx! {
        Item { slug: "parallel-span-timeline", name: "ParallelSpanTimeline",
            ParallelSpanTimeline {
                worker_rows: workers,
                units,
                window_span: 600_000,
                clock_ms: 900_000u64,
                on_confirm: move |u: Unit| last.set(format!("confirm {}", u.unit_key)),
                on_decline: move |u: Unit| last.set(format!("decline {}", u.unit_key)),
                on_details: move |u: Unit| last.set(format!("details {}", u.unit_key)),
            }
            div { class: "gl-out", "data-out": "parallel-span-timeline", "{last()}" }
        }
    }
}
