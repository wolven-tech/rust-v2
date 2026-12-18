use crate::kit::{Item, gallery_now};
use dioxus::prelude::*;
use rv2_kit::screens::agent_task_board::{
    AgentRecord, AgentTaskBoard, BoardView, NewTask, StepRecord, TaskRecord, TaskState,
};

#[component]
pub fn AgentTaskBoardDemo() -> Element {
    let now = gallery_now();
    let mut tasks = use_signal(|| {
        vec![
            demo_task(
                "t1",
                "Reconcile Q3 invoices",
                TaskState::Waiting,
                "ada",
                None,
            ),
            demo_task(
                "t2",
                "Send the vendor reminder",
                TaskState::Failed,
                "lin",
                None,
            ),
            demo_task(
                "t3",
                "Summarise support tickets",
                TaskState::Running,
                "ada",
                Some(now - 252_000),
            ),
            demo_task("t4", "Draft the board memo", TaskState::Done, "sam", None),
            demo_task(
                "t5",
                "Refresh the price list",
                TaskState::Stopped,
                "lin",
                None,
            ),
        ]
    });
    let mut last = use_signal(|| "no callback yet".to_string());
    let mut last_empty = use_signal(|| "no callback yet".to_string());
    let mut set_state = move |id: String, state: TaskState| {
        tasks.with_mut(|list| {
            if let Some(task) = list.iter_mut().find(|t| t.id == id) {
                task.task_state = state;
            }
        });
    };
    rsx! {
        Item { slug: "agent-task-board", name: "AgentTaskBoard",
            div { style: "height: 640px; overflow: auto;",
                AgentTaskBoard {
                    tasks: tasks(),
                    agents: demo_agents(),
                    initial_task_id: Some("t1".to_string()),
                    clock_ms: Some(now),
                    on_approve: move |task: TaskRecord| {
                        last.set(format!("approve {}", task.id));
                        set_state(task.id, TaskState::Running);
                    },
                    on_reject: move |task: TaskRecord| {
                        last.set(format!("reject {}", task.id));
                        set_state(task.id, TaskState::Stopped);
                    },
                    on_retry: move |task: TaskRecord| {
                        last.set(format!("retry {}", task.id));
                        set_state(task.id, TaskState::Running);
                    },
                    on_open: move |task: TaskRecord| last.set(format!("open {}", task.id)),
                    on_create: move |new: NewTask| {
                        last.set(format!("create {} by {}", new.description, new.agent_id));
                        let id = format!("n{}", tasks().len() + 1);
                        tasks.with_mut(|list| {
                            list.insert(0, demo_task(&id, &new.description, TaskState::Running, &new.agent_id, Some(now)));
                        });
                    },
                }
            }
            div { class: "gl-out", "data-out": "agent-task-board", "{last()}" }
            p { "Read only: no New task, no panel actions. Clicking a card reports it." }
            div { style: "height: 640px; overflow: auto;",
                AgentTaskBoard {
                    tasks: tasks(),
                    agents: demo_agents(),
                    clock_ms: Some(now),
                    read_only: true,
                    on_open: move |task: TaskRecord| last.set(format!("open {} (read only)", task.id)),
                }
            }
            p { "Bare list for a host with its own counts: host wording for each state, the agent in the row, and the time since the last change. Click or Enter reports the task; J and K only move focus." }
            div { style: "height: 360px; overflow: auto;",
                AgentTaskBoard {
                    tasks: host_tasks(now),
                    agents: demo_agents(),
                    initial_view: BoardView::List,
                    clock_ms: Some(now),
                    read_only: true,
                    bare: true,
                    show_agent: true,
                    time_since: true,
                    on_open: move |task: TaskRecord| last.set(format!("open {} (bare)", task.id)),
                }
            }
        }
        Item { slug: "agent-task-board-empty", name: "AgentTaskBoard (empty)",
            div { style: "height: 640px; overflow: auto;",
                AgentTaskBoard {
                    agents: demo_agents(),
                    is_empty: true,
                    clock_ms: Some(now),
                    on_create: move |new: NewTask| last_empty.set(format!("create {} by {}", new.description, new.agent_id)),
                }
            }
            div { class: "gl-out", "data-out": "agent-task-board-empty", "{last_empty()}" }
        }
        Item { slug: "agent-task-board-loading", name: "AgentTaskBoard (loading)",
            div { style: "height: 640px; overflow: auto;",
                AgentTaskBoard { agents: demo_agents(), is_loading: true, clock_ms: Some(now) }
            }
            div { class: "gl-out", "data-out": "agent-task-board-loading", "callbacks are off while loading" }
        }
    }
}

fn demo_task(
    id: &str,
    title: &str,
    state: TaskState,
    agent: &str,
    started: Option<u64>,
) -> TaskRecord {
    TaskRecord {
        id: id.to_string(),
        entry_title: title.to_string(),
        entry_description: Some(
            "Pull the Q3 figures and check them against the ledger.".to_string(),
        ),
        agent_id: agent.to_string(),
        task_state: state,
        state_label: None,
        updated_at: None,
        started_at: started,
        elapsed_seconds: Some(252),
        source_count: Some(4),
        tool_count: Some(3),
        step_records: vec![
            StepRecord {
                entry_label: "Read the spreadsheet".to_string(),
                time_label: Some("0:04".to_string()),
            },
            StepRecord {
                entry_label: "Compare with the ledger".to_string(),
                time_label: Some("1:12".to_string()),
            },
        ],
    }
}

fn demo_agents() -> Vec<AgentRecord> {
    vec![
        AgentRecord {
            id: "ada".into(),
            entry_name: "Ada".into(),
            identity_hue_token: Some("ok".into()),
        },
        AgentRecord {
            id: "lin".into(),
            entry_name: "Lin".into(),
            identity_hue_token: Some("accent".into()),
        },
        AgentRecord {
            id: "sam".into(),
            entry_name: "Sam".into(),
            identity_hue_token: None,
        },
    ]
}

fn host_tasks(now: u64) -> Vec<TaskRecord> {
    let labelled =
        |id: &str, title: &str, state: TaskState, agent: &str, label: &str, minutes: u64| {
            let mut task = demo_task(id, title, state, agent, None);
            task.state_label = Some(label.to_string());
            task.updated_at = Some(now.saturating_sub(minutes * 60_000));
            task
        };
    vec![
        labelled(
            "h1",
            "Approve the onboarding design",
            TaskState::Waiting,
            "ada",
            "Needs approval",
            4,
        ),
        labelled(
            "h2",
            "Build the import step",
            TaskState::Running,
            "lin",
            "Building",
            12,
        ),
        labelled(
            "h3",
            "Review the release notes",
            TaskState::Done,
            "sam",
            "Reviewed",
            190,
        ),
    ]
}
