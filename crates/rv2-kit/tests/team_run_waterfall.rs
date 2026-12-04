//! Team run waterfall: SSR renders of the main states, and the placement, panel and
//! keyboard logic as pure functions.

use dioxus::prelude::*;
use rv2_kit::screens::team_run_waterfall::{
    Agent, PANEL_WIDTH, Run, RunStatus, RunStep, SIDEBAR_WIDTH, StepState, TeamRunWaterfall,
    axis_pct, axis_window, bar_geometry, clock_text, close_tab, drag_to, elapsed_text,
    grouped_count, identity_index, list_index, open_tab, resize_width, row_label, run_span,
    status_counts, toggle_run,
};

const NOW: f64 = 1_767_268_800_000.0; // 2026-01-01 12:00 UTC
const MIN: f64 = 60_000.0;
const HOUR: f64 = 60.0 * MIN;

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

fn sample_runs() -> Vec<Run> {
    vec![
        Run {
            run_id: "draft".into(),
            run_title: "Draft release notes".into(),
            agent_id: "writer".into(),
            trigger: "Schedule".into(),
            start_ms: NOW - 4.0 * HOUR,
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
            start_ms: NOW - 3.8 * HOUR,
            end_ms: Some(NOW - 3.3 * HOUR),
            run_status: RunStatus::Done,
            ..Default::default()
        },
        Run {
            run_id: "summarise".into(),
            run_title: "Summarise merged pull requests".into(),
            agent_id: "planner".into(),
            trigger: "Schedule".into(),
            start_ms: NOW - 3.6 * HOUR,
            end_ms: Some(NOW - 3.1 * HOUR),
            run_status: RunStatus::Done,
            ..Default::default()
        },
        Run {
            run_id: "compose".into(),
            run_title: "Compose announcement".into(),
            agent_id: "writer".into(),
            trigger: "Summary ready".into(),
            start_ms: NOW + 4.0 * MIN,
            run_status: RunStatus::Queued,
            ..Default::default()
        },
        Run {
            run_id: "approve".into(),
            run_title: "Approve publish window".into(),
            agent_id: "planner".into(),
            trigger: "Compose done".into(),
            start_ms: NOW - 15.0 * MIN,
            run_status: RunStatus::Waiting,
            blocked_by: Some("Pending decision: publish window".into()),
            decision_question: Some("Hold the publish window until review closes?".into()),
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
            start_ms: NOW - 8.0 * MIN,
            end_ms: Some(NOW - 6.0 * MIN),
            run_status: RunStatus::Failed,
            failure_reason: Some(
                "Preview build exited with status 2: missing asset manifest".into(),
            ),
            ..Default::default()
        },
        Run {
            run_id: "notify".into(),
            run_title: "Notify subscribers".into(),
            agent_id: "publisher".into(),
            trigger: "Publish".into(),
            start_ms: NOW + 10.0 * MIN,
            run_status: RunStatus::Queued,
            ..Default::default()
        },
        Run {
            run_id: "tag".into(),
            run_title: "Tag version".into(),
            agent_id: "publisher".into(),
            trigger: "Build".into(),
            start_ms: NOW - 2.0 * HOUR,
            end_ms: Some(NOW - 1.95 * HOUR),
            run_status: RunStatus::Done,
            ..Default::default()
        },
    ]
}

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn rest_app() -> Element {
    rsx! {
        TeamRunWaterfall {
            title: "Release desk",
            agents: agents(),
            runs: sample_runs(),
            now: NOW,
            default_open: "approve".to_string(),
            on_approve: move |_: Run| {},
            on_reject: move |_: Run| {},
        }
    }
}

fn bare_app() -> Element {
    rsx! {
        TeamRunWaterfall {
            title: "Release desk",
            agents: agents(),
            runs: sample_runs(),
            now: NOW,
            default_open: "approve".to_string(),
        }
    }
}

fn failed_open_app() -> Element {
    rsx! {
        TeamRunWaterfall {
            title: "Release desk",
            agents: agents(),
            runs: sample_runs(),
            now: NOW,
            default_open: "build".to_string(),
            on_retry: move |_: Run| {},
        }
    }
}

fn failed_open_without_retry_app() -> Element {
    rsx! {
        TeamRunWaterfall {
            title: "Release desk",
            agents: agents(),
            runs: sample_runs(),
            now: NOW,
            default_open: "build".to_string(),
        }
    }
}

fn unknown_open_app() -> Element {
    rsx! {
        TeamRunWaterfall {
            title: "Release desk",
            agents: agents(),
            runs: sample_runs(),
            now: NOW,
            default_open: "missing".to_string(),
        }
    }
}

fn loading_app() -> Element {
    rsx! {
        TeamRunWaterfall {
            title: "Release desk",
            agents: agents(),
            runs: sample_runs(),
            now: NOW,
            default_open: "approve".to_string(),
            loading: true,
        }
    }
}

fn empty_app() -> Element {
    rsx! {
        TeamRunWaterfall {
            title: "Release desk",
            agents: agents(),
            now: NOW,
            empty: true,
        }
    }
}

#[test]
fn the_runs_list_has_one_row_per_run_in_data_order() {
    let html = render(rest_app);
    assert_eq!(html.matches("class=\"kit-twf__row\"").count(), 8);
    let draft = html.find("Draft release notes").unwrap();
    let tag = html.find("Tag version").unwrap();
    assert!(draft < tag);
}

#[test]
fn only_the_waiting_and_failed_runs_carry_their_tags() {
    let html = render(rest_app);
    assert_eq!(html.matches("data-tag=\"needs\"").count(), 1);
    assert_eq!(html.matches("data-tag=\"failed\"").count(), 1);
    assert!(html.contains("needs you"));
    assert!(html.contains("failed"));
}

#[test]
fn the_panel_opens_on_the_default_run_with_its_decision_strip() {
    let html = render(rest_app);
    assert!(html.contains("aria-label=\"Run panel\""));
    assert!(html.contains("Hold the publish window until review closes?"));
    assert!(html.contains("Approve"));
    assert!(html.contains("Reject"));
}

#[test]
fn the_steps_heading_reads_finished_of_total_and_the_handoff_links_the_failed_run() {
    let html = render(rest_app);
    assert!(html.contains("Steps: 1 of 3 finished"));
    assert_eq!(html.matches("kit-twf__handoff\"").count(), 1);
    assert!(html.contains(">Build preview site<"));
}

#[test]
fn approve_and_reject_appear_only_when_their_handlers_are_supplied() {
    let html = render(bare_app);
    assert!(!html.contains(">Approve<"));
    assert!(!html.contains(">Reject<"));
}

#[test]
fn retry_appears_on_a_failed_open_run_only_when_on_retry_is_supplied() {
    let with = render(failed_open_app);
    assert!(with.contains("Preview build exited with status 2"));
    assert!(with.contains(">Retry<"));
    let without = render(failed_open_without_retry_app);
    assert!(without.contains("Preview build exited with status 2"));
    assert!(!without.contains(">Retry<"));
}

#[test]
fn a_default_open_identity_missing_from_runs_opens_nothing() {
    let html = render(unknown_open_app);
    assert!(!html.contains("aria-label=\"Run panel\""));
    assert!(html.contains("class=\"kit-twf__row\""));
}

#[test]
fn loading_greys_the_rows_and_shows_no_live_figures_or_panel_figures() {
    let html = render(loading_app);
    assert!(html.contains("data-loading=\"true\""));
    assert!(!html.contains("kit-twf__figure"));
    assert!(html.contains("Loading run details"));
    assert!(!html.contains("Steps: 1 of 3 finished"));
    assert!(!html.contains(">Approve<"));
}

#[test]
fn empty_replaces_the_waterfall_with_a_note_and_keeps_the_page_head() {
    let html = render(empty_app);
    assert!(html.contains("Nothing has run yet."));
    assert!(!html.contains("class=\"kit-twf__row\""));
    assert!(html.contains("Release desk"));
    assert!(html.contains("Run now"));
}

#[test]
fn a_queued_run_draws_a_marker_with_no_length() {
    let html = render(rest_app);
    assert!(html.contains("data-status=\"queued\""));
    assert!(html.contains("width: 0.000%"));
}

#[test]
fn the_sidebar_marks_executions_and_lists_five_sections() {
    let html = render(rest_app);
    assert!(html.contains("aria-current=\"page\""));
    for name in ["Overview", "Agents", "Executions", "Workflows", "Tools"] {
        assert!(html.contains(name), "missing section {name}");
    }
}

#[test]
fn the_live_indicator_is_on_at_rest() {
    let html = render(rest_app);
    assert!(html.contains("data-on=\"true\""));
    assert!(!render(loading_app).contains("data-on=\"true\""));
}

#[test]
fn the_status_line_counts_each_status() {
    let html = render(rest_app);
    assert!(html.contains("1 running, 1 waiting on you, 1 failed, 2 queued, 3 done"));
}

#[test]
fn a_running_run_shows_its_progress_figure() {
    let html = render(rest_app);
    assert!(html.contains("50%"));
}

#[test]
fn a_done_run_keeps_its_fixed_span_on_the_axis() {
    let runs = sample_runs();
    let (start, end) = run_span(&runs[0], NOW);
    assert_eq!(end, NOW);
    assert_eq!(start, NOW - 4.0 * HOUR);
    let (start, end) = run_span(&runs[1], NOW);
    assert_eq!(end - start, 30.0 * MIN);
}

#[test]
fn advancing_now_lengthens_running_bars_and_leaves_done_runs_alone() {
    let runs = sample_runs();
    let later = NOW + 5.0 * MIN;
    let (_, running_then) = run_span(&runs[0], NOW);
    let (_, running_later) = run_span(&runs[0], later);
    assert!((running_later - running_then - 5.0 * MIN).abs() < 1e-6);
    assert_eq!(run_span(&runs[1], NOW), run_span(&runs[1], later));
}

#[test]
fn a_queued_run_has_zero_length_and_a_future_start() {
    let runs = sample_runs();
    let queued = &runs[3];
    let (start, end) = run_span(queued, NOW);
    assert_eq!(start, end);
    assert!(start > NOW);
}

#[test]
fn the_axis_covers_every_run_and_the_now_line() {
    let runs = sample_runs();
    let (start, end) = axis_window(&runs, NOW);
    assert!(start <= NOW - 4.0 * HOUR + 1e-6);
    assert!(end >= NOW + 10.0 * MIN - 1e-6);
    assert!((0.0..=100.0).contains(&axis_pct(NOW, (start, end))));
}

#[test]
fn a_time_outside_the_window_pins_to_the_nearest_edge() {
    let window = (NOW, NOW + HOUR);
    assert_eq!(axis_pct(NOW - HOUR, window), 0.0);
    assert_eq!(axis_pct(NOW + 2.0 * HOUR, window), 100.0);
    let (left, width) = bar_geometry(NOW - 2.0 * HOUR, NOW + 2.0 * HOUR, window);
    assert_eq!(left, 0.0);
    assert_eq!(width, 100.0);
}

#[test]
fn a_very_short_run_still_gets_the_minimum_axis() {
    let runs = vec![Run {
        run_id: "blip".into(),
        start_ms: NOW,
        end_ms: Some(NOW + 1_000.0),
        run_status: RunStatus::Done,
        ..Default::default()
    }];
    let (start, end) = axis_window(&runs, NOW);
    assert!(end - start >= MIN);
}

#[test]
fn choosing_a_row_opens_it_and_choosing_it_again_closes_the_panel() {
    let tabs: Vec<String> = vec![];
    let (tabs, focus) = toggle_run(&tabs, None, "approve");
    assert_eq!(tabs, vec!["approve".to_string()]);
    assert_eq!(focus.as_deref(), Some("approve"));
    let (tabs, focus) = toggle_run(&tabs, focus.as_deref(), "approve");
    assert!(tabs.is_empty());
    assert!(focus.is_none());
}

#[test]
fn choosing_an_open_but_unfocused_run_focuses_it_rather_than_closing() {
    let tabs = vec!["approve".to_string(), "build".to_string()];
    let (tabs, focus) = toggle_run(&tabs, Some("approve"), "build");
    assert_eq!(tabs.len(), 2);
    assert_eq!(focus.as_deref(), Some("build"));
}

#[test]
fn a_handoff_opens_a_second_tab_beside_the_first() {
    let (tabs, focus) = open_tab(&["approve".to_string()], "build");
    assert_eq!(tabs, vec!["approve".to_string(), "build".to_string()]);
    assert_eq!(focus.as_deref(), Some("build"));
}

#[test]
fn closing_the_focused_tab_moves_focus_to_the_next_then_the_previous() {
    let tabs: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
    let (rest, focus) = close_tab(&tabs, Some("b"), "b");
    assert_eq!(rest, vec!["a".to_string(), "c".to_string()]);
    assert_eq!(focus.as_deref(), Some("c"));
    let (rest, focus) = close_tab(&tabs, Some("c"), "c");
    assert_eq!(rest, vec!["a".to_string(), "b".to_string()]);
    assert_eq!(focus.as_deref(), Some("b"));
}

#[test]
fn closing_the_last_tab_clears_focus_and_closes_the_panel() {
    let (rest, focus) = close_tab(&["a".to_string()], Some("a"), "a");
    assert!(rest.is_empty());
    assert!(focus.is_none());
}

#[test]
fn closing_an_unfocused_tab_keeps_the_focused_one() {
    let tabs: Vec<String> = ["a", "b"].iter().map(|s| s.to_string()).collect();
    let (_, focus) = close_tab(&tabs, Some("a"), "b");
    assert_eq!(focus.as_deref(), Some("a"));
}

#[test]
fn list_keys_move_one_row_and_jump_to_the_ends() {
    assert_eq!(list_index(8, 3, &Key::ArrowDown), Some(4));
    assert_eq!(list_index(8, 3, &Key::ArrowUp), Some(2));
    assert_eq!(list_index(8, 0, &Key::ArrowUp), Some(0));
    assert_eq!(list_index(8, 7, &Key::ArrowDown), Some(7));
    assert_eq!(list_index(8, 3, &Key::Home), Some(0));
    assert_eq!(list_index(8, 3, &Key::End), Some(7));
    assert_eq!(list_index(8, 3, &Key::Enter), None);
    assert_eq!(list_index(0, 0, &Key::End), None);
}

#[test]
fn splitter_keys_step_and_clamp_within_the_range() {
    let grow = resize_width(232.0, &Key::ArrowRight, false, true, SIDEBAR_WIDTH);
    assert_eq!(grow, Some(248.0));
    let coarse = resize_width(232.0, &Key::ArrowRight, true, true, SIDEBAR_WIDTH);
    assert_eq!(coarse, Some(280.0));
    let panel = resize_width(380.0, &Key::ArrowLeft, false, false, PANEL_WIDTH);
    assert_eq!(panel, Some(396.0));
    assert_eq!(
        resize_width(
            SIDEBAR_WIDTH.max,
            &Key::ArrowRight,
            true,
            true,
            SIDEBAR_WIDTH
        ),
        Some(SIDEBAR_WIDTH.max)
    );
    assert_eq!(
        resize_width(232.0, &Key::Home, false, true, SIDEBAR_WIDTH),
        Some(SIDEBAR_WIDTH.min)
    );
    assert_eq!(
        resize_width(232.0, &Key::End, false, false, PANEL_WIDTH),
        Some(PANEL_WIDTH.max)
    );
    assert_eq!(
        resize_width(232.0, &Key::Enter, false, true, SIDEBAR_WIDTH),
        None
    );
}

#[test]
fn a_drag_follows_the_pointer_and_stops_at_the_bounds() {
    assert_eq!(drag_to(232.0, 100.0, 140.0, true, SIDEBAR_WIDTH), 272.0);
    assert_eq!(
        drag_to(232.0, 100.0, 900.0, true, SIDEBAR_WIDTH),
        SIDEBAR_WIDTH.max
    );
    assert_eq!(drag_to(380.0, 500.0, 460.0, false, PANEL_WIDTH), 420.0);
    assert_eq!(
        drag_to(380.0, 500.0, 0.0, false, PANEL_WIDTH),
        PANEL_WIDTH.max
    );
}

#[test]
fn the_row_name_carries_title_owner_status_progress_start_and_blocker() {
    let runs = sample_runs();
    let label = row_label(&runs[0], "Writer", false);
    assert_eq!(
        label,
        "Draft release notes, Writer, running, 50% done, started 08:00 UTC"
    );
    let label = row_label(&runs[4], "Planner", false);
    assert!(label.ends_with("started 11:45 UTC, blocked by Pending decision: publish window"));
    let label = row_label(&runs[0], "Writer", true);
    assert!(!label.contains("done,"));
}

#[test]
fn status_counts_add_up_to_the_run_count() {
    let counts = status_counts(&sample_runs());
    assert_eq!(counts.done, 3);
    assert_eq!(counts.running, 1);
    assert_eq!(counts.waiting, 1);
    assert_eq!(counts.failed, 1);
    assert_eq!(counts.queued, 2);
}

#[test]
fn times_and_figures_format_as_the_panel_reads_them() {
    assert_eq!(clock_text(NOW), "12:00");
    assert_eq!(elapsed_text(38.0 * MIN + 5_000.0), "38m 5s");
    assert_eq!(elapsed_text(2.0 * HOUR + 10.0 * MIN), "2h 10m");
    assert_eq!(elapsed_text(9_000.0), "9s");
    assert_eq!(grouped_count(6_200), "6,200");
    assert_eq!(grouped_count(18_400), "18,400");
}

#[test]
fn identity_picks_a_kit_register_from_one_to_six() {
    assert_eq!(identity_index(0), 1);
    assert_eq!(identity_index(4), 4);
    assert_eq!(identity_index(9), 6);
}
