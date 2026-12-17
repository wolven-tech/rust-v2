//! Chart lane tests: pure chart maths and SSR renders of each chart component.

use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::part_of_total_card::{Part, PartOfTotalCard, ranked_parts, total_amount};

#[test]
fn parts_rank_descending_and_keep_ties_in_input_order() {
    let parts = vec![
        Part {
            part_key: None,
            part_name: "A".into(),
            part_amount: 5.0,
            part_color: None,
        },
        Part {
            part_key: None,
            part_name: "B".into(),
            part_amount: 9.0,
            part_color: None,
        },
        Part {
            part_key: None,
            part_name: "C".into(),
            part_amount: 5.0,
            part_color: None,
        },
    ];
    assert_eq!(ranked_parts(&parts), vec![1, 0, 2]);
    assert_eq!(total_amount(&parts), 19.0);
}

fn part_total_app() -> Element {
    rsx! {
        PartOfTotalCard {
            part_entries: vec![
                Part { part_key: Some("x".into()), part_name: "Search".into(), part_amount: 300.0, part_color: None },
                Part { part_key: Some("y".into()), part_name: "Code".into(), part_amount: 700.0, part_color: None },
            ],
            change_pct: -3.0,
        }
    }
}

#[test]
fn part_card_names_top_part_and_negative_change() {
    let html = render(part_total_app);
    assert!(html.contains("Top part: Code"));
    assert!(html.contains("data-negative=\"true\""));
    assert!(html.contains("-3.0%"));
}

fn part_total_hidden_app() -> Element {
    rsx! {
        PartOfTotalCard {
            part_entries: vec![Part { part_key: None, part_name: "Only".into(), part_amount: 1.0, part_color: None }],
            show_trailing: false,
        }
    }
}

#[test]
fn part_card_trailing_row_can_be_hidden() {
    assert!(!render(part_total_hidden_app).contains("Top part:"));
}
