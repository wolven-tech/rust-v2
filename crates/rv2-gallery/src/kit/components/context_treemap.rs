use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ContextTreemapDemo() -> Element {
    use rv2_kit::components::context_treemap::{
        AgentOption, Block, BlockKind, CompactionRecord, ContextTreemap, View,
    };
    let mut last = use_signal(String::new);
    let mut view = use_signal(|| View::Before);
    let block = |key: &str, label: &str, kind: BlockKind, tokens: f64| Block {
        block_key: key.into(),
        block_label: label.into(),
        block_kind: kind,
        token_count: tokens,
        block_note: None,
        sub_items: vec![],
    };
    let blocks = vec![
        block("ins", "Instructions", BlockKind::Instructions, 4_000.0),
        block("doc", "Spec document", BlockKind::Document, 26_000.0),
        block("conv", "Conversation", BlockKind::Conversation, 18_000.0),
        block("tool", "Tool output", BlockKind::ToolOutput, 9_000.0),
    ];
    let compaction_record = CompactionRecord {
        pre_blocks: vec![
            block("ins", "Instructions", BlockKind::Instructions, 4_000.0),
            block("doc", "Spec document", BlockKind::Document, 26_000.0),
            block("conv", "Conversation", BlockKind::Conversation, 64_000.0),
            block("tool", "Tool output", BlockKind::ToolOutput, 30_000.0),
        ],
        folded_keys: vec!["conv".into()],
        removed_keys: vec!["tool".into()],
        digest_text: Some(
            "Older chat folded into a summary; one large tool output dropped.".into(),
        ),
    };
    rsx! {
        Item { slug: "context-treemap", name: "ContextTreemap",
            ContextTreemap {
                block_list: blocks,
                compaction_record: Some(compaction_record),
                window_size: 200_000.0,
                model_name: "Model A",
                agent_options: vec![AgentOption { agent_id: "a".into(), agent_name: "Writer".into(), window_size: 200_000.0 }],
                active_agent_id: Some("a".to_string()),
                active_view: Some(view()),
                on_view_change: move |v: View| {
                    last.set(format!("view {v:?}"));
                    view.set(v);
                },
                on_block_pick: move |b: Option<Block>| last.set(format!("pick {}", b.map(|x| x.block_key).unwrap_or("none".into()))),
                status_text: Some("Estimated".to_string()),
            }
            div { class: "gl-out", "data-out": "context-treemap", "{last()}" }
        }
    }
}
