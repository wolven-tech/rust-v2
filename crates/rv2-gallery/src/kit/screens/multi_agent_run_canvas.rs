use crate::kit::Item;
use dioxus::prelude::*;
use rv2_kit::screens::multi_agent_run_canvas::{
    AgentNode, CanvasRun, CanvasRunState, MultiAgentRunCanvas, NodeState, TraceRow, TraceState,
};

fn run_node(id: &str, name: &str, role: &str, parent: Option<&str>, state: NodeState) -> AgentNode {
    AgentNode {
        id: id.into(),
        entry_name: name.into(),
        node_role: role.into(),
        model_name: "Claude Sonnet".into(),
        node_state: state,
        parent_id: parent.map(|p| p.to_string()),
        cost_label: (state != NodeState::Queued).then(|| "$0.42".to_string()),
        duration_seconds: Some(64.0),
        token_count: Some(9_000),
    }
}

fn trace(
    id: &str,
    agent: &str,
    label: &str,
    start: f64,
    duration: Option<f64>,
    state: TraceState,
) -> TraceRow {
    TraceRow {
        id: id.into(),
        agent_id: agent.into(),
        entry_label: label.into(),
        start_seconds: start,
        duration_seconds: duration,
        row_state: state,
        error_text: None,
    }
}

#[component]
pub fn MultiAgentRunCanvasDemo() -> Element {
    let nodes = vec![
        run_node(
            "orch",
            "Orchestrator",
            "orchestrator",
            None,
            NodeState::Running,
        ),
        run_node(
            "res",
            "Research lead",
            "research",
            Some("orch"),
            NodeState::Done,
        ),
        run_node(
            "r1",
            "Filings reader",
            "research",
            Some("res"),
            NodeState::Done,
        ),
        run_node(
            "r2",
            "Results summary",
            "research",
            Some("res"),
            NodeState::Done,
        ),
        run_node(
            "r3",
            "Claims checker",
            "research",
            Some("res"),
            NodeState::Running,
        ),
        run_node(
            "r4",
            "Quote finder",
            "research",
            Some("res"),
            NodeState::Done,
        ),
        run_node(
            "ana",
            "Analysis lead",
            "analysis",
            Some("orch"),
            NodeState::Done,
        ),
        run_node("a1", "Cost model", "analysis", Some("ana"), NodeState::Done),
        run_node(
            "a2",
            "Budget check",
            "analysis",
            Some("ana"),
            NodeState::NeedsYou,
        ),
        run_node(
            "a3",
            "Option compare",
            "analysis",
            Some("ana"),
            NodeState::Done,
        ),
        run_node(
            "wri",
            "Writing lead",
            "writing",
            Some("orch"),
            NodeState::Done,
        ),
        run_node(
            "w1",
            "Brief drafter",
            "writing",
            Some("wri"),
            NodeState::Failed,
        ),
        run_node(
            "w2",
            "Style pass",
            "writing",
            Some("wri"),
            NodeState::Queued,
        ),
        run_node(
            "rev",
            "Review lead",
            "review",
            Some("orch"),
            NodeState::Done,
        ),
        run_node(
            "v1",
            "Draft reviewer",
            "review",
            Some("rev"),
            NodeState::Done,
        ),
        run_node(
            "v2",
            "Fact reviewer",
            "review",
            Some("rev"),
            NodeState::Done,
        ),
    ];
    let mut failed = trace(
        "t12",
        "w1",
        "Draft the brief",
        80.0,
        Some(12.0),
        TraceState::Failed,
    );
    failed.error_text = Some("Draft refused: broke the style guide".into());
    let trace_rows = vec![
        trace(
            "t1",
            "orch",
            "Plan the run",
            0.0,
            Some(12.0),
            TraceState::Done,
        ),
        trace(
            "t2",
            "res",
            "Search sources",
            12.0,
            Some(28.0),
            TraceState::Done,
        ),
        trace(
            "t3",
            "ana",
            "Plan the analysis",
            14.0,
            Some(10.0),
            TraceState::Done,
        ),
        trace(
            "t4",
            "a1",
            "Model the costs",
            24.0,
            Some(26.0),
            TraceState::Done,
        ),
        trace(
            "t5",
            "r1",
            "Read the filings",
            40.0,
            Some(18.0),
            TraceState::Done,
        ),
        trace(
            "t6",
            "r2",
            "Summarise results",
            40.0,
            Some(26.0),
            TraceState::Done,
        ),
        trace(
            "t7",
            "a2",
            "Ask about the budget",
            50.0,
            None,
            TraceState::Running,
        ),
        trace(
            "t8",
            "a3",
            "Compare the options",
            52.0,
            Some(18.0),
            TraceState::Done,
        ),
        trace(
            "t9",
            "r3",
            "Check the claims",
            58.0,
            None,
            TraceState::Running,
        ),
        trace(
            "t10",
            "r4",
            "Gather quotes",
            66.0,
            Some(18.0),
            TraceState::Done,
        ),
        trace(
            "t11",
            "wri",
            "Outline the brief",
            70.0,
            Some(10.0),
            TraceState::Done,
        ),
        failed,
        trace(
            "t13",
            "w1",
            "Draft the brief, retry",
            92.0,
            Some(18.0),
            TraceState::Retry,
        ),
        trace(
            "t14",
            "v1",
            "Review the draft",
            100.0,
            Some(20.0),
            TraceState::Done,
        ),
    ];
    let mut last = use_signal(|| "no callback yet".to_string());
    rsx! {
        Item { slug: "multi-agent-run-canvas", name: "MultiAgentRunCanvas",
            MultiAgentRunCanvas {
                run_record: Some(CanvasRun { id: "run-01".into(), entry_title: "Market brief".into(), run_state: CanvasRunState::Running, elapsed_seconds: 120.0, cost_label: "$4.82".into(), token_count: 184_000, agents_done: 11, agents_total: 16 }),
                agent_nodes: nodes,
                trace_rows,
                is_live: true,
                initial_open_agent_id: None,
                on_pause: move |paused: bool| last.set(format!("pause {paused}")),
                on_stop: move |_: ()| last.set("stop".to_string()),
                on_open_agent: move |id: String| last.set(format!("open {id}")),
                on_navigate: move |target: String| last.set(format!("navigate {target}")),
                on_resolve: move |(id, answer): (String, String)| last.set(format!("resolve {id} {answer}")),
            }
            div { class: "gl-out", "data-out": "multi-agent-run-canvas", "{last()}" }
        }
        Item { slug: "multi-agent-run-canvas-empty", name: "MultiAgentRunCanvas (empty)",
            MultiAgentRunCanvas { is_empty: true }
        }
        Item { slug: "multi-agent-run-canvas-loading", name: "MultiAgentRunCanvas (loading)",
            MultiAgentRunCanvas { is_loading: true }
        }
    }
}
