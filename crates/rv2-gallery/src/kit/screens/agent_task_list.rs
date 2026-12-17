use crate::kit::screens::DAY;
use crate::kit::{Item, gallery_now};
use dioxus::prelude::*;
use rv2_kit::screens::agent_task_list::{
    AgentTaskList, Ask, AskKind, DecisionEntry, NewTaskLine, Progress, TaskEvent,
    TaskRecord as ListTask, TaskStep,
};

fn list_task(
    id: &str,
    title: &str,
    project: &str,
    state: Progress,
    (done, total): (usize, usize),
    asks: usize,
    is_done: bool,
) -> ListTask {
    ListTask {
        id: id.into(),
        entry_title: title.into(),
        project_name: project.into(),
        progress_state: state,
        status_phrase: None,
        step_records: (0..total)
            .map(|i| TaskStep {
                entry_label: format!("Step {}", i + 1),
                is_done: i < done,
            })
            .collect(),
        artifact_names: vec!["Summary.md".into()],
        pending_asks: (0..asks)
            .map(|i| Ask {
                id: format!("{id}-{i}"),
                question_text: "Send the draft to the client?".into(),
                ask_kind: AskKind::Approval,
            })
            .collect(),
        updated_at_ms: gallery_now() - if is_done { 2 * DAY } else { 600_000 },
        is_done,
        goal_text: Some("Ship the Q3 summary".into()),
        started_at_ms: None,
        decision_log: vec![DecisionEntry {
            question_text: "Tone?".into(),
            answer_text: "Plain".into(),
            at_ms: gallery_now() - DAY,
        }],
        event_log: Vec::new(),
    }
}

fn list_demo_task(
    id: &str,
    title: &str,
    project: &str,
    state: Progress,
    (done, total): (usize, usize),
    asks: usize,
) -> ListTask {
    let mut task = list_task(id, title, project, state, (done, total), asks, false);
    task.status_phrase = (state == Progress::Running).then(|| "In progress".to_string());
    task
}

fn demo_tasks() -> Vec<ListTask> {
    let mut lead = list_demo_task("t1", "Q3 summary", "Launch", Progress::Running, (2, 4), 1);
    lead.artifact_names = vec!["Q3 brief".into(), "Q3 figures.csv".into()];
    lead.event_log = vec![
        TaskEvent {
            at_ms: gallery_now() - 60_000,
            entry_text: "Asked to approve the client send".into(),
        },
        TaskEvent {
            at_ms: gallery_now() - 3_600_000,
            entry_text: "Drafted the brief from the figures".into(),
        },
        TaskEvent {
            at_ms: gallery_now() - 2 * DAY,
            entry_text: "Started the run".into(),
        },
    ];
    vec![
        lead,
        list_demo_task(
            "t2",
            "Pricing page copy",
            "Launch",
            Progress::Planning,
            (0, 3),
            0,
        ),
        list_demo_task("t3", "Launch email", "Launch", Progress::Running, (1, 3), 0),
        list_demo_task(
            "t4",
            "Onboarding checklist",
            "Launch",
            Progress::Paused,
            (2, 4),
            0,
        ),
        list_demo_task(
            "t5",
            "Candidate screen",
            "Hiring",
            Progress::Running,
            (1, 2),
            1,
        ),
        list_demo_task(
            "t6",
            "Interview plan",
            "Hiring",
            Progress::Paused,
            (0, 3),
            0,
        ),
        list_demo_task("t7", "Offer letter", "Hiring", Progress::Paused, (1, 2), 0),
        list_demo_task(
            "t8",
            "Competitor scan",
            "Research",
            Progress::Running,
            (3, 4),
            0,
        ),
        list_demo_task(
            "t9",
            "Survey readout",
            "Research",
            Progress::Paused,
            (2, 3),
            0,
        ),
    ]
}

#[component]
pub fn AgentTaskListDemo() -> Element {
    let mut tasks = use_signal(demo_tasks);
    let mut last = use_signal(|| "no callback yet".to_string());
    let projects = vec![
        "Launch".to_string(),
        "Hiring".to_string(),
        "Research".to_string(),
    ];
    rsx! {
        Item { slug: "agent-task-list", name: "AgentTaskList",
            div { style: "height: 720px; overflow: auto;",
                AgentTaskList {
                    task_records: tasks(),
                    project_names: projects.clone(),
                    initial_task_id: Some("t1".to_string()),
                    now_ms: gallery_now(),
                    on_select: move |id: String| last.set(format!("select {id}")),
                    on_create: move |new: NewTaskLine| {
                        last.set(format!("create {} in {}", new.entry_title, new.project_name));
                        let id = format!("n{}", tasks().len() + 1);
                        tasks.with_mut(|list| {
                            list.insert(0, list_task(&id, &new.entry_title, &new.project_name, Progress::Planning, (0, 0), 0, false));
                        });
                    },
                    on_open_decision: move |(task, ask): (String, Option<String>)| {
                        last.set(format!("decide {task} {}", ask.unwrap_or_default()));
                    },
                }
            }
            div { class: "gl-out", "data-out": "agent-task-list", "{last()}" }
        }
        Item { slug: "agent-task-list-empty", name: "AgentTaskList (empty)",
            div { style: "height: 640px; overflow: auto;",
                AgentTaskList {
                    project_names: projects.clone(),
                    is_empty: true,
                    now_ms: gallery_now(),
                }
            }
        }
        Item { slug: "agent-task-list-loading", name: "AgentTaskList (loading)",
            div { style: "height: 640px; overflow: auto;",
                AgentTaskList { project_names: projects, is_loading: true, now_ms: gallery_now() }
            }
        }
    }
}
