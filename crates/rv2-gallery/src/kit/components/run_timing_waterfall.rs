use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn RunTimingWaterfallDemo() -> Element {
    use rv2_kit::components::run_timing_waterfall::{
        NodeStatus, NodeType, RunTimingWaterfall, TraceNode,
    };
    let node = |id: &str,
                label: &str,
                kind: NodeType,
                status: NodeStatus,
                begin: f64,
                end: Option<f64>,
                children: Vec<TraceNode>| TraceNode {
        node_id: id.into(),
        node_label: label.into(),
        node_type: kind,
        node_status: status,
        begin_offset: begin,
        finish_offset: end,
        node_note: None,
        node_tag: None,
        model_label: None,
        prompt_tokens: None,
        completion_tokens: None,
        node_cost: None,
        input_excerpt: None,
        output_excerpt: None,
        failure_text: None,
        children,
    };
    let priced = |mut n: TraceNode, cost: f64| {
        n.node_cost = Some(cost);
        n
    };
    let metered = |mut n: TraceNode, prompt: f64, completion: f64| {
        n.model_label = Some("model A".into());
        n.prompt_tokens = Some(prompt);
        n.completion_tokens = Some(completion);
        n
    };
    let outline = metered(
        priced(
            node(
                "outline",
                "Outline sections",
                NodeType::Model,
                NodeStatus::Done,
                0.0,
                Some(1.5),
                vec![],
            ),
            0.05,
        ),
        1_400.0,
        300.0,
    );
    let lookup = priced(
        node(
            "lookup",
            "lookup_figures",
            NodeType::Tool,
            NodeStatus::Done,
            1.5,
            Some(2.5),
            vec![],
        ),
        0.02,
    );
    let verify = metered(
        priced(
            node(
                "verify",
                "Verify claims",
                NodeType::Model,
                NodeStatus::Running,
                2.5,
                None,
                vec![],
            ),
            0.06,
        ),
        800.0,
        300.0,
    );
    let fact = node(
        "fact",
        "Fact checker",
        NodeType::Subagent,
        NodeStatus::Running,
        1.5,
        None,
        vec![lookup, verify],
    );
    let fetch = priced(
        node(
            "fetch",
            "Fetch last week's tickets",
            NodeType::Tool,
            NodeStatus::Done,
            2.0,
            Some(3.0),
            vec![],
        ),
        0.01,
    );
    let write = metered(
        priced(
            node(
                "write",
                "Write the draft",
                NodeType::Model,
                NodeStatus::Done,
                3.0,
                Some(8.0),
                vec![],
            ),
            0.17,
        ),
        2_600.0,
        800.0,
    );
    let trace = node(
        "root",
        "Draft the weekly digest",
        NodeType::Agent,
        NodeStatus::Running,
        0.0,
        None,
        vec![outline, fact, fetch, write],
    );
    rsx! {
        Item { slug: "run-timing-waterfall", name: "RunTimingWaterfall",
            RunTimingWaterfall {
                trace_tree: trace,
                clock_point: Some(9.0),
                heading: "Digest run",
                flag_slowest: true,
            }
        }
    }
}
