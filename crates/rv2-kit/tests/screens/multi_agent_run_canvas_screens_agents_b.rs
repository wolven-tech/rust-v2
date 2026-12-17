use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::multi_agent_run_canvas::{
    AgentNode, CanvasRun, CanvasRunState, MultiAgentRunCanvas, NodeState, fit_zoom,
    nearest_in_direction, zoom_step,
};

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

fn canvas_app() -> Element {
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
    let html = render(canvas_app);
    assert!(html.contains("aria-label=\"Canvas zoom\""));
    assert!(html.contains("aria-label=\"Zoom in\""));
    assert!(html.contains("aria-label=\"Zoom out\""));
    assert!(html.contains("aria-label=\"Fit to view\""));
}
