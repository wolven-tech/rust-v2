//! Chart lane tests: pure chart maths and SSR renders of each chart component.

use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::context_fill_grid::{
    ContextItem, ContextPart, FillLevel, allocate_cells, cell_count, fill_level, part_tokens,
};

#[test]
fn context_cells_follow_tokens_and_levels() {
    assert_eq!(cell_count(1.0, 1000.0, 100), 1);
    assert_eq!(cell_count(0.0, 1000.0, 100), 0);
    assert_eq!(
        allocate_cells(&[500.0, 300.0, 400.0], 1000.0, 100),
        vec![50, 30, 20]
    );
    assert_eq!(fill_level(0.85, 0.8, 0.95), FillLevel::Caution);
    assert_eq!(fill_level(0.96, 0.8, 0.95), FillLevel::Full);
}

#[test]
fn context_part_with_items_sums_them() {
    let part = ContextPart {
        part_key: "files".into(),
        part_name: "Files".into(),
        token_count: Some(999.0),
        sub_items: vec![
            ContextItem {
                item_key: "a".into(),
                item_name: "a.rs".into(),
                item_tokens: 10.0,
            },
            ContextItem {
                item_key: "b".into(),
                item_name: "b.rs".into(),
                item_tokens: 5.0,
            },
        ],
        is_locked: false,
        can_compact: true,
        part_color: None,
    };
    assert_eq!(part_tokens(&part), 15.0);
}

fn context_app() -> Element {
    rsx! {
        rv2_kit::components::context_fill_grid::ContextFillGrid {
            part_list: vec![ContextPart {
                part_key: "sys".into(),
                part_name: "System".into(),
                token_count: Some(2000.0),
                sub_items: vec![],
                is_locked: true,
                can_compact: false,
                part_color: None,
            }],
            window_size: 10000.0,
            model_name: "model-x",
        }
    }
}

#[test]
fn context_grid_reports_used_tokens() {
    let html = render(context_app);
    assert!(html.contains("2000 of 10000 tokens used"));
    assert!(html.contains("20%"));
}
