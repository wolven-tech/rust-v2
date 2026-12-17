use crate::kit::{Item, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn ParallelProbeFeedDemo() -> Element {
    use rv2_kit::agents::parallel_probe_feed::{
        FeedResult, ParallelProbeFeed, ProbeWorker, Severity, SeverityCounts, WorkerState,
    };
    let mut last = use_signal(String::new);
    let counts = |critical: u32, warning: u32, info: u32| SeverityCounts {
        critical,
        warning,
        info,
    };
    let worker = |id: &str,
                  name: &str,
                  step: Option<&str>,
                  completed: u32,
                  planned: u32,
                  state: Option<WorkerState>,
                  c: SeverityCounts| ProbeWorker {
        id: id.into(),
        name: name.into(),
        current_step: step.map(Into::into),
        completed,
        planned,
        state,
        counts: c,
    };
    let workers = vec![
        worker(
            "w1",
            "Lint",
            Some("src/parser/"),
            4,
            8,
            Some(WorkerState::Running),
            counts(0, 2, 1),
        ),
        worker(
            "w2",
            "Security",
            None,
            8,
            8,
            Some(WorkerState::Done),
            counts(1, 0, 0),
        ),
        worker(
            "w3",
            "Types",
            Some("crates/rv2-kit"),
            9,
            12,
            Some(WorkerState::Running),
            counts(0, 1, 2),
        ),
        worker(
            "w4",
            "Tests",
            None,
            3,
            6,
            Some(WorkerState::Failed),
            counts(1, 1, 0),
        ),
        worker(
            "w5",
            "Docs links",
            Some("docs/"),
            1,
            5,
            Some(WorkerState::Running),
            counts(0, 0, 3),
        ),
        worker("w6", "Bundle size", None, 0, 4, None, counts(0, 0, 0)),
    ];
    let res =
        |id: &str, w: &str, sev: Severity, title: &str, location: Option<&str>, ago_ms: u64| {
            FeedResult {
                id: id.into(),
                worker_id: w.into(),
                severity: sev,
                title: title.into(),
                location: location.map(Into::into),
                found_ms: gallery_now() - ago_ms,
            }
        };
    let results = vec![
        res(
            "r1",
            "w2",
            Severity::Critical,
            "Secret in config",
            Some("src/api.rs:42"),
            7_000,
        ),
        res(
            "r2",
            "w4",
            Severity::Critical,
            "Snapshot mismatch in checkout",
            Some("tests/cart.rs:118"),
            41_000,
        ),
        res(
            "r3",
            "w1",
            Severity::Warning,
            "Unused import",
            Some("src/parser/mod.rs:3"),
            96_000,
        ),
        res(
            "r4",
            "w3",
            Severity::Warning,
            "Option unwrapped without check",
            Some("crates/rv2-kit/src/lib.rs:77"),
            4 * 60_000,
        ),
        res(
            "r5",
            "w5",
            Severity::Info,
            "Link to moved page",
            Some("docs/setup.md:12"),
            9 * 60_000,
        ),
        res(
            "r6",
            "w3",
            Severity::Info,
            "Long function",
            None,
            14 * 60_000,
        ),
    ];
    rsx! {
        Item { slug: "parallel-probe-feed", name: "ParallelProbeFeed",
            ParallelProbeFeed {
                workers,
                results,
                visible_count: 5,
                clock_ms: Some(gallery_now()),
                on_select_result: move |r: FeedResult| last.set(format!("select {}", r.id)),
            }
            div { class: "gl-out", "data-out": "parallel-probe-feed", "{last()}" }
        }
    }
}
