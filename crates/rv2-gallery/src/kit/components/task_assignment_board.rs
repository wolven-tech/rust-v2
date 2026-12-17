use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn TaskAssignmentBoardDemo() -> Element {
    use rv2_kit::components::task_assignment_board::{
        AssignMode, Proposal, TaskAssignmentBoard, WorkItem, Worker,
    };
    let mut last = use_signal(String::new);
    let mut mode = use_signal(|| AssignMode::Manual);
    let workers = vec![
        Worker {
            worker_id: "w1".into(),
            worker_name: "Model A".into(),
            worker_model_name: Some("model A".into()),
            worker_avatar: None,
            busy_minutes: 25.0,
            cost_per_minute: 0.02,
        },
        Worker {
            worker_id: "w2".into(),
            worker_name: "Model B".into(),
            worker_model_name: None,
            worker_avatar: None,
            busy_minutes: 5.0,
            cost_per_minute: 0.05,
        },
        Worker {
            worker_id: "w3".into(),
            worker_name: "Model C".into(),
            worker_model_name: Some("model C".into()),
            worker_avatar: None,
            busy_minutes: 0.0,
            cost_per_minute: 0.03,
        },
        Worker {
            worker_id: "w4".into(),
            worker_name: "Model D".into(),
            worker_model_name: None,
            worker_avatar: None,
            busy_minutes: 0.0,
            cost_per_minute: 0.04,
        },
    ];
    let work = vec![
        WorkItem {
            work_id: "k1".into(),
            work_title: "Summarise calls".into(),
            estimate_minutes: 10.0,
            required_tools: vec![],
            assigned_worker_id: None,
        },
        WorkItem {
            work_id: "k2".into(),
            work_title: "Draft reply".into(),
            estimate_minutes: 20.0,
            required_tools: vec![],
            assigned_worker_id: Some("w1".into()),
        },
        WorkItem {
            work_id: "k3".into(),
            work_title: "Tag new leads".into(),
            estimate_minutes: 15.0,
            required_tools: vec![],
            assigned_worker_id: None,
        },
        WorkItem {
            work_id: "k4".into(),
            work_title: "Check invoices".into(),
            estimate_minutes: 8.0,
            required_tools: vec![],
            assigned_worker_id: Some("w2".into()),
        },
        WorkItem {
            work_id: "k5".into(),
            work_title: "Send weekly recap".into(),
            estimate_minutes: 12.0,
            required_tools: vec![],
            assigned_worker_id: None,
        },
        WorkItem {
            work_id: "k6".into(),
            work_title: "Reconcile refunds".into(),
            estimate_minutes: 18.0,
            required_tools: vec!["CRM".into(), "Sheets".into()],
            assigned_worker_id: Some("w3".into()),
        },
        WorkItem {
            work_id: "k7".into(),
            work_title: "Triage support inbox".into(),
            estimate_minutes: 9.0,
            required_tools: vec![],
            assigned_worker_id: None,
        },
        WorkItem {
            work_id: "k8".into(),
            work_title: "Update pricing page".into(),
            estimate_minutes: 14.0,
            required_tools: vec![],
            assigned_worker_id: Some("w1".into()),
        },
        WorkItem {
            work_id: "k9".into(),
            work_title: "Export ledger".into(),
            estimate_minutes: 6.0,
            required_tools: vec![],
            assigned_worker_id: Some("w3".into()),
        },
        WorkItem {
            work_id: "k10".into(),
            work_title: "Draft follow-up".into(),
            estimate_minutes: 7.0,
            required_tools: vec![],
            assigned_worker_id: None,
        },
    ];
    rsx! {
        Item { slug: "task-assignment-board", name: "TaskAssignmentBoard",
            TaskAssignmentBoard {
                worker_list: workers,
                work_items: work,
                assignment_mode: Some(mode()),
                on_mode_change: move |m: AssignMode| {
                    last.set(format!("mode {m:?}"));
                    mode.set(m);
                },
                on_assign: move |(w, who): (String, Option<String>)| last.set(format!("assign {w} to {}", who.unwrap_or("nobody".into()))),
                proposed_assignment: Some(Proposal { work_id: "k1".into(), worker_id: "w2".into() }),
                clock_minutes: 30.0,
            }
            div { class: "gl-out", "data-out": "task-assignment-board", "{last()}" }
        }
    }
}
