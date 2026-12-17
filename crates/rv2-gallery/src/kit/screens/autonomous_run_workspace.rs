use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;
use rv2_kit::screens::autonomous_run_workspace::{
    ActivityEntry, Approval, AutonomousRunWorkspace, CallState as RunCallState, DraftRecord,
    FactRow, FileEntry, FileKind, Risk, RunRecord as AutoRun, RunState as AutoState, RunStep,
    StepPhase, ToolCall,
};

fn run_step(id: &str, title: &str, phase: StepPhase, approval: bool) -> RunStep {
    RunStep {
        id: id.into(),
        entry_title: title.into(),
        detail_text: None,
        tool_name: "Docs".into(),
        step_phase: phase,
        tool_call_list: if phase == StepPhase::Done {
            vec![ToolCall {
                entry_name: "docs.search".into(),
                summary: "query: renewals".into(),
                args_data: "{\"q\":\"renewals\"}".into(),
                result_data: Some("3 results".into()),
                duration_ms: 480,
                call_state: RunCallState::Done,
            }]
        } else {
            Vec::new()
        },
        approval_request: approval.then(|| Approval {
            entry_title: "Send the renewal email".into(),
            entry_description: "Sends one email to a customer.".into(),
            risk_level: Risk::High,
            fact_rows: vec![FactRow {
                entry_label: "To".into(),
                entry_value: "ops@harbor.example".into(),
            }],
        }),
    }
}

fn workspace_steps() -> Vec<RunStep> {
    let mut collect = run_step("p1", "Collect renewals", StepPhase::Running, false);
    collect.tool_call_list = vec![
        ToolCall {
            entry_name: "crm.list".into(),
            summary: "status: due".into(),
            args_data: "{\"due\":\"march\"}".into(),
            result_data: Some("14 accounts".into()),
            duration_ms: 910,
            call_state: RunCallState::Done,
        },
        ToolCall {
            entry_name: "docs.search".into(),
            summary: "query: renewals".into(),
            args_data: "{\"q\":\"renewals\"}".into(),
            result_data: None,
            duration_ms: 0,
            call_state: RunCallState::Running,
        },
    ];
    vec![
        collect,
        run_step("p2", "Draft the reminder", StepPhase::Pending, false),
        run_step("p3", "Check the terms", StepPhase::Pending, false),
        run_step("p4", "Send the email", StepPhase::Pending, false),
        run_step("p5", "Log the send", StepPhase::Pending, false),
    ]
}

fn renewal_steps(waiting: bool) -> Vec<RunStep> {
    vec![
        run_step("p1", "Collect renewals", StepPhase::Done, false),
        run_step("p2", "Draft the reminder", StepPhase::Done, false),
        run_step(
            "p3",
            "Send the email",
            if waiting {
                StepPhase::Waiting
            } else {
                StepPhase::Pending
            },
            true,
        ),
        run_step("p4", "Log the send", StepPhase::Pending, false),
    ]
}

fn renewal_draft() -> DraftRecord {
    DraftRecord {
        original_text: "Hi Harbor, your renewal is due soon. Reply to confirm the plan. Tell us about seats. Thanks for staying. Team Ops.".into(),
        suggested_text: "Hi Harbor, your renewal is due on 30 March. Reply by Friday to confirm the plan. Tell us about new seats. Thanks for staying with us. Team Harbor Ops.".into(),
        entry_label: Some("Reminder email · 9 changes".into()),
    }
}

fn renewal_files() -> Vec<FileEntry> {
    vec![
        FileEntry {
            name: "renewals.csv".into(),
            kind: FileKind::Sheet,
            body: "name,due\nHarbor,30 Mar".into(),
        },
        FileEntry {
            name: "reminder.md".into(),
            kind: FileKind::Document,
            body: "Hi Harbor, your renewal is due on 30 March.".into(),
        },
        FileEntry {
            name: "terms.md".into(),
            kind: FileKind::Document,
            body: "Renewal terms: 12 months, same seats.".into(),
        },
    ]
}

#[component]
pub fn AutonomousRunWorkspaceDemo() -> Element {
    let mut last = use_signal(|| "no callback yet".to_string());
    let now = gallery_now();
    let run = AutoRun {
        id: "run-7".into(),
        entry_title: "Renewal reminders".into(),
        agent_name: "Ada".into(),
        started_at_ms: NOW_MS - 192_000,
        run_state: AutoState::Running,
        elapsed_seconds: 192,
        use_count: 3,
        cost_label: "$0.18".into(),
        activity_list: vec![ActivityEntry {
            at_ms: NOW_MS - 15_000,
            entry_text: "Step 1, collect renewals: 2 tool calls, 0.9 s".into(),
        }],
    };
    rsx! {
        Item { slug: "autonomous-run-workspace", name: "AutonomousRunWorkspace",
            div { class: "gl-canvas", style: "height: 720px; overflow: auto; padding: 0;",
                AutonomousRunWorkspace {
                    run_record: Some(run.clone()),
                    step_list: workspace_steps(),
                    draft_record: Some(renewal_draft()),
                    file_map: renewal_files(),
                    app_mark_list: vec!["M".to_string(), "D".to_string(), "C".to_string()],
                    clock_ms: Some(now),
                    on_approve: move |id: String| last.set(format!("approve {id}")),
                    on_deny: move |id: String| last.set(format!("deny {id}")),
                    on_accept_draft: move |_: ()| last.set("accept draft".to_string()),
                    on_reject_draft: move |_: ()| last.set("reject draft".to_string()),
                    on_stop: move |_: ()| last.set("stop".to_string()),
                    on_done: move |_: ()| last.set("done".to_string()),
                }
            }
            div { class: "gl-out", "data-out": "autonomous-run-workspace", "{last()}" }
        }
        Item { slug: "autonomous-run-workspace-simulated", name: "AutonomousRunWorkspace (simulated)",
            div {
                AutonomousRunWorkspace {
                    run_record: Some(AutoRun { run_state: AutoState::Running, ..run.clone() }),
                    step_list: renewal_steps(false),
                    draft_record: Some(renewal_draft()),
                    file_map: renewal_files(),
                    clock_ms: Some(now),
                    auto_play: true,
                    on_approve: move |id: String| last.set(format!("approve {id}")),
                    on_deny: move |id: String| last.set(format!("deny {id}")),
                    on_accept_draft: move |_: ()| last.set("accept draft".to_string()),
                    on_reject_draft: move |_: ()| last.set("reject draft".to_string()),
                    on_stop: move |_: ()| last.set("stop".to_string()),
                    on_done: move |_: ()| last.set("done".to_string()),
                }
            }
            div { class: "gl-out", "data-out": "autonomous-run-workspace-simulated", "{last()}" }
        }
        Item { slug: "autonomous-run-workspace-plan", name: "AutonomousRunWorkspace (plan)",
            div {
                AutonomousRunWorkspace {
                    run_record: Some(AutoRun { run_state: AutoState::Running, ..run.clone() }),
                    step_list: vec![
                        run_step("s0", "Fetch the list", StepPhase::Done, false),
                        run_step("s1", "Collect renewals", StepPhase::Pending, false),
                        run_step("s2", "Draft the reminder", StepPhase::Pending, false),
                    ],
                    clock_ms: Some(now),
                }
            }
        }
        Item { slug: "autonomous-run-workspace-empty", name: "AutonomousRunWorkspace (empty)",
            AutonomousRunWorkspace { is_empty: true, clock_ms: Some(now) }
        }
        Item { slug: "autonomous-run-workspace-loading", name: "AutonomousRunWorkspace (loading)",
            AutonomousRunWorkspace { is_loading: true, clock_ms: Some(now) }
        }
    }
}
