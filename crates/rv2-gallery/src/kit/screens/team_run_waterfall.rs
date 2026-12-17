//! Gallery demo for the team run waterfall: the release desk at rest, with the panel on
//! the run that waits for a decision. Approve, reject, retry, run now, the clock and the
//! sidebar all change the page in place.

use crate::kit::Item;
use dioxus::prelude::*;
use rv2_kit::screens::team_run_waterfall::{
    Agent, Run, RunStatus, RunStep, StepState, TeamRunWaterfall,
};

const DEMO_NOW: f64 = 1_767_268_800_000.0; // 2026-01-01 12:00 UTC

const MINUTE: f64 = 60_000.0;

const HOUR: f64 = 60.0 * MINUTE;

fn agents() -> Vec<Agent> {
    vec![
        Agent {
            agent_id: "planner".into(),
            agent_name: "Planner".into(),
            identity: 1,
            model_name: "Quill 4".into(),
        },
        Agent {
            agent_id: "writer".into(),
            agent_name: "Writer".into(),
            identity: 2,
            model_name: "Lumen 2".into(),
        },
        Agent {
            agent_id: "checker".into(),
            agent_name: "Checker".into(),
            identity: 3,
            model_name: "Quill 4 Mini".into(),
        },
        Agent {
            agent_id: "publisher".into(),
            agent_name: "Publisher".into(),
            identity: 4,
            model_name: "Relay 2".into(),
        },
    ]
}

fn step(label: &str, state: StepState) -> RunStep {
    RunStep {
        step_label: label.into(),
        step_state: state,
    }
}

fn sample_runs(now: f64) -> Vec<Run> {
    vec![
        Run {
            run_id: "draft".into(),
            run_title: "Draft release notes".into(),
            agent_id: "writer".into(),
            trigger: "Nightly schedule".into(),
            start_ms: now - 4.0 * HOUR,
            run_status: RunStatus::Running,
            progress: Some(0.5),
            cost_usd: Some(0.42),
            token_count: Some(18_400),
            ..Default::default()
        },
        Run {
            run_id: "check".into(),
            run_title: "Check changelog links".into(),
            agent_id: "checker".into(),
            trigger: "Draft ready".into(),
            start_ms: now - 3.8 * HOUR,
            end_ms: Some(now - 3.3 * HOUR),
            run_status: RunStatus::Done,
            cost_usd: Some(0.11),
            token_count: Some(4_050),
            ..Default::default()
        },
        Run {
            run_id: "summarise".into(),
            run_title: "Summarise merged pull requests".into(),
            agent_id: "planner".into(),
            trigger: "Nightly schedule".into(),
            start_ms: now - 3.6 * HOUR,
            end_ms: Some(now - 3.1 * HOUR),
            run_status: RunStatus::Done,
            cost_usd: Some(0.29),
            token_count: Some(12_900),
            ..Default::default()
        },
        Run {
            run_id: "compose".into(),
            run_title: "Compose announcement".into(),
            agent_id: "writer".into(),
            trigger: "Summary ready".into(),
            start_ms: now + 4.0 * MINUTE,
            run_status: RunStatus::Queued,
            ..Default::default()
        },
        Run {
            run_id: "approve".into(),
            run_title: "Approve publish window".into(),
            agent_id: "planner".into(),
            trigger: "Compose step".into(),
            start_ms: now - 15.0 * MINUTE,
            run_status: RunStatus::Waiting,
            blocked_by: Some("Pending decision: publish window".into()),
            decision_question: Some(
                "Hold the publish window until the changelog review closes?".into(),
            ),
            cost_usd: Some(0.07),
            token_count: Some(6_200),
            steps: vec![
                step("Read the calendar", StepState::Done),
                step("Ask for approval", StepState::Active),
                step("Schedule the send", StepState::Pending),
            ],
            handoffs: vec!["build".into()],
            ..Default::default()
        },
        Run {
            run_id: "build".into(),
            run_title: "Build preview site".into(),
            agent_id: "publisher".into(),
            trigger: "Approval".into(),
            start_ms: now - 8.0 * MINUTE,
            end_ms: Some(now - 6.0 * MINUTE),
            run_status: RunStatus::Failed,
            failure_reason: Some(
                "Preview build exited with status 2: missing asset manifest".into(),
            ),
            cost_usd: Some(0.02),
            token_count: Some(850),
            ..Default::default()
        },
        Run {
            run_id: "notify".into(),
            run_title: "Notify subscribers".into(),
            agent_id: "publisher".into(),
            trigger: "Publish".into(),
            start_ms: now + 10.0 * MINUTE,
            run_status: RunStatus::Queued,
            ..Default::default()
        },
        Run {
            run_id: "tag".into(),
            run_title: "Tag version".into(),
            agent_id: "publisher".into(),
            trigger: "Build passed".into(),
            start_ms: now - 2.0 * HOUR,
            end_ms: Some(now - 1.95 * HOUR),
            run_status: RunStatus::Done,
            ..Default::default()
        },
    ]
}

/// Moves one run to `status`, stamping its end when it stops and its start when it begins.
fn set_status(runs: &mut [Run], id: &str, status: RunStatus, now: f64) {
    if let Some(run) = runs.iter_mut().find(|r| r.run_id == id) {
        run.run_status = status;
        run.end_ms = match status {
            RunStatus::Done | RunStatus::Failed => Some(now),
            _ => None,
        };
        if status == RunStatus::Running {
            run.start_ms = now;
            run.progress = Some(0.0);
        }
    }
}

/// Approving starts the first run queued behind it, in order.
fn approve(runs: &mut [Run], id: &str, now: f64) {
    set_status(runs, id, RunStatus::Done, now);
    if let Some(next) = runs.iter().position(|r| r.run_status == RunStatus::Queued) {
        let id = runs[next].run_id.clone();
        set_status(runs, &id, RunStatus::Running, now);
    }
}

#[component]
pub fn TeamRunWaterfallDemo() -> Element {
    let mut clock = use_signal(|| DEMO_NOW);
    let mut runs = use_signal(|| sample_runs(DEMO_NOW));
    let mut last = use_signal(|| "Nothing chosen yet".to_string());

    let now = clock();
    rsx! {
        Item { slug: "team-run-waterfall", name: "TeamRunWaterfall",
            div { class: "gl-canvas", style: "height: 720px; padding: 0; overflow: hidden;",
                TeamRunWaterfall {
                    title: "Release desk",
                    agents: agents(),
                    runs: runs(),
                    now: now,
                    default_open: "approve".to_string(),
                    on_approve: move |run: Run| {
                        approve(&mut runs.write(), &run.run_id, clock());
                        last.set(format!("Approved {}", run.run_title));
                    },
                    on_reject: move |run: Run| {
                        set_status(&mut runs.write(), &run.run_id, RunStatus::Failed, clock());
                        last.set(format!("Rejected {}", run.run_title));
                    },
                    on_retry: move |run: Run| {
                        set_status(&mut runs.write(), &run.run_id, RunStatus::Running, clock());
                        last.set(format!("Retried {}", run.run_title));
                    },
                    on_run_now: move |_| {
                        let mut all = runs.write();
                        if let Some(queued) = all.iter().position(|r| r.run_status == RunStatus::Queued) {
                            let id = all[queued].run_id.clone();
                            set_status(&mut all, &id, RunStatus::Running, clock());
                        }
                        last.set("Run now pressed".to_string());
                    },
                    on_navigate: move |label: String| last.set(format!("Sidebar: {label}")),
                }
            }
            div { class: "gl-controls",
                button { r#type: "button", onclick: move |_| clock.set(clock() + MINUTE),
                    "Advance clock one minute"
                }
                span { "Last: {last()}" }
            }
        }
    }
}
