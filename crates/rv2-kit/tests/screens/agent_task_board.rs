use crate::NOW;
use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::agent_task_board::{
    AgentRecord, AgentTaskBoard, BoardView, StepRecord, TaskAction, TaskColumn, TaskRecord,
    TaskState, TaskTab, actions_for, announcement, duration_text, filter_by_agent, live_seconds,
    new_task_ready, step_index, tab_counts, visible_order,
};
use rv2_kit::screens::agent_task_list::{count_text, day_label};
use rv2_kit::screens::agent_tool_explorer::clock_text as tool_clock_text;

fn task(id: &str, state: TaskState, agent: &str) -> TaskRecord {
    TaskRecord {
        id: id.to_string(),
        entry_title: format!("Task {id}"),
        entry_description: Some("Pull the figures".to_string()),
        agent_id: agent.to_string(),
        task_state: state,
        state_label: None,
        updated_at: None,
        started_at: None,
        elapsed_seconds: Some(125),
        source_count: Some(3),
        tool_count: Some(2),
        step_records: vec![StepRecord {
            entry_label: "Read the sheet".to_string(),
            time_label: Some("0:04".to_string()),
        }],
    }
}

fn board_tasks() -> Vec<TaskRecord> {
    vec![
        task("t1", TaskState::Waiting, "ada"),
        task("t2", TaskState::Failed, "lin"),
        task("t3", TaskState::Running, "ada"),
        task("t4", TaskState::Done, "lin"),
        task("t5", TaskState::Stopped, "ada"),
    ]
}

fn board_agents() -> Vec<AgentRecord> {
    vec![
        AgentRecord {
            id: "ada".to_string(),
            entry_name: "Ada".to_string(),
            identity_hue_token: Some("ok".to_string()),
        },
        AgentRecord {
            id: "lin".to_string(),
            entry_name: "Lin".to_string(),
            identity_hue_token: None,
        },
    ]
}

fn board_app() -> Element {
    rsx! {
        AgentTaskBoard {
            tasks: board_tasks(),
            agents: board_agents(),
            clock_ms: Some(NOW),
        }
    }
}

fn empty_board_app() -> Element {
    rsx! {
        AgentTaskBoard {
            agents: board_agents(),
            is_empty: true,
        }
    }
}

fn open_waiting_app() -> Element {
    rsx! {
        AgentTaskBoard {
            tasks: board_tasks(),
            agents: board_agents(),
            initial_task_id: Some("t1".to_string()),
            initial_view: BoardView::List,
            clock_ms: Some(NOW),
        }
    }
}

#[test]
fn waiting_task_offers_approve_and_reject_only() {
    assert_eq!(
        actions_for(TaskState::Waiting),
        vec![TaskAction::Approve, TaskAction::Reject]
    );
}

#[test]
fn failed_task_offers_retry_and_running_or_done_offers_open() {
    assert_eq!(actions_for(TaskState::Failed), vec![TaskAction::Retry]);
    assert_eq!(actions_for(TaskState::Running), vec![TaskAction::Open]);
    assert_eq!(actions_for(TaskState::Done), vec![TaskAction::Open]);
}

#[test]
fn waiting_and_failed_are_needs_you_and_stopped_is_done() {
    assert_eq!(TaskState::Waiting.column(), TaskColumn::NeedsYou);
    assert_eq!(TaskState::Failed.column(), TaskColumn::NeedsYou);
    assert_eq!(TaskState::Running.column(), TaskColumn::Running);
    assert_eq!(TaskState::Stopped.column(), TaskColumn::Done);
}

#[test]
fn tab_counts_match_cards_per_column() {
    let counts = tab_counts(&board_tasks());
    assert_eq!(counts, [5, 2, 1, 2]);
}

#[test]
fn visible_order_lists_columns_in_board_order() {
    assert_eq!(
        visible_order(&board_tasks()),
        vec!["t1", "t2", "t3", "t4", "t5"]
    );
}

#[test]
fn step_index_clamps_at_both_ends() {
    let order = vec!["a".to_string(), "b".to_string()];
    assert_eq!(step_index(&order, Some("b"), 1).as_deref(), Some("b"));
    assert_eq!(step_index(&order, Some("a"), -1).as_deref(), Some("a"));
    assert_eq!(step_index(&order, None, 1).as_deref(), Some("a"));
    assert_eq!(step_index(&[], None, 1), None);
}

#[test]
fn running_task_counts_from_the_host_clock_when_it_has_a_start() {
    let mut running = task("r", TaskState::Running, "ada");
    running.started_at = Some(NOW - 90_000);
    assert_eq!(live_seconds(&running, NOW), 90);
    assert_eq!(live_seconds(&running, 0), 125);
}

#[test]
fn duration_text_picks_seconds_minutes_or_hours() {
    assert_eq!(duration_text(42), "42s");
    assert_eq!(duration_text(252), "4m 12s");
    assert_eq!(duration_text(3_780), "1h 03m");
}

#[test]
fn agent_filter_keeps_every_task_when_nothing_is_picked() {
    assert_eq!(filter_by_agent(&board_tasks(), &[]).len(), 5);
    assert_eq!(
        filter_by_agent(&board_tasks(), &["lin".to_string()]).len(),
        2
    );
}

#[test]
fn new_task_needs_a_description_and_an_agent() {
    assert!(new_task_ready("Draft the memo", "ada"));
    assert!(!new_task_ready("   ", "ada"));
    assert!(!new_task_ready("Draft the memo", ""));
}

#[test]
fn announcement_counts_need_you_and_running() {
    assert_eq!(announcement(1, 0), "1 task need you, 0 running");
    assert_eq!(announcement(2, 3), "2 tasks need you, 3 running");
}

#[test]
fn tab_admits_only_its_own_states() {
    assert!(TaskTab::All.admits(TaskState::Stopped));
    assert!(!TaskTab::Running.admits(TaskState::Done));
}

#[test]
fn board_renders_three_columns_with_cards_in_their_column() {
    let html = render(board_app);
    assert!(html.contains("data-column=\"needs-you\""));
    assert!(html.contains("data-column=\"running\""));
    assert!(html.contains("data-column=\"done\""));
    assert!(html.contains("aria-label=\"Task t1, Waiting for you, Ada\""));
    assert!(html.contains("aria-label=\"Task t2, Failed, Lin\""));
}

#[test]
fn board_announces_counts_in_a_polite_live_region() {
    let html = render(board_app);
    assert!(html.contains("aria-live=\"polite\""));
    assert!(html.contains("2 tasks need you, 1 running"));
}

#[test]
fn empty_board_shows_only_the_note_and_new_task() {
    let html = render(empty_board_app);
    assert!(html.contains("No tasks yet"));
    assert!(html.contains("New task"));
    assert!(!html.contains("data-column="));
}

#[test]
fn open_waiting_task_shows_approve_and_reject_in_the_panel() {
    let html = render(open_waiting_app);
    assert!(html.contains("data-action=\"approve\""));
    assert!(html.contains("data-action=\"reject\""));
    assert!(!html.contains("data-action=\"retry\""));
    assert!(html.contains("data-view=\"list\""));
}

#[test]
fn counts_say_task_or_tasks_and_days_and_clock_are_utc() {
    assert_eq!(count_text(1, "task", "tasks"), "1 task");
    assert_eq!(count_text(2, "task", "tasks"), "2 tasks");
    assert_eq!(count_text(0, "task", "tasks"), "0 tasks");
    assert_eq!(day_label(0), "1 Jan 1970");
    assert_eq!(day_label(NOW), "21 Nov 2026");
    let at = NOW + 14 * 3_600_000 + 3 * 60_000;
    assert_eq!(tool_clock_text(at), "21 Nov 2026 14:03");
}

fn labelled_tasks() -> Vec<TaskRecord> {
    let mut gate = task("g1", TaskState::Waiting, "ada");
    gate.state_label = Some("Needs approval".to_string());
    gate.updated_at = Some(NOW - 4 * 60_000);
    let mut done = task("g2", TaskState::Done, "lin");
    done.updated_at = Some(NOW - 3 * 3_600_000);
    vec![gate, done]
}

fn host_board_app() -> Element {
    rsx! {
        AgentTaskBoard {
            tasks: labelled_tasks(),
            agents: board_agents(),
            initial_view: BoardView::List,
            clock_ms: Some(NOW),
            read_only: true,
            bare: true,
            show_agent: true,
            time_since: true,
        }
    }
}

#[test]
fn state_label_replaces_the_state_word_in_the_row_and_its_name() {
    let html = render(host_board_app);
    assert!(
        html.contains("data-state=\"waiting\">Needs approval<"),
        "the row keeps the state word: {html}"
    );
    assert!(
        html.contains("aria-label=\"Task g1, Needs approval, Ada\""),
        "the accessible name keeps the state word: {html}"
    );
}

#[test]
fn show_agent_and_time_since_print_the_agent_and_the_age() {
    let html = render(host_board_app);
    assert!(html.contains("class=\"kit-tb__meta\">Ada<"), "{html}");
    assert!(html.contains(">4 min ago<"), "{html}");
    assert!(html.contains(">3 h ago<"), "{html}");
}

#[test]
fn bare_renders_no_heading_toggle_tabs_filter_or_count() {
    let html = render(host_board_app);
    for gone in [
        "kit-tb__top",
        "Agent tasks",
        "kit-tb__views",
        "role=\"tablist\"",
        "role=\"tab\"",
        "kit-tb__bar",
        "role=\"status\"",
        "need you",
    ] {
        assert!(!html.contains(gone), "{gone} renders with bare: {html}");
    }
}
