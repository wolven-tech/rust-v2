use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::multi_agent_run_canvas::{
    AgentNode, MultiAgentRunCanvas, NodeState, bar_percent, edges, layout, node_cost,
};

fn node(id: &str, parent: Option<&str>, state: NodeState) -> AgentNode {
    AgentNode {
        id: id.to_string(),
        entry_name: id.to_string(),
        node_role: "research".to_string(),
        model_name: "m".to_string(),
        node_state: state,
        parent_id: parent.map(|p| p.to_string()),
        cost_label: Some("$1.00".to_string()),
        duration_seconds: None,
        token_count: None,
    }
}

#[test]
fn canvas_edges_join_each_node_to_its_parent_only() {
    let nodes = vec![
        node("root", None, NodeState::Done),
        node("a", Some("root"), NodeState::Running),
        node("b", Some("root"), NodeState::Queued),
        node("orphan", Some("missing"), NodeState::Done),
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
        node_cost(&node("q", Some("root"), NodeState::Queued)),
        "queued"
    );
    assert_eq!(node_cost(&node("r", None, NodeState::Running)), "$1.00");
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
