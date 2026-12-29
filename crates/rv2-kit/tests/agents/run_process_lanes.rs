//! SSR and pure-logic checks for the run process lanes. Interactions (pointer,
//! focus, Escape, Approve, Reject) are checked in the browser through the kit
//! gallery.

use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::agents::run_process_lanes::{
    Lane, LaneKind, RunProcessLanes, RunStatus, Step, StepShape, StepStatus, connector_paths,
    counted_total, done_count, frame_for, lane_label, normalise as normalise_run, run_status,
};

#[test]
fn a_lane_without_a_role_is_named_by_its_name_alone() {
    assert_eq!(lane_label("Ana", None), "Ana");
    assert_eq!(lane_label("Ana", Some("Reviewer")), "Ana, Reviewer");
}

fn lane(id: &str, name: &str) -> Lane {
    Lane {
        id: id.to_string(),
        name: name.to_string(),
        kind: LaneKind::Agent,
        role: None,
        mark: None,
        color: None,
        description: None,
    }
}

fn step(id: &str, lane_id: &str, title: &str) -> Step {
    Step {
        id: id.to_string(),
        lane_id: lane_id.to_string(),
        title: title.to_string(),
        status: StepStatus::Queued,
        shape: StepShape::Step,
        after: None,
        duration_label: None,
        detail: None,
    }
}

fn edges_of(lanes: &[Lane], steps: &[Step]) -> Vec<(String, String)> {
    let diagram = normalise_run(lanes, steps);
    diagram
        .edges
        .iter()
        .map(|&(from, to)| {
            (
                diagram.steps[from].step.id.clone(),
                diagram.steps[to].step.id.clone(),
            )
        })
        .collect()
}

#[test]
fn hand_over_connects_from_the_previous_step_unless_it_starts_a_branch() {
    let lanes = vec![lane("l1", "Writer"), lane("l2", "Reviewer")];
    let mut s3 = step("s3", "l1", "Branch");
    s3.after = Some(Vec::new());
    let mut s4 = step("s4", "l2", "Review");
    s4.after = Some(vec!["s1".to_string()]);
    let steps = vec![step("s1", "l1", "Draft"), step("s2", "l2", "Check"), s3, s4];
    let edges = edges_of(&lanes, &steps);
    assert!(edges.contains(&("s1".to_string(), "s2".to_string())));
    assert!(edges.contains(&("s1".to_string(), "s4".to_string())));
    assert!(!edges.iter().any(|(_, to)| to == "s3"));
    assert_eq!(edges.len(), 2);
}

#[test]
fn steps_on_unknown_lanes_drop_with_their_connectors() {
    let lanes = vec![lane("l1", "Writer")];
    let steps = vec![
        step("s1", "l1", "Draft"),
        step("s2", "ghost", "Lost"),
        step("s3", "l1", "Publish"),
    ];
    let diagram = normalise_run(&lanes, &steps);
    assert_eq!(diagram.steps.len(), 2);
    assert!(
        edges_of(&lanes, &steps)
            .iter()
            .all(|(a, b)| a != "s2" && b != "s2")
    );
}

#[test]
fn connector_from_an_unknown_id_is_dropped() {
    let lanes = vec![lane("l1", "Writer")];
    let mut a = step("a", "l1", "A");
    a.after = Some(vec!["nope".to_string()]);
    assert!(edges_of(&lanes, &[a]).is_empty());
}

#[test]
fn a_connector_that_would_close_a_cycle_is_cut() {
    let lanes = vec![lane("l1", "Writer")];
    let mut a = step("a", "l1", "A");
    a.after = Some(vec!["c".to_string()]);
    let mut b = step("b", "l1", "B");
    b.after = Some(vec!["a".to_string()]);
    let mut c = step("c", "l1", "C");
    c.after = Some(vec!["b".to_string()]);
    let edges = edges_of(&lanes, &[a, b, c]);
    assert_eq!(edges.len(), 2);
    assert!(edges.contains(&("c".to_string(), "a".to_string())));
    assert!(edges.contains(&("a".to_string(), "b".to_string())));
    assert!(!edges.contains(&("b".to_string(), "c".to_string())));
}

#[test]
fn repeated_step_ids_keep_the_first_occurrence() {
    let lanes = vec![lane("l1", "Writer")];
    let steps = vec![step("s1", "l1", "First"), step("s1", "l1", "Second")];
    let diagram = normalise_run(&lanes, &steps);
    assert_eq!(diagram.steps.len(), 1);
    assert_eq!(diagram.steps[0].step.title, "First");
}

#[test]
fn connectors_run_left_to_right_across_columns() {
    let lanes = vec![lane("l1", "Writer"), lane("l2", "Reviewer")];
    let steps = vec![
        step("s1", "l1", "Draft"),
        step("s2", "l2", "Check"),
        step("s3", "l1", "Ship"),
    ];
    let diagram = normalise_run(&lanes, &steps);
    for (from, to) in &diagram.edges {
        assert!(diagram.steps[*from].column < diagram.steps[*to].column);
    }
}

#[test]
fn run_status_follows_the_steps() {
    let lanes = vec![lane("l1", "Writer")];
    let mut running = step("s1", "l1", "Draft");
    running.status = StepStatus::Running;
    let mut failed = step("s2", "l1", "Test");
    failed.status = StepStatus::Failed;
    let mut approval = step("s3", "l1", "Approve");
    approval.shape = StepShape::Approval;
    approval.status = StepStatus::Waiting;
    let mut done = step("s4", "l1", "Ship");
    done.status = StepStatus::Done;
    let mut skipped = step("s5", "l1", "Skip");
    skipped.status = StepStatus::Skipped;
    let status_of = |steps: Vec<Step>| run_status(&normalise_run(&lanes, &steps).steps);

    assert_eq!(
        status_of(vec![running.clone(), failed.clone()]),
        RunStatus::Running
    );
    assert_eq!(status_of(vec![failed.clone()]), RunStatus::Failed);
    assert_eq!(status_of(vec![approval.clone()]), RunStatus::Waiting);
    assert_eq!(status_of(vec![done.clone(), skipped]), RunStatus::Done);
    assert_eq!(done_count(&normalise_run(&lanes, &[done]).steps), 1);
}

#[test]
fn columns_share_the_container_width_and_a_narrow_one_scales_the_diagram_as_one_unit() {
    let wide = frame_for(Some(1200.0), 4);
    assert_eq!(wide.label, 136.0);
    assert_eq!(wide.column, 266.0);
    assert_eq!(wide.scale, 1.0);
    assert_eq!(wide.label + wide.stage_width, 1200.0);
    let narrow = frame_for(Some(300.0), 4);
    assert_eq!(narrow.label, 44.0);
    assert_eq!(narrow.column, 96.0);
    assert!(narrow.scale > 0.6 && narrow.scale < 1.0);
    assert!((narrow.scale * (narrow.label + narrow.stage_width) - 300.0).abs() < 1e-9);
}

#[test]
fn header_counts_boxes_and_diamonds_and_leaves_out_the_start_circle() {
    let lanes = vec![lane("l1", "Writer")];
    let mut start = step("a", "l1", "Start");
    start.shape = StepShape::Start;
    start.status = StepStatus::Done;
    let mut draft = step("b", "l1", "Draft");
    draft.status = StepStatus::Done;
    let ship = step("c", "l1", "Ship");
    let mut approve = step("d", "l1", "Approve");
    approve.shape = StepShape::Approval;
    approve.status = StepStatus::Waiting;
    let diagram = normalise_run(&lanes, &[start, draft, ship, approve]);
    assert_eq!(done_count(&diagram.steps), 1);
    assert_eq!(counted_total(&diagram.steps), 3);
}

#[test]
fn only_a_hand_over_into_a_waiting_step_carries_the_light() {
    let html = render(|| {
        let lanes = vec![lane("l1", "Writer")];
        let draft = Step {
            status: StepStatus::Running,
            ..step("s1", "l1", "Draft")
        };
        let check = Step {
            status: StepStatus::Waiting,
            shape: StepShape::Approval,
            ..step("s2", "l1", "Approve")
        };
        let review = Step {
            status: StepStatus::Running,
            ..step("s3", "l1", "Review")
        };
        rsx! { RunProcessLanes { run_title: "Launch", lanes, steps: vec![draft, review, check] } }
    });
    assert_eq!(
        html.matches("class=\"kit-rpl__light is-waiting\"").count(),
        1
    );
    assert_eq!(html.matches("class=\"kit-rpl__light\"").count(), 0);
}

#[test]
fn skipped_step_is_struck_through_and_a_waiting_run_says_waiting() {
    let html = render(|| {
        let lanes = vec![lane("l1", "Writer")];
        let legacy = Step {
            status: StepStatus::Skipped,
            ..step("s1", "l1", "Legacy cleanup")
        };
        let approve = Step {
            status: StepStatus::Waiting,
            shape: StepShape::Approval,
            ..step("s2", "l1", "Approve")
        };
        rsx! { RunProcessLanes { run_title: "Launch", lanes, steps: vec![legacy, approve] } }
    });
    assert!(html.contains("class=\"kit-rpl__title-text is-skipped\""));
    assert!(html.contains(">Skipped<"));
    assert!(html.contains(">Waiting<"));
}

#[test]
fn connector_meets_the_ports_of_both_cells() {
    let (body, head) = connector_paths(0.0, 24.0, 100.0, 56.0, 50.0);
    assert_eq!(body, "M 0 24 L 50 24 L 50 56 L 100 56");
    assert!(head.contains("L 100 56"));
}

#[test]
fn connectors_turn_in_the_gap_before_their_column_and_never_inside_a_cell() {
    let frame = frame_for(Some(1200.0), 8);
    for column in 1..8 {
        let channel = frame.channel(column);
        let left_cell_right = frame.ports(column - 1, StepShape::Step).1;
        let right_cell_left = frame.ports(column, StepShape::Step).0;
        assert!(
            left_cell_right < channel && channel < right_cell_left,
            "column {column}: vertical run at {channel} between {left_cell_right} and {right_cell_left}"
        );
    }
}

#[test]
fn empty_run_says_nothing_to_hand_over() {
    let html = render(|| {
        rsx! {
            RunProcessLanes { lanes: vec![lane("l1", "Writer")], steps: Vec::new() }
        }
    });
    assert!(html.contains("Nothing to hand over yet"));
}

#[test]
fn box_is_named_by_title_lane_and_status_word() {
    let html = render(|| {
        let lanes = vec![Lane {
            role: Some("drafts".into()),
            ..lane("l1", "Writer")
        }];
        let draft = Step {
            status: StepStatus::Running,
            ..step("s1", "l1", "Draft")
        };
        rsx! { RunProcessLanes { run_title: "Launch", lanes, steps: vec![draft] } }
    });
    assert!(html.contains("aria-label=\"Draft, Writer, Running\""));
    assert!(html.contains("Launch"));
    assert!(html.contains("0 of 1 done"));
}

#[test]
fn run_lanes_reduced_motion_block_removes_connector_and_light_motion() {
    let css = RPL_CSS;
    let block = css
        .split("@media (prefers-reduced-motion: reduce)")
        .nth(1)
        .expect("reduced-motion block");
    assert!(block.contains(".kit-rpl__edge"));
    assert!(block.contains(".kit-rpl__light"));
    assert!(block.contains("animation: none"));
}

const RPL_CSS: &str = include_str!("../../assets/run-process-lanes.css");

fn role_lane(id: &str, name: &str, kind: LaneKind, role: &str) -> Lane {
    Lane {
        kind,
        role: Some(role.into()),
        ..lane(id, name)
    }
}

fn node(id: &str, lane_id: &str, title: &str, status: StepStatus, shape: StepShape) -> Step {
    Step {
        status,
        shape,
        ..step(id, lane_id, title)
    }
}

/// The gallery demo: five lanes and eight nodes, with one hand-over into a waiting approval.
fn demo_lanes() -> Vec<Lane> {
    vec![
        role_lane("approver", "Approver", LaneKind::Person, "Signs off"),
        role_lane("planner", "Planner", LaneKind::Agent, "Plans"),
        role_lane("coder", "Coder", LaneKind::Agent, "Writes code"),
        role_lane("tester", "Test runner", LaneKind::Tool, "Runs checks"),
        role_lane("releaser", "Release bot", LaneKind::Agent, "Ships"),
    ]
}

fn demo_steps() -> Vec<Step> {
    vec![
        node(
            "start",
            "approver",
            "Brief received",
            StepStatus::Done,
            StepShape::Start,
        ),
        node(
            "plan",
            "planner",
            "Plan the change",
            StepStatus::Done,
            StepShape::Step,
        ),
        node(
            "write",
            "coder",
            "Write the helper",
            StepStatus::Done,
            StepShape::Step,
        ),
        node(
            "tests",
            "tester",
            "Run tests",
            StepStatus::Running,
            StepShape::Step,
        ),
        node(
            "approve",
            "approver",
            "Approve deploy",
            StepStatus::Waiting,
            StepShape::Approval,
        ),
        node(
            "ship",
            "releaser",
            "Ship build",
            StepStatus::Queued,
            StepShape::Step,
        ),
        node(
            "legacy",
            "coder",
            "Legacy cleanup",
            StepStatus::Skipped,
            StepShape::Step,
        ),
        node(
            "finish",
            "releaser",
            "Run complete",
            StepStatus::Queued,
            StepShape::Finish,
        ),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, mut step)| {
        step.after = match index {
            0 => None,
            1 => Some(vec!["start".into()]),
            2 => Some(vec!["plan".into()]),
            3 => Some(vec!["write".into()]),
            4 => Some(vec!["tests".into()]),
            5 => Some(vec!["approve".into()]),
            6 => Some(vec!["write".into()]),
            _ => Some(vec!["ship".into()]),
        };
        step
    })
    .collect()
}

fn demo_app() -> Element {
    rsx! { RunProcessLanes { run_title: "Launch", lanes: demo_lanes(), steps: demo_steps() } }
}

/// The phone list's markup, from its opening tag to the end of the document.
fn phone_part(html: &str) -> &str {
    html.split("class=\"kit-rpl__phone\"")
        .nth(1)
        .expect("phone list is rendered")
}

#[test]
fn wide_grid_and_phone_list_both_render_and_a_container_query_switches_them() {
    let html = render(demo_app);
    assert_eq!(html.matches("kit-rpl__wide").count(), 1);
    assert_eq!(html.matches("class=\"kit-rpl__phone\"").count(), 1);

    let css = RPL_CSS;
    assert!(css.contains("container: kit-rpl / inline-size;"));
    assert!(css.contains("@container kit-rpl (max-width: 520px)"));
}

#[test]
fn phone_list_holds_every_node_exactly_once() {
    let html = render(demo_app);
    let phone = phone_part(&html);
    assert_eq!(phone.matches("class=\"kit-rpl__pl-step\"").count(), 8);
    for title in [
        "Brief received",
        "Plan the change",
        "Write the helper",
        "Run tests",
        "Approve deploy",
        "Ship build",
        "Legacy cleanup",
        "Run complete",
    ] {
        assert_eq!(
            phone.matches(&format!(">{title}</span>")).count(),
            1,
            "{title} listed once in the phone list"
        );
    }
}

#[test]
fn phone_lanes_stack_in_the_given_order_with_their_role_under_the_name() {
    let html = render(demo_app);
    let phone = phone_part(&html);
    let names = ["Approver", "Planner", "Coder", "Test runner", "Release bot"];
    let mut at = 0;
    for name in names {
        let found = phone[at..]
            .find(&format!(">{name}</h3>"))
            .unwrap_or_else(|| panic!("lane {name} heading follows the one before it"));
        at += found + 1;
    }
    assert!(phone.contains("<span class=\"kit-rpl__pl-role\">Signs off</span>"));
    let approver = phone
        .split("class=\"kit-rpl__pl-lane\"")
        .nth(1)
        .expect("first lane section");
    assert!(approver.contains("data-shape=\"start\""));
    assert!(approver.contains("data-shape=\"approval\""));
}

#[test]
fn phone_steps_read_in_dependency_order_within_the_lane_stack() {
    let html = render(demo_app);
    let phone = phone_part(&html);
    let order: Vec<&str> = phone
        .split("aria-label=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .filter(|label| label.contains(", "))
        .collect();
    let expected = [
        "Brief received, Approver, Done",
        "Approve deploy, Approver, Needs you",
        "Plan the change, Planner, Done",
        "Write the helper, Coder, Done",
        "Legacy cleanup, Coder, Skipped",
        "Run tests, Test runner, Running",
        "Ship build, Release bot, Queued",
        "Run complete, Release bot, Queued",
    ];
    assert_eq!(order, expected);
}

#[test]
fn exactly_one_hand_over_is_lit_and_it_names_its_target_lane() {
    let html = render(demo_app);
    let phone = phone_part(&html);
    assert_eq!(phone.matches("kit-rpl__pl-handover is-live").count(), 1);
    let lit = phone
        .split("kit-rpl__pl-handover is-live")
        .nth(1)
        .expect("lit hand-over");
    assert!(lit.starts_with("\" data-live=\"true\">Hands over to Approver"));
    assert!(lit.contains("Needs you"));
}

#[test]
fn reduced_motion_also_stops_the_phone_shimmer_and_breathing() {
    let css = RPL_CSS;
    let block = css
        .split("@media (prefers-reduced-motion: reduce)")
        .nth(1)
        .expect("reduced-motion block");
    assert!(block.contains(".kit-rpl__pl-step[data-status=\"running\"]::after"));
    assert!(block.contains(".kit-rpl__pl-glyph"));
}
