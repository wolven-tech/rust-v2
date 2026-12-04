//! SSR checks for the run handoff review: the main states render with the right
//! rows and names, and the pure rules (state, status, hand-off derivation) hold.

use dioxus::prelude::*;
use rv2_kit::screens::run_handoff_review::{
    Handoff, HandoffState, Lane, LaneKind, RunHandoffReview, RunStatus, RunStep, Task, TaskState,
    clamp_split, clock, connector_path, current_index, handoffs, run_status, task_state,
};

const BASE_MS: u64 = 1_795_219_200_000;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn lane(name: &str, role: &str, kind: LaneKind, mark: &str) -> Lane {
    Lane {
        name: name.into(),
        role: role.into(),
        kind,
        mark: mark.into(),
    }
}

fn lanes() -> Vec<Lane> {
    vec![
        lane("You", "owner", LaneKind::Person, "o"),
        lane("Planner", "splits the work", LaneKind::Agent, "a"),
        lane("Analyst", "finds causes", LaneKind::Agent, "a"),
        lane("Developer", "writes code", LaneKind::Agent, "a"),
        lane("QA", "runs checks", LaneKind::Tool, "t"),
        lane("Writer", "docs and notes", LaneKind::Agent, "a"),
        lane("Deploy", "ships", LaneKind::Tool, "t"),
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
        id: id.into(),
        name: name.into(),
        lane,
        state,
        output: output.into(),
        started_at: BASE_MS + minutes * 60_000,
        needs_approval: false,
        hands_to: hands_to.iter().map(|id| id.to_string()).collect(),
    }
}

/// Ten tasks in execution order. The check suite fails; the approval is task 7.
fn tasks() -> Vec<Task> {
    let mut list = vec![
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
    list[7].needs_approval = true;
    list
}

fn step(done: &[&str], active: &[&str], waiting: Option<&str>) -> RunStep {
    RunStep {
        done: done.iter().map(|id| id.to_string()).collect(),
        active: active.iter().map(|id| id.to_string()).collect(),
        waiting: waiting.map(str::to_string),
    }
}

fn steps() -> Vec<RunStep> {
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
    let mut list = Vec::new();
    for (i, id) in order.iter().enumerate() {
        let done: Vec<&str> = order[..i].to_vec();
        let waiting = (*id == "approve").then_some("approve");
        list.push(step(&done, &[id], waiting));
    }
    list.push(step(&order, &[], None));
    list
}

fn with_tasks_and_steps(f: impl FnOnce(Vec<Task>, Vec<RunStep>) -> Element) -> Element {
    f(tasks(), steps())
}

fn sample_at_approval() -> Element {
    with_tasks_and_steps(|tasks, steps| {
        rsx! {
            RunHandoffReview {
                title: "Ship the release fix",
                run_number: "R-1042",
                lanes: lanes(),
                tasks,
                request: Some("The request".to_string()),
                steps,
                step: Some(7),
            }
        }
    })
}

fn empty_run() -> Element {
    rsx! {
        RunHandoffReview {
            title: "Ship the release fix",
            run_number: "R-1042",
            lanes: lanes(),
            tasks: tasks(),
            empty: true,
        }
    }
}

fn loading_run() -> Element {
    rsx! {
        RunHandoffReview {
            title: "Ship the release fix",
            run_number: "R-1042",
            lanes: lanes(),
            tasks: tasks(),
            loading: true,
        }
    }
}

fn count(haystack: &str, needle: &str) -> usize {
    haystack.matches(needle).count()
}

#[test]
fn pinned_approval_step_renders_needs_you_on_the_top_row() {
    let html = render(sample_at_approval);
    assert!(html.contains("Needs you"), "flagged row carries the tag");
    assert!(
        html.contains("Approve: Approve release"),
        "approve names its task"
    );
    assert!(
        html.contains("Reject: Approve release"),
        "reject names its task"
    );
    assert!(
        html.contains("Ship the release fix"),
        "title is in the head"
    );
    assert!(html.contains("R-1042"), "run number is in the breadcrumb");
}

#[test]
fn seven_lanes_render_with_the_approval_on_the_owner_lane() {
    let html = render(sample_at_approval);
    assert_eq!(count(&html, "class=\"kit-rhr__lane\""), 7);
    let owner = html
        .find("data-kind=\"person\"")
        .expect("owner lane is a person");
    let approval = html
        .find("You, waiting for you: Approve release")
        .expect("approval task is named with its lane and state word");
    assert!(approval > owner, "approval sits in the owner's lane band");
}

#[test]
fn failed_handoff_row_reads_failed_in_its_accessible_name() {
    let html = render(sample_at_approval);
    assert!(
        html.contains("From QA, to Developer, Two failing checks, failed, 00:14 UTC, closed"),
        "row name carries lanes, output, state and time: {html}"
    );
    assert!(
        html.contains("data-state=\"failed\""),
        "failed task is marked in its lane"
    );
}

#[test]
fn list_rows_carry_a_state_column_and_a_waiting_row() {
    let html = render(sample_at_approval);
    assert!(
        html.contains("waiting for you"),
        "waiting row reads waiting for you"
    );
    assert!(
        html.contains("kit-rhr__col-state"),
        "state column is present for CSS to hide at phone width"
    );
    assert!(html.contains("Two tasks"), "split hand-offs are listed");
}

#[test]
fn empty_run_replaces_the_diagram_and_lists_no_rows() {
    let html = render(empty_run);
    assert!(
        html.contains("This run has not started."),
        "not-started note replaces the diagram"
    );
    assert!(!html.contains("kit-rhr__lane"), "no lanes are drawn");
    assert!(html.contains("No hand-offs yet."), "list is empty");
}

#[test]
fn loading_run_keeps_placeholders_and_sets_busy() {
    let html = render(loading_run);
    assert!(html.contains("aria-busy=\"true\""), "page announces busy");
    assert!(
        html.contains("kit-rhr__ph--lanes"),
        "diagram placeholder is shown"
    );
    assert_eq!(
        count(&html, "kit-rhr__ph--row"),
        4,
        "four row placeholders keep the list size"
    );
}

#[test]
fn approval_is_held_until_decided() {
    let steps = steps();
    let decisions: Vec<(String, bool)> = Vec::new();
    assert_eq!(run_status(&steps, 7, &decisions, false), RunStatus::Waiting);
    let approved = vec![("approve".to_string(), true)];
    assert_eq!(run_status(&steps, 7, &approved, false), RunStatus::Running);
}

#[test]
fn a_rejection_reads_rejected_and_the_downstream_task_does_not_run() {
    let steps = steps();
    let tasks = tasks();
    let rejected = vec![("approve".to_string(), false)];
    assert_eq!(run_status(&steps, 7, &rejected, false), RunStatus::Rejected);
    let publish = tasks
        .iter()
        .find(|t| t.id == "publish")
        .expect("publish exists");
    assert_eq!(
        task_state(publish, &steps, 7, &rejected),
        TaskState::Pending
    );
}

#[test]
fn stop_reads_stopped_whatever_the_step() {
    let steps = steps();
    assert_eq!(run_status(&steps, 3, &[], true), RunStatus::Stopped);
}

#[test]
fn shipped_once_the_last_step_has_no_active_task() {
    let steps = steps();
    assert_eq!(
        run_status(&steps, steps.len() - 1, &[], false),
        RunStatus::Shipped
    );
}

#[test]
fn rows_are_newest_first_and_only_the_newest_waiting_row_is_flagged() {
    let steps = steps();
    let tasks = tasks();
    let states: Vec<TaskState> = tasks
        .iter()
        .map(|t| task_state(t, &steps, 7, &[]))
        .collect();
    let rows: Vec<Handoff> = handoffs(&tasks, &states, &[], Some("The request"));
    assert!(
        rows.windows(2).all(|pair| pair[0].at >= pair[1].at),
        "newest first"
    );
    let flagged: Vec<&Handoff> = rows.iter().filter(|row| row.flagged).collect();
    assert_eq!(flagged.len(), 1, "one flagged row");
    assert_eq!(
        rows[0].what, "Approve release",
        "the flagged row is the top row"
    );
    assert_eq!(rows[0].state, HandoffState::WaitingForYou);
    assert_eq!(rows[1].what, "Notes draft");
    assert_eq!(rows[1].state, HandoffState::WaitingForYou);
    assert!(!rows[1].flagged);
}

#[test]
fn the_owner_request_is_the_oldest_row() {
    let steps = steps();
    let tasks = tasks();
    let states: Vec<TaskState> = tasks
        .iter()
        .map(|t| task_state(t, &steps, 7, &[]))
        .collect();
    let rows = handoffs(&tasks, &states, &[], Some("The request"));
    let last = rows.last().expect("rows exist");
    assert_eq!(last.key, "request");
    assert_eq!(last.from, 0);
    assert_eq!(last.to, 1);
}

#[test]
fn future_handoffs_are_absent_at_rest() {
    let steps = steps();
    let tasks = tasks();
    let states: Vec<TaskState> = tasks
        .iter()
        .map(|t| task_state(t, &steps, 7, &[]))
        .collect();
    let rows = handoffs(&tasks, &states, &[], None);
    assert!(
        !rows.iter().any(|row| row.what == "Notes live"),
        "publish has not started"
    );
    assert_eq!(rows.len(), 8, "eight hand-offs have started");
}

#[test]
fn an_approval_decision_turns_the_flagged_row_into_handed_over() {
    let steps = steps();
    let tasks = tasks();
    let decisions = vec![("approve".to_string(), true)];
    let states: Vec<TaskState> = tasks
        .iter()
        .map(|t| task_state(t, &steps, 7, &decisions))
        .collect();
    let rows = handoffs(&tasks, &states, &decisions, None);
    assert_eq!(rows[0].state, HandoffState::Approved);
    assert_eq!(HandoffState::Approved.word(), "handed over");
    assert!(!rows.iter().any(|row| row.flagged));
}

#[test]
fn a_pinned_step_before_the_approval_shows_no_approval_wait() {
    let steps = steps();
    assert_eq!(current_index(steps.len(), Some(3), 9), 3);
    assert_eq!(current_index(steps.len(), None, 99), steps.len() - 1);
    let tasks = tasks();
    let approval = &tasks[7];
    assert_eq!(task_state(approval, &steps, 3, &[]), TaskState::Pending);
}

#[test]
fn the_split_is_held_between_its_limits() {
    assert_eq!(clamp_split(0.0), 0.2);
    assert_eq!(clamp_split(1.0), 0.8);
    assert_eq!(clamp_split(0.5), 0.5);
}

#[test]
fn a_connector_leaves_the_right_edge_of_its_card() {
    let path = connector_path((1, 0), (2, 1));
    assert!(
        path.starts_with("M 284.0 "),
        "starts at the right edge of column 0: {path}"
    );
}

#[test]
fn clock_reads_utc_hours_and_minutes() {
    assert_eq!(clock(BASE_MS), "00:00");
    assert_eq!(clock(BASE_MS + 14 * 60_000), "00:14");
}
