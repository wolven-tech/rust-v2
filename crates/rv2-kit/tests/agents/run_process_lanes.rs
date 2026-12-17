//! SSR and pure-logic checks for the agent clash map, run process lanes and the
//! interruptible answer stream. Interactions (pointer, focus, Escape, Stop,
//! Approve, Dismiss) are checked in the browser through the kit gallery.

use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::agents::run_process_lanes::{
    Lane, LaneKind, RunProcessLanes, RunStatus, Step, StepShape, StepStatus, connector_paths,
    counted_total, done_count, frame_for, normalise as normalise_run, run_status,
};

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
        let lanes = vec![Lane {
            id: "l1".into(),
            name: "Writer".into(),
            kind: LaneKind::Agent,
            role: None,
            mark: None,
            color: None,
            description: None,
        }];
        let mut draft = Step {
            id: "s1".into(),
            lane_id: "l1".into(),
            title: "Draft".into(),
            status: StepStatus::Running,
            shape: StepShape::Step,
            after: None,
            duration_label: None,
            detail: None,
        };
        draft.status = StepStatus::Running;
        let mut check = Step {
            id: "s2".into(),
            lane_id: "l1".into(),
            title: "Approve".into(),
            status: StepStatus::Waiting,
            shape: StepShape::Approval,
            after: None,
            duration_label: None,
            detail: None,
        };
        check.status = StepStatus::Waiting;
        let mut review = Step {
            id: "s3".into(),
            lane_id: "l1".into(),
            title: "Review".into(),
            status: StepStatus::Running,
            shape: StepShape::Step,
            after: None,
            duration_label: None,
            detail: None,
        };
        review.status = StepStatus::Running;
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
        let lanes = vec![Lane {
            id: "l1".into(),
            name: "Writer".into(),
            kind: LaneKind::Agent,
            role: None,
            mark: None,
            color: None,
            description: None,
        }];
        let mut legacy = Step {
            id: "s1".into(),
            lane_id: "l1".into(),
            title: "Legacy cleanup".into(),
            status: StepStatus::Skipped,
            shape: StepShape::Step,
            after: None,
            duration_label: None,
            detail: None,
        };
        legacy.status = StepStatus::Skipped;
        let mut approve = Step {
            id: "s2".into(),
            lane_id: "l1".into(),
            title: "Approve".into(),
            status: StepStatus::Waiting,
            shape: StepShape::Approval,
            after: None,
            duration_label: None,
            detail: None,
        };
        approve.status = StepStatus::Waiting;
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
            RunProcessLanes { lanes: vec![Lane { id: "l1".into(), name: "Writer".into(), kind: LaneKind::Agent, role: None, mark: None, color: None, description: None }], steps: Vec::new() }
        }
    });
    assert!(html.contains("Nothing to hand over yet"));
}

#[test]
fn box_is_named_by_title_lane_and_status_word() {
    let html = render(|| {
        let lanes = vec![Lane {
            id: "l1".into(),
            name: "Writer".into(),
            kind: LaneKind::Agent,
            role: Some("drafts".into()),
            mark: None,
            color: None,
            description: None,
        }];
        let mut draft = Step {
            id: "s1".into(),
            lane_id: "l1".into(),
            title: "Draft".into(),
            status: StepStatus::Running,
            shape: StepShape::Step,
            after: None,
            duration_label: None,
            detail: None,
        };
        draft.status = StepStatus::Running;
        rsx! { RunProcessLanes { run_title: "Launch", lanes, steps: vec![draft] } }
    });
    assert!(html.contains("aria-label=\"Draft, Writer, Running\""));
    assert!(html.contains("Launch"));
    assert!(html.contains("0 of 1 done"));
}

#[test]
fn run_lanes_reduced_motion_block_removes_connector_and_light_motion() {
    let css = include_str!("../../assets/run-process-lanes.css");
    let block = css
        .split("@media (prefers-reduced-motion: reduce)")
        .nth(1)
        .expect("reduced-motion block");
    assert!(block.contains(".kit-rpl__edge"));
    assert!(block.contains(".kit-rpl__light"));
    assert!(block.contains("animation: none"));
}
