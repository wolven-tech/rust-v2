use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn SubRunTreeDemo() -> Element {
    use rv2_kit::agents::sub_run_tree::{Node, NodePhase, ResolveChoice, SubRunTree};
    let mut last = use_signal(String::new);
    let node = |key: &str, caption: &str, phase: NodePhase, branches: Vec<Node>| Node {
        node_key: key.into(),
        caption: caption.into(),
        brief: format!("{caption} brief"),
        model_tag: Some("model A".into()),
        tool_marks: vec![],
        phase,
        spend: 0.12,
        began_at_ms: Some(NOW_MS - 60_000),
        ended_at_ms: None,
        needs_text: None,
        fault_text: None,
        branches,
    };
    let mut errored = node("n3", "Lint pass", NodePhase::Errored, vec![]);
    errored.fault_text = Some("Lint exited 2".into());
    let mut waiting = node(
        "n4",
        "Pick the release date",
        NodePhase::AwaitingInput,
        vec![],
    );
    waiting.needs_text = Some("Which date?".into());
    let mut collect = node("n5", "Collect commits", NodePhase::Complete, vec![]);
    collect.began_at_ms = Some(NOW_MS - 300_000);
    collect.ended_at_ms = Some(NOW_MS - 240_000);
    collect.spend = 0.04;
    let mut changelog = node("n2", "Changelog", NodePhase::Complete, vec![collect]);
    changelog.began_at_ms = Some(NOW_MS - 300_000);
    changelog.ended_at_ms = Some(NOW_MS - 150_000);
    changelog.spend = 0.09;
    let mut summarise = node("n7", "Summarise PRs", NodePhase::Active, vec![]);
    summarise.began_at_ms = Some(NOW_MS - 120_000);
    summarise.spend = 0.21;
    let mut tone = node("n8", "Tone check", NodePhase::Pending, vec![]);
    tone.spend = 0.0;
    let draft = node(
        "n6",
        "Draft notes",
        NodePhase::Active,
        vec![summarise, tone],
    );
    let mut publish = node("n9", "Publish", NodePhase::Pending, vec![]);
    publish.spend = 0.0;
    let root = node(
        "n1",
        "Release",
        NodePhase::Active,
        vec![changelog, draft, errored, waiting, publish],
    );
    rsx! {
        Item { slug: "sub-run-tree", name: "SubRunTree",
            SubRunTree {
                root_node: Some(root),
                clock_ms: gallery_now(),
                default_folded_keys: vec!["n2".to_string()],
                on_node_pick: move |n: Node| last.set(format!("pick {}", n.node_key)),
                on_node_resolve: move |(n, c): (Node, ResolveChoice)| last.set(format!("{c:?} {}", n.node_key)),
                on_folded_change: move |k: Vec<String>| last.set(format!("folded {}", k.len())),
            }
            div { class: "gl-out", "data-out": "sub-run-tree", "{last()}" }
        }
    }
}
