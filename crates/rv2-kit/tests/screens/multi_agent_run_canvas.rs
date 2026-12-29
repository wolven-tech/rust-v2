use crate::common::{render, rule_body};
use dioxus::prelude::*;
use rv2_kit::screens::multi_agent_run_canvas::{
    AgentNode, CanvasRun, CanvasRunState, MultiAgentRunCanvas, NodeState, TraceRow, TraceState,
    bar_percent, edges, fit_zoom, layout, nearest_in_direction, node_cost, zoom_step,
};

fn node(id: &str, role: &str, parent: Option<&str>, state: NodeState) -> AgentNode {
    AgentNode {
        id: id.to_string(),
        entry_name: id.to_string(),
        node_role: role.to_string(),
        model_name: "Claude Sonnet".to_string(),
        node_state: state,
        parent_id: parent.map(str::to_string),
        cost_label: (state != NodeState::Queued).then(|| "$0.42".to_string()),
        duration_seconds: None,
        token_count: None,
    }
}

fn fixture_nodes() -> Vec<AgentNode> {
    use NodeState::{Done, Failed, NeedsYou, Queued, Running};
    vec![
        node("orch", "orchestrator", None, Running),
        node("res", "research", Some("orch"), Done),
        node("r1", "research", Some("res"), Done),
        node("r2", "research", Some("res"), Done),
        node("r3", "research", Some("res"), Running),
        node("r4", "research", Some("res"), Done),
        node("ana", "analysis", Some("orch"), Done),
        node("a1", "analysis", Some("ana"), Done),
        node("a2", "analysis", Some("ana"), NeedsYou),
        node("a3", "analysis", Some("ana"), Done),
        node("wri", "writing", Some("orch"), Done),
        node("w1", "writing", Some("wri"), Failed),
        node("w2", "writing", Some("wri"), Queued),
        node("rev", "review", Some("orch"), Done),
        node("v1", "review", Some("rev"), Done),
        node("v2", "review", Some("rev"), Done),
    ]
}

fn trace(id: &str, agent: &str, start: f64, duration: Option<f64>, state: TraceState) -> TraceRow {
    TraceRow {
        id: id.to_string(),
        agent_id: agent.to_string(),
        entry_label: format!("{id} call"),
        start_seconds: start,
        duration_seconds: duration,
        row_state: state,
        error_text: None,
    }
}

fn fixture_trace() -> Vec<TraceRow> {
    let mut failed = trace("t12", "w1", 80.0, Some(12.0), TraceState::Failed);
    failed.error_text = Some("Draft refused: broke the style guide".to_string());
    vec![
        trace("t1", "orch", 0.0, Some(12.0), TraceState::Done),
        trace("t2", "res", 12.0, Some(28.0), TraceState::Done),
        trace("t3", "ana", 14.0, Some(10.0), TraceState::Done),
        trace("t4", "a1", 24.0, Some(26.0), TraceState::Done),
        trace("t5", "r1", 40.0, Some(18.0), TraceState::Done),
        trace("t6", "r2", 40.0, Some(26.0), TraceState::Done),
        trace("t7", "a2", 50.0, None, TraceState::Running),
        trace("t8", "a3", 52.0, Some(18.0), TraceState::Done),
        trace("t9", "r3", 58.0, None, TraceState::Running),
        trace("t10", "r4", 66.0, Some(18.0), TraceState::Done),
        trace("t11", "wri", 70.0, Some(10.0), TraceState::Done),
        failed,
        trace("t13", "w1", 92.0, Some(18.0), TraceState::Retry),
        trace("t14", "v1", 100.0, Some(20.0), TraceState::Done),
    ]
}

fn fixture_run() -> CanvasRun {
    CanvasRun {
        id: "run-01".to_string(),
        entry_title: "Market brief".to_string(),
        run_state: CanvasRunState::Running,
        elapsed_seconds: 120.0,
        cost_label: "$4.82".to_string(),
        token_count: 184_000,
        agents_done: 11,
        agents_total: 16,
    }
}

fn canvas_app() -> Element {
    rsx! {
        MultiAgentRunCanvas {
            run_record: Some(fixture_run()),
            agent_nodes: fixture_nodes(),
            trace_rows: fixture_trace(),
            is_live: true,
        }
    }
}

#[test]
fn canvas_at_rest_places_sixteen_nodes_in_lanes_of_five_four_three_and_three() {
    let positions = layout(&fixture_nodes());
    assert_eq!(positions.len(), 16);
    let orchestrator_x = positions
        .iter()
        .find(|(id, _, _)| id == "orch")
        .map(|p| p.1);
    assert_eq!(orchestrator_x, Some(50.0));
    let mut lanes: Vec<(f64, usize)> = Vec::new();
    for (_, x, _) in positions.iter().filter(|(id, _, _)| id != "orch") {
        match lanes
            .iter_mut()
            .find(|(lane_x, _)| (lane_x - x).abs() < 1e-6)
        {
            Some((_, count)) => *count += 1,
            None => lanes.push((*x, 1)),
        }
    }
    lanes.sort_by(|a, b| a.0.total_cmp(&b.0));
    let counts: Vec<usize> = lanes.iter().map(|(_, count)| *count).collect();
    assert_eq!(counts, vec![5, 4, 3, 3]);
}

#[test]
fn canvas_at_rest_has_one_edge_from_each_child_to_its_parent() {
    let links = edges(&fixture_nodes());
    assert_eq!(links.len(), 15);
    let nodes = fixture_nodes();
    for (parent, child) in &links {
        let child_node = nodes.iter().find(|n| &n.id == child).expect("child exists");
        assert_eq!(child_node.parent_id.as_deref(), Some(parent.as_str()));
    }
}

#[test]
fn canvas_at_rest_stacks_header_canvas_tiles_then_trace_with_the_panel_closed() {
    let html = render(canvas_app);
    let at = |needle: &str| {
        html.find(needle)
            .unwrap_or_else(|| panic!("missing {needle}"))
    };
    assert!(at("kit-amc__head") < at("kit-amc__canvas-wrap"));
    assert!(at("kit-amc__canvas-wrap") < at("kit-amc__tiles"));
    assert!(at("kit-amc__tiles") < at("kit-amc__lower"));
    assert!(!html.contains("kit-amc__panel"));
    assert!(html.contains("Pause run"));
    assert_eq!(html.matches("kit-amc__now").count(), 14);
}

#[test]
fn canvas_tile_reads_agents_done_of_total_and_failure_text_renders() {
    let html = render(canvas_app);
    assert!(html.contains("11 of 16"));
    assert!(html.contains("Agents done"));
    assert!(html.contains("Draft refused: broke the style guide"));
}

#[test]
fn canvas_node_name_truncates_before_the_state_badge_is_shortened() {
    let css = include_str!("../../assets/multi-agent-run-canvas.css");
    assert!(rule_body(css, ".kit-amc__node-name {").contains("text-overflow: ellipsis"));
    assert!(rule_body(css, ".kit-amc__badge {").contains("justify-self: end"));
}

fn research_node(id: &str, parent: Option<&str>, state: NodeState) -> AgentNode {
    AgentNode {
        model_name: "m".to_string(),
        cost_label: Some("$1.00".to_string()),
        ..node(id, "research", parent, state)
    }
}

#[test]
fn canvas_edges_join_each_node_to_its_parent_only() {
    let nodes = vec![
        research_node("root", None, NodeState::Done),
        research_node("a", Some("root"), NodeState::Running),
        research_node("b", Some("root"), NodeState::Queued),
        research_node("orphan", Some("missing"), NodeState::Done),
    ];
    let links = edges(&nodes);
    assert_eq!(links.len(), 2);
    assert!(links.iter().all(|(p, _)| p == "root"));
    let positions = layout(&nodes);
    assert_eq!(positions.len(), 4);
}

#[test]
fn queued_node_reads_queued_and_has_no_cost() {
    assert_eq!(
        node_cost(&research_node("q", Some("root"), NodeState::Queued)),
        "queued"
    );
    assert_eq!(
        node_cost(&research_node("r", None, NodeState::Running)),
        "$1.00"
    );
}

#[test]
fn canvas_empty_shows_the_no_agents_note() {
    let html = render(canvas_empty_app);
    assert!(html.contains("No agents yet"));
}

fn canvas_empty_app() -> Element {
    rsx! { MultiAgentRunCanvas { is_empty: true } }
}

#[test]
fn trace_bar_stays_inside_the_axis() {
    use rv2_kit::screens::multi_agent_run_canvas::{TraceRow, TraceState};
    let row = TraceRow {
        id: "t".to_string(),
        agent_id: "a".to_string(),
        entry_label: "step".to_string(),
        start_seconds: 10.0,
        duration_seconds: Some(20.0),
        row_state: TraceState::Done,
        error_text: None,
    };
    let (start, width) = bar_percent(&row, 40.0);
    assert!((start - 25.0).abs() < 1e-9);
    assert!((width - 50.0).abs() < 1e-9);
}

fn grid_positions() -> Vec<(String, f64, f64)> {
    [
        ("lead", 50.0, 12.0),
        ("research", 25.0, 50.0),
        ("write", 75.0, 50.0),
        ("review", 50.0, 88.0),
    ]
    .iter()
    .map(|(id, x, y)| (id.to_string(), *x, *y))
    .collect()
}

#[test]
fn arrow_moves_to_the_nearest_node_in_that_direction() {
    let p = grid_positions();
    let at = |from: &str, dx: i8, dy: i8| nearest_in_direction(&p, from, dx, dy);
    assert_eq!(at("lead", 0, 1).as_deref(), Some("research"));
    assert!(at("review", 0, -1).is_some());
    assert_eq!(at("review", -1, 0).as_deref(), Some("research"));
    assert_eq!(at("write", 1, 0), None);
}

#[test]
fn zoom_moves_in_tenths_within_bounds() {
    assert!((zoom_step(1.0, 1) - 1.1).abs() < 1e-9);
    assert!((zoom_step(1.0, -1) - 0.9).abs() < 1e-9);
    assert!((zoom_step(1.5, 1) - 1.5).abs() < 1e-9);
    assert!((zoom_step(0.5, -1) - 0.5).abs() < 1e-9);
}

#[test]
fn fit_steps_down_in_tenths_until_the_stage_fits() {
    assert!((fit_zoom(None) - 1.0).abs() < 1e-9);
    assert!((fit_zoom(Some(900.0)) - 1.0).abs() < 1e-9);
    assert!((fit_zoom(Some(504.0)) - 0.7).abs() < 1e-9);
    assert!((fit_zoom(Some(100.0)) - 0.5).abs() < 1e-9);
}

fn single_lead_canvas_app() -> Element {
    rsx! {
        MultiAgentRunCanvas {
            run_record: Some(CanvasRun {
                id: "run-01".to_string(),
                entry_title: "Market brief".to_string(),
                run_state: CanvasRunState::Running,
                elapsed_seconds: 70.0,
                cost_label: "$1.26".to_string(),
                token_count: 27_000,
                agents_done: 1,
                agents_total: 2,
            }),
            agent_nodes: vec![AgentNode {
                id: "lead".to_string(),
                entry_name: "Orchestrator".to_string(),
                node_role: "orchestrator".to_string(),
                model_name: "Claude Sonnet".to_string(),
                node_state: NodeState::Running,
                parent_id: None,
                cost_label: Some("$0.42".to_string()),
                duration_seconds: None,
                token_count: None,
            }],
        }
    }
}

#[test]
fn canvas_offers_zoom_and_fit_controls_in_a_named_group() {
    let html = render(single_lead_canvas_app);
    assert!(html.contains("aria-label=\"Canvas zoom\""));
    assert!(html.contains("aria-label=\"Zoom in\""));
    assert!(html.contains("aria-label=\"Zoom out\""));
    assert!(html.contains("aria-label=\"Fit to view\""));
}
