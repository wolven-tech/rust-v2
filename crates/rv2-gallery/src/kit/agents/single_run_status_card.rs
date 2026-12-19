use crate::kit::{Item, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn SingleRunStatusCardDemo() -> Element {
    use rv2_kit::agents::single_run_status_card::{
        PendingRequest, RunPhase, SingleRunStatusCard, StepKind, StepRow, StepState, WorkerIdentity,
    };
    let mut last = use_signal(String::new);
    let mut phase = use_signal(|| RunPhase::AwaitingGrant);
    let step = |key: &str,
                label: &str,
                kind: StepKind,
                state: StepState,
                tool: &str,
                target: &str,
                elapsed: Option<u64>| StepRow {
        step_key: key.into(),
        step_label: label.into(),
        step_kind: Some(kind),
        step_state: state,
        started_at_ms: Some(gallery_now() - 260_000),
        elapsed_ms: elapsed,
        tool_mark: None,
        tool_label: Some(tool.into()),
        detail_text: None,
        target_text: Some(target.into()),
    };
    rsx! {
        Item { slug: "single-run-status-card", name: "SingleRunStatusCard",
            SingleRunStatusCard {
                run_phase: phase(),
                worker_identity: WorkerIdentity { display_label: "Refactor agent".into(), role_label: Some("Coder".into()), mark: None },
                step_rows: vec![
                    step("s1", "Open module", StepKind::Inspect, StepState::Succeeded, "Files", "src/lib.rs", Some(4_000)),
                    step("s2", "Find call sites", StepKind::Find, StepState::Succeeded, "Search", "rg parse_config", Some(11_000)),
                    step("s3", "Run unit tests", StepKind::Execute, StepState::Errored, "Shell", "cargo test -p core", Some(46_000)),
                    step("s4", "Patch parser", StepKind::Modify, StepState::Succeeded, "Editor", "src/parse.rs", Some(128_000)),
                    step("s5", "Edit call sites", StepKind::Modify, StepState::InProgress, "Editor", "src/lib.rs", None),
                    step("s6", "Format", StepKind::Execute, StepState::Pending, "Shell", "cargo fmt", None),
                ],
                started_at_ms: Some(gallery_now() - 754_000),
                clock_ms: Some(gallery_now()),
                spend_usd: Some(0.37),
                pending_request: Some(PendingRequest { request_title: "Write to src/lib.rs".into(), request_command: Some("cargo fmt".into()) }),
                focus_label: Some("Refactor".to_string()),
                on_grant: move |_| { last.set("grant".into()); phase.set(RunPhase::Active); },
                on_refuse: move |_| { last.set("refuse".into()); phase.set(RunPhase::Stopped); },
                on_hold: move |_| { last.set("hold".into()); phase.set(RunPhase::Held); },
                on_resume: move |_| { last.set("resume".into()); phase.set(RunPhase::Active); },
                on_stop: move |_| { last.set("stop".into()); phase.set(RunPhase::Stopped); },
                on_retry: move |_| last.set("retry".into()),
                on_open_log: move |_| last.set("open log".into()),
            }
            div { class: "gl-out", "data-out": "single-run-status-card", "{last()}" }
            p { "Read only, awaiting a grant: no footer controls, and Escape refuses nothing." }
            SingleRunStatusCard {
                run_phase: RunPhase::AwaitingGrant,
                worker_identity: WorkerIdentity { display_label: "Review agent".into(), role_label: Some("Reviewer".into()), mark: None },
                step_rows: vec![
                    step("r1", "Read the diff", StepKind::Inspect, StepState::Succeeded, "Files", "src/parse.rs", Some(9_000)),
                    step("r2", "Run the suite", StepKind::Execute, StepState::InProgress, "Shell", "cargo test", None),
                ],
                started_at_ms: Some(gallery_now() - 120_000),
                clock_ms: Some(gallery_now()),
                pending_request: Some(PendingRequest { request_title: "Run cargo test".into(), request_command: Some("cargo test".into()) }),
                read_only: true,
            }
            p { "Host wording for the phase: a run still starting reads Starting, in the header, the current line and the card's name, instead of Standby and Not started." }
            SingleRunStatusCard {
                run_phase: RunPhase::Standby,
                phase_label: Some("Starting".to_string()),
                worker_identity: WorkerIdentity { display_label: "Build agent".into(), role_label: Some("Builder".into()), mark: None },
                clock_ms: Some(gallery_now()),
                read_only: true,
            }
        }
    }
}
