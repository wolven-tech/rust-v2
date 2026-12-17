//! Design review fixes that are structural: every categorical encoding carries a keyed legend.

use crate::common::{count, render};
use dioxus::prelude::*;
use rv2_kit::components::context_treemap::{Block, BlockKind, ContextTreemap};

fn block(key: &str, kind: BlockKind, tokens: f64) -> Block {
    Block {
        block_key: key.into(),
        block_label: key.into(),
        block_kind: kind,
        token_count: tokens,
        block_note: None,
        sub_items: Vec::new(),
    }
}

fn treemap_app() -> Element {
    rsx! {
        ContextTreemap {
            block_list: vec![
                block("system", BlockKind::Instructions, 4000.0),
                block("chat", BlockKind::Conversation, 9000.0),
                block("shell", BlockKind::ToolOutput, 2000.0),
                block("chat-2", BlockKind::Conversation, 1000.0),
            ],
            window_size: 64000.0,
        }
    }
}

#[test]
fn context_treemap_legend_lists_each_kind_once_with_a_swatch() {
    let html = render(treemap_app);
    assert_eq!(count(&html, "kit-tmap__legend-row"), 3, "{html}");
    assert_eq!(count(&html, "kit-tmap__legend-swatch"), 3, "{html}");
}
