use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::run_timing_waterfall::{
    NodeStatus, NodeType, RunTimingWaterfall, TraceNode, axis_end, counts, flatten_trace,
    node_cost_total, node_span, node_tokens_total, slowest_id,
};
use std::collections::BTreeSet;

#[test]
fn waterfall_names_clamp_to_two_lines_and_the_phone_row_shows_time_beside_charge() {
    let css = include_str!("../../assets/run-timing-waterfall.css");
    assert!(css.contains("-webkit-line-clamp: 2"));
    assert!(css.contains(".kit-wf__figure-time"));
    assert!(css.contains("[data-theme=\"dark\"] .kit-wf"));
}

fn trace_node(id: &str, kind: NodeType, begin: f64, finish: Option<f64>) -> TraceNode {
    TraceNode {
        node_id: id.into(),
        node_label: id.into(),
        node_type: kind,
        node_status: if finish.is_some() {
            NodeStatus::Done
        } else {
            NodeStatus::Running
        },
        begin_offset: begin,
        finish_offset: finish,
        node_note: None,
        node_tag: None,
        model_label: None,
        prompt_tokens: None,
        completion_tokens: None,
        node_cost: Some(0.01),
        input_excerpt: None,
        output_excerpt: None,
        failure_text: None,
        children: vec![],
    }
}

fn trace() -> TraceNode {
    let mut root = trace_node("root", NodeType::Agent, 0.0, Some(10.0));
    let mut sub = trace_node("sub", NodeType::Subagent, 1.0, Some(8.0));
    sub.children = vec![
        trace_node("m1", NodeType::Model, 1.0, Some(3.0)),
        trace_node("t1", NodeType::Tool, 3.0, Some(8.0)),
    ];
    root.children = vec![sub];
    root
}

#[test]
fn waterfall_parent_spans_children_and_costs_sum() {
    let root = trace();
    assert_eq!(node_span(&root.children[0], 10.0), (1.0, 8.0));
    assert_eq!(node_cost_total(&root), 0.02);
    assert_eq!(slowest_id(&root), Some("t1".to_string()));
    assert_eq!(axis_end(8.0, 1.0), 10.0);
    let collapsed = BTreeSet::from(["sub".to_string()]);
    assert_eq!(flatten_trace(&root, &collapsed).len(), 2);
}

fn waterfall_app() -> Element {
    rsx! { RunTimingWaterfall { trace_tree: trace() } }
}

#[test]
fn waterfall_renders_heading_and_slowest_tag() {
    let html = render(waterfall_app);
    assert!(html.contains("Slowest"));
    assert!(html.contains("role=\"tree\""));
    assert!(html.contains("Done"));
}

/// The gallery's live digest run: seven nodes, three levels, the fact checker's branch in flight.
fn digest() -> TraceNode {
    fn priced(mut node: TraceNode, label: &str, cost: f64) -> TraceNode {
        node.node_label = label.into();
        node.node_cost = Some(cost);
        node
    }
    fn metered(
        mut node: TraceNode,
        label: &str,
        cost: f64,
        prompt: f64,
        completion: f64,
    ) -> TraceNode {
        node.prompt_tokens = Some(prompt);
        node.completion_tokens = Some(completion);
        priced(node, label, cost)
    }
    let outline = metered(
        trace_node("outline", NodeType::Model, 0.0, Some(1.5)),
        "Outline sections",
        0.05,
        1400.0,
        300.0,
    );
    let lookup = priced(
        trace_node("lookup", NodeType::Tool, 1.5, Some(2.5)),
        "lookup_figures",
        0.02,
    );
    let verify = metered(
        trace_node("verify", NodeType::Model, 2.5, None),
        "Verify claims",
        0.06,
        800.0,
        300.0,
    );
    let mut fact = trace_node("fact", NodeType::Subagent, 1.5, None);
    fact.node_label = "Fact checker".into();
    fact.children = vec![lookup, verify];
    let fetch = priced(
        trace_node("fetch", NodeType::Tool, 2.0, Some(3.0)),
        "Fetch last week's tickets",
        0.01,
    );
    let write = metered(
        trace_node("write", NodeType::Model, 3.0, Some(8.0)),
        "Write the draft",
        0.17,
        2600.0,
        800.0,
    );
    let mut root = trace_node("root", NodeType::Agent, 0.0, None);
    root.node_label = "Draft the weekly digest".into();
    root.children = vec![outline, fact, fetch, write];
    root
}

fn digest_app() -> Element {
    rsx! { RunTimingWaterfall { trace_tree: digest(), clock_point: Some(9.0), heading: "Digest run" } }
}

fn digest_collapsed_app() -> Element {
    rsx! {
        RunTimingWaterfall {
            trace_tree: digest(),
            clock_point: Some(9.0),
            heading: "Digest run",
            collapsed_ids: Some(vec!["fact".to_string()]),
        }
    }
}

#[test]
fn digest_run_renders_seven_nodes_on_three_levels_with_every_branch_open() {
    let html = render(digest_app);
    assert_eq!(html.matches("role=\"treeitem\"").count(), 7, "{html}");
    assert_eq!(html.matches("aria-level=\"3\"").count(), 2, "{html}");
    assert_eq!(html.matches("aria-expanded=\"true\"").count(), 2, "{html}");
    assert_eq!(html.matches("aria-expanded=\"false\"").count(), 0, "{html}");
}

#[test]
fn digest_run_totals_are_the_sums_over_its_nodes() {
    let root = digest();
    assert!((node_cost_total(&root) - 0.31).abs() < 1e-9);
    assert_eq!(node_tokens_total(&root), 6200.0);
    assert_eq!(counts(&root), (3, 2, 0));
    assert_eq!(node_span(&root, 9.0), (0.0, 9.0));
    let html = render(digest_app);
    assert!(html.contains("Token volume"), "{html}");
    assert!(html.contains("6,200"), "{html}");
    assert!(html.contains("9 seconds"), "{html}");
    assert!(html.contains("$0.31"), "{html}");
}

#[test]
fn digest_run_reads_in_flight_and_leaves_no_panel_open() {
    let html = render(digest_app);
    assert!(html.contains("In flight"), "{html}");
    assert!(!html.contains("role=\"dialog\""), "{html}");
    assert!(html.contains("width: 90.000%"), "{html}");
    assert!(html.contains("kit-wf__clock"), "{html}");
}

#[test]
fn digest_run_flags_only_the_longest_finished_call_write_the_draft() {
    assert_eq!(slowest_id(&digest()), Some("write".to_string()));
    let html = render(digest_app);
    assert_eq!(html.matches("data-slowest=\"true\"").count(), 1, "{html}");
    assert_eq!(html.matches("Slowest").count(), 1, "{html}");
}

#[test]
fn collapsing_the_fact_checker_hides_its_two_rows_and_draws_them_as_ticks() {
    let html = render(digest_collapsed_app);
    assert_eq!(html.matches("role=\"treeitem\"").count(), 5, "{html}");
    assert_eq!(html.matches("class=\"kit-wf__tick\"").count(), 2, "{html}");
    assert_eq!(html.matches("aria-expanded=\"false\"").count(), 1, "{html}");
}

#[test]
fn digest_run_keys_each_node_kind_with_a_swatch() {
    let html = render(digest_app);
    for kind in ["agent", "model", "tool", "subagent"] {
        assert_eq!(
            html.matches(&format!("data-key=\"{kind}\"")).count(),
            1,
            "{html}"
        );
    }
}
