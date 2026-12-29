use crate::common::{count, render};
use dioxus::prelude::*;
use rv2_kit::components::context_treemap::{
    Block, BlockKind, ContextTreemap, fill_state, tile_rects,
};

#[test]
fn treemap_tiles_plus_free_fill_the_window() {
    let rects = tile_rects(&[300.0, 200.0], 1000.0);
    assert_eq!(rects.len(), 3);
    let area: f64 = rects.iter().map(|r| r.w * r.h).sum();
    assert!((area - 10_000.0).abs() < 1e-6);
    assert_eq!(fill_state(1200.0, 1000.0), ("full".to_string(), true));
}

fn treemap_app() -> Element {
    rsx! {
        ContextTreemap {
            block_list: vec![
                Block { block_key: "sys".into(), block_label: "Instructions".into(), block_kind: BlockKind::Instructions, token_count: 300.0, block_note: None, sub_items: vec![] },
                Block { block_key: "conv".into(), block_label: "Conversation".into(), block_kind: BlockKind::Conversation, token_count: 200.0, block_note: None, sub_items: vec!["turn 1".into()] },
            ],
            window_size: 1000.0,
            model_name: "model-x",
        }
    }
}

#[test]
fn treemap_renders_tiles_and_no_compaction_note() {
    let html = render(treemap_app);
    assert!(html.contains("No compaction has run"));
    assert!(html.contains("data-kind=\"conversation\""));
}

#[test]
fn free_space_label_announces_its_share_of_the_area_not_its_width() {
    let rects = tile_rects(&[300.0, 500.0], 1000.0);
    let free = rects.last().unwrap();
    assert!(
        (free.w - 20.0).abs() > 1.0,
        "fixture must make width differ from share"
    );
    fn app() -> Element {
        rsx! {
            ContextTreemap {
                block_list: vec![
                    Block { block_key: "sys".into(), block_label: "Instructions".into(), block_kind: BlockKind::Instructions, token_count: 300.0, block_note: None, sub_items: vec![] },
                    Block { block_key: "conv".into(), block_label: "Conversation".into(), block_kind: BlockKind::Conversation, token_count: 500.0, block_note: None, sub_items: vec![] },
                ],
                window_size: 1000.0,
                model_name: "model-x",
            }
        }
    }
    let html = render(app);
    assert!(html.contains("Free space, 20%"), "{html}");
}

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

fn legend_treemap_app() -> Element {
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
    let html = render(legend_treemap_app);
    assert_eq!(count(&html, "kit-tmap__legend-row"), 3, "{html}");
    assert_eq!(count(&html, "kit-tmap__legend-swatch"), 3, "{html}");
}
