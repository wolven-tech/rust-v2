use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn RunProcessLanesDemo() -> Element {
    use rv2_kit::agents::run_process_lanes::{
        Lane, LaneKind, RunProcessLanes, RunStatus, Step, StepShape, StepStatus,
    };
    let mut last = use_signal(String::new);
    let lane = |id: &str, name: &str, kind: LaneKind, role: &str| Lane {
        id: id.into(),
        name: name.into(),
        kind,
        role: Some(role.into()),
        mark: None,
        color: None,
        description: None,
    };
    let lanes = vec![
        lane("approver", "Approver", LaneKind::Person, "Approves"),
        lane("planner", "Planner", LaneKind::Agent, "Plans"),
        lane("coder", "Coder", LaneKind::Agent, "Writes"),
        lane("tests", "Test runner", LaneKind::Tool, "CI"),
        lane("release", "Release bot", LaneKind::Agent, "Ships"),
    ];
    let step = |id: &str, lane: &str, title: &str, status: StepStatus| Step {
        id: id.into(),
        lane_id: lane.into(),
        title: title.into(),
        status,
        shape: StepShape::Step,
        after: None,
        duration_label: None,
        detail: None,
    };
    let mut steps = use_signal(|| {
        let mut start = step("start", "approver", "Brief received", StepStatus::Done);
        start.shape = StepShape::Start;
        let mut plan = step("plan", "planner", "Plan the change", StepStatus::Done);
        plan.detail = Some("Moves rounding into one helper and lists the three call sites.".into());
        let mut write = step("write", "coder", "Write the helper", StepStatus::Done);
        write.duration_label = Some("3m 41s".into());
        let mut run = step("run", "tests", "Run tests", StepStatus::Running);
        run.detail = Some("412 of 438 cases passed so far.".into());
        let mut approve = step("approve", "approver", "Approve deploy", StepStatus::Waiting);
        approve.shape = StepShape::Approval;
        approve.after = Some(vec!["run".into()]);
        approve.detail = Some("Covers the rounding change and the changelog line.".into());
        let mut ship = step("ship", "release", "Ship build", StepStatus::Queued);
        ship.after = Some(vec!["approve".into()]);
        let mut legacy = step("legacy", "coder", "Legacy cleanup", StepStatus::Skipped);
        legacy.after = Some(vec!["write".into()]);
        let mut finish = step("finish", "release", "Published", StepStatus::Queued);
        finish.shape = StepShape::Finish;
        finish.after = Some(vec!["ship".into()]);
        vec![start, plan, write, run, approve, ship, legacy, finish]
    });
    let current = steps();
    let run_status = if current.iter().any(|s| s.status == StepStatus::Waiting) {
        RunStatus::Waiting
    } else {
        RunStatus::Running
    };
    rsx! {
        Item { slug: "run-process-lanes", name: "RunProcessLanes",
            RunProcessLanes {
                run_title: "Ship the invoice rounding fix",
                lanes,
                steps: current,
                run_status,
                on_select: move |step: Option<Step>| {
                    last.set(match step {
                        Some(step) => format!("open {}", step.title),
                        None => "closed".to_string(),
                    });
                },
                on_approve: move |step: Step| {
                    steps.with_mut(|list| {
                        for item in list.iter_mut() {
                            if item.id == step.id {
                                item.status = StepStatus::Done;
                            }
                            if item.id == "ship" {
                                item.status = StepStatus::Running;
                            }
                        }
                    });
                    last.set(format!("approved {}", step.title));
                },
                on_reject: move |step: Step| {
                    last.set(format!("rejected {}", step.title));
                },
            }
            div { class: "gl-out", "data-out": "run-process-lanes", "{last()}" }
        }
    }
}
