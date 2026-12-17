//! Gallery demo for the run handoff review. The sample run plays from the first
//! step and holds at the approval; Approve and Reject answer it, and the toggles
//! pin the run to its rest step, empty it, or load it.

use dioxus::prelude::*;
use rv2_kit::screens::run_handoff_review::{
    Lane, LaneKind, RunHandoffReview, RunStep, Task, TaskState,
};

const RUN_START_MS: u64 = 1_795_219_200_000;

/// The step where the sample run rests at its approval.
const APPROVAL_STEP: usize = 7;

fn lane(name: &str, role: &str, kind: LaneKind, mark: &str) -> Lane {
    Lane {
        name: name.to_string(),
        role: role.to_string(),
        kind,
        mark: mark.to_string(),
    }
}

fn demo_lanes() -> Vec<Lane> {
    vec![
        lane("You", "owner", LaneKind::Person, "◉"),
        lane("Planner", "splits the work", LaneKind::Agent, "◇"),
        lane("Analyst", "finds causes", LaneKind::Agent, "◇"),
        lane("Developer", "writes code", LaneKind::Agent, "◇"),
        lane("QA", "runs checks", LaneKind::Tool, "▢"),
        lane("Writer", "docs and notes", LaneKind::Agent, "◇"),
        lane("Deploy", "ships", LaneKind::Tool, "▢"),
    ]
}

fn task(
    id: &str,
    name: &str,
    lane: usize,
    state: TaskState,
    output: &str,
    minutes: u64,
    hands_to: &[&str],
) -> Task {
    Task {
        id: id.to_string(),
        name: name.to_string(),
        lane,
        state,
        output: output.to_string(),
        started_at: RUN_START_MS + minutes * 60_000,
        needs_approval: false,
        hands_to: hands_to.iter().map(|id| id.to_string()).collect(),
    }
}

/// Ten tasks in execution order. The check suite fails once and the run goes
/// back through a patch before the approval.
fn demo_tasks() -> Vec<Task> {
    let mut tasks = vec![
        task(
            "split",
            "Split into subtasks",
            1,
            TaskState::Pending,
            "Two tasks",
            0,
            &["draft", "investigate"],
        ),
        task(
            "investigate",
            "Investigate the cause",
            2,
            TaskState::Pending,
            "Root cause",
            4,
            &["patch"],
        ),
        task(
            "patch",
            "Patch the defect",
            3,
            TaskState::Pending,
            "Patch",
            9,
            &["checks"],
        ),
        task(
            "checks",
            "Run the check suite",
            4,
            TaskState::Failed,
            "Two failing checks",
            14,
            &["update"],
        ),
        task(
            "update",
            "Update the old checks",
            3,
            TaskState::Pending,
            "Patch v2",
            18,
            &["rerun"],
        ),
        task(
            "rerun",
            "Rerun the checks",
            4,
            TaskState::Pending,
            "Approve release",
            23,
            &["approve"],
        ),
        task(
            "draft",
            "Draft release notes",
            5,
            TaskState::Pending,
            "Notes draft",
            21,
            &["approve"],
        ),
        task(
            "approve",
            "Approve release",
            0,
            TaskState::Pending,
            "Release approved",
            24,
            &["publish"],
        ),
        task(
            "publish",
            "Publish notes",
            5,
            TaskState::Pending,
            "Notes live",
            25,
            &["ship"],
        ),
        task(
            "ship",
            "Ship to production",
            6,
            TaskState::Pending,
            "Release live",
            27,
            &[],
        ),
    ];
    tasks[7].needs_approval = true;
    tasks
}

fn run_step(done: &[&str], active: &str, waiting: Option<&str>) -> RunStep {
    RunStep {
        done: done.iter().map(|id| id.to_string()).collect(),
        active: vec![active.to_string()],
        waiting: waiting.map(str::to_string),
    }
}

/// One step per task in order, then a final step with nothing active. The approval
/// step holds the run until a decision is made.
fn demo_steps() -> Vec<RunStep> {
    let order = [
        "split",
        "investigate",
        "patch",
        "checks",
        "update",
        "rerun",
        "draft",
        "approve",
        "publish",
        "ship",
    ];
    let mut steps: Vec<RunStep> = order
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let waiting = (*id == "approve").then_some("approve");
            run_step(&order[..i], id, waiting)
        })
        .collect();
    steps.push(RunStep {
        done: order.iter().map(|id| id.to_string()).collect(),
        active: Vec::new(),
        waiting: None,
    });
    steps
}

#[component]
pub fn RunHandoffReviewDemo() -> Element {
    let mut pinned = use_signal(|| false);
    let mut empty = use_signal(|| false);
    let mut loading = use_signal(|| false);
    let mut last_decision = use_signal(|| String::from("No decision yet."));

    let step = pinned().then_some(APPROVAL_STEP);

    rsx! {
        section { class: "gl-demo", "aria-label": "Run handoff review demo",
            div { class: "gl-demo__toggles",
                button {
                    r#type: "button",
                    "aria-pressed": if pinned() { "true" } else { "false" },
                    onclick: move |_| pinned.set(!pinned()),
                    "Pin to the rest step"
                }
                button {
                    r#type: "button",
                    "aria-pressed": if empty() { "true" } else { "false" },
                    onclick: move |_| empty.set(!empty()),
                    "Not started"
                }
                button {
                    r#type: "button",
                    "aria-pressed": if loading() { "true" } else { "false" },
                    onclick: move |_| loading.set(!loading()),
                    "Loading"
                }
            }
            p { class: "gl-demo__note", role: "status", "{last_decision}" }
            RunHandoffReview {
                title: "Ship the release fix",
                run_number: "R-1042",
                lanes: demo_lanes(),
                tasks: demo_tasks(),
                request: Some("The request".to_string()),
                steps: demo_steps(),
                step: step,
                empty: empty(),
                loading: loading(),
                workspace: "Release desk",
                on_approve: move |task: Task| {
                    last_decision.set(format!("Approved: {}", task.name));
                },
                on_reject: move |task: Task| {
                    last_decision.set(format!("Rejected: {}", task.name));
                },
                on_stop: move |_| {
                    last_decision.set(String::from("Run stopped."));
                },
                on_navigate: move |label: String| {
                    last_decision.set(format!("Went to {label}."));
                },
            }
        }
    }
}
