use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::autonomous_run_workspace::{
    Approval, AutonomousRunWorkspace, CallState, FactRow, Risk, RunRecord, RunState, RunStep,
    StepPhase, ToolCall, elapsed_text, in_plan_order, simulate, waiting_text,
};

#[test]
fn plan_order_keeps_the_persons_order_and_appends_unnamed_steps() {
    let step = |id: &str| run_step(id, id, StepPhase::Pending, false);
    let steps = vec![step("a"), step("b"), step("c")];
    let keys = vec!["c".to_string(), "a".to_string()];
    let ids: Vec<String> = in_plan_order(&steps, Some(&keys))
        .into_iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(ids, vec!["c", "a", "b"]);
    let host: Vec<String> = in_plan_order(&steps, None)
        .into_iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(host, vec!["a", "b", "c"]);
}

pub(crate) fn approval(title: &str) -> Approval {
    Approval {
        entry_title: title.to_string(),
        entry_description: "Sends one email to a customer.".to_string(),
        risk_level: Risk::High,
        fact_rows: vec![FactRow {
            entry_label: "To".to_string(),
            entry_value: "ops@harbor.example".to_string(),
        }],
    }
}

fn run_step(id: &str, title: &str, phase: StepPhase, with_approval: bool) -> RunStep {
    RunStep {
        id: id.to_string(),
        entry_title: title.to_string(),
        detail_text: None,
        tool_name: "Docs".to_string(),
        step_phase: phase,
        tool_call_list: vec![ToolCall {
            entry_name: "docs.search".to_string(),
            summary: "query: renewals".to_string(),
            args_data: "{}".to_string(),
            result_data: None,
            duration_ms: 480,
            call_state: CallState::Done,
        }],
        approval_request: with_approval.then(|| approval("Send the renewal email")),
    }
}

fn live_run(started_at_ms: u64, run_state: RunState, elapsed_seconds: u64) -> RunRecord {
    RunRecord {
        id: "run-7".to_string(),
        entry_title: "Renewal reminders".to_string(),
        agent_name: "Ada".to_string(),
        started_at_ms,
        run_state,
        elapsed_seconds,
        use_count: 3,
        cost_label: "$0.18".to_string(),
        activity_list: Vec::new(),
    }
}

#[test]
fn simulation_finishes_steps_in_order_and_holds_the_step_it_is_on() {
    let steps = vec![
        run_step("a", "Collect", StepPhase::Pending, false),
        run_step("b", "Send", StepPhase::Pending, true),
        run_step("c", "Log", StepPhase::Pending, false),
    ];
    let phases = |out: Vec<RunStep>| out.iter().map(|s| s.step_phase).collect::<Vec<_>>();
    assert_eq!(
        phases(simulate(&steps, 1, StepPhase::Waiting)),
        vec![StepPhase::Done, StepPhase::Waiting, StepPhase::Pending]
    );
    assert_eq!(
        phases(simulate(&steps, 3, StepPhase::Running)),
        vec![StepPhase::Done, StepPhase::Done, StepPhase::Done]
    );
    assert_eq!(
        phases(simulate(&steps, 0, StepPhase::Running)),
        vec![StepPhase::Running, StepPhase::Pending, StepPhase::Pending]
    );
}

#[test]
fn live_text_names_only_a_step_that_is_waiting() {
    let pending = vec![run_step("p", "Send", StepPhase::Pending, true)];
    assert_eq!(waiting_text(&pending), "");
    let waiting = vec![run_step("w", "Send", StepPhase::Waiting, true)];
    assert_eq!(
        waiting_text(&waiting),
        "Waiting for your approval: Send the renewal email"
    );
}

#[test]
fn elapsed_counts_from_the_host_start_and_falls_back_without_one() {
    let start = 1_795_000_000_000u64;
    let live = live_run(start, RunState::Waiting, 0);
    assert_eq!(elapsed_text(&live, start + 192_000), "3:12");
    let unset = live_run(0, RunState::Waiting, 192);
    assert_eq!(elapsed_text(&unset, 1_795_219_200_000), "3:12");
    let finished = live_run(start, RunState::Done, 65);
    assert_eq!(elapsed_text(&finished, start + 900_000), "1:05");
}

fn waiting_app() -> Element {
    rsx! {
        AutonomousRunWorkspace {
            run_record: Some(live_run(0, RunState::Waiting, 0)),
            step_list: vec![
                run_step("p1", "Collect renewals", StepPhase::Done, false),
                run_step("p3", "Send the email", StepPhase::Waiting, true),
            ],
            clock_ms: Some(1_795_219_200_000),
        }
    }
}

#[test]
fn approval_card_shows_for_the_waiting_step_without_a_selection() {
    let html = render(waiting_app);
    assert!(html.contains("Approve: Send the renewal email"));
    assert!(html.contains("Deny: Send the renewal email"));
    assert!(!html.contains("Nothing needs you yet"));
}

fn pending_approval_app() -> Element {
    rsx! {
        AutonomousRunWorkspace {
            run_record: Some(live_run(0, RunState::Running, 0)),
            step_list: vec![run_step("p3", "Send the email", StepPhase::Pending, true)],
            clock_ms: Some(1_795_219_200_000),
        }
    }
}

#[test]
fn approval_on_a_step_that_has_not_started_is_not_asked_for_yet() {
    let html = render(pending_approval_app);
    assert!(html.contains("Nothing needs you yet"));
    assert!(!html.contains("Approve: Send the renewal email"));
}
