use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::agents::sub_run_tree::{
    Node, NodePhase, SubRunTree, elapsed_ms as node_elapsed, subtree_spend, summarize, visible_keys,
};

fn unit(key: &str, phase: NodePhase, spend: f64, branches: Vec<Node>) -> Node {
    Node {
        node_key: key.to_string(),
        caption: key.to_string(),
        brief: String::new(),
        model_tag: None,
        tool_marks: Vec::new(),
        phase,
        spend,
        began_at_ms: Some(0),
        ended_at_ms: None,
        needs_text: None,
        fault_text: None,
        branches,
    }
}

#[test]
fn folded_branch_hides_children_and_totals_match() {
    let root = unit(
        "root",
        NodePhase::Active,
        1.0,
        vec![
            unit("a", NodePhase::Complete, 2.0, vec![]),
            unit("b", NodePhase::Errored, 3.0, vec![]),
        ],
    );
    assert_eq!(subtree_spend(&root), 6.0);
    let summary = summarize(Some(&root));
    assert_eq!(summary.units, 3);
    assert_eq!(summary.errored, 1);
    assert_eq!(visible_keys(&root, &["root".to_string()]), vec!["root"]);
    assert_eq!(visible_keys(&root, &[]), vec!["root", "a", "b"]);
}

#[test]
fn pending_unit_has_no_elapsed_and_active_counts_to_clock() {
    let mut active = unit("x", NodePhase::Active, 0.0, vec![]);
    active.began_at_ms = Some(1_000);
    assert_eq!(node_elapsed(&active, 4_000), Some(3_000));
    let pending = unit("p", NodePhase::Pending, 0.0, vec![]);
    assert_eq!(node_elapsed(&pending, 4_000), None);
}

#[test]
fn sub_run_tree_renders_wait_badge_and_summary() {
    let html = render(|| {
        let root = unit(
            "root",
            NodePhase::AwaitingInput,
            1.0,
            vec![unit("child", NodePhase::Complete, 2.0, vec![])],
        );
        rsx! { SubRunTree { root_node: root, heading: "Job" } }
    });
    assert!(html.contains("Needs you"));
    assert!(html.contains("1 awaiting input"));
}
