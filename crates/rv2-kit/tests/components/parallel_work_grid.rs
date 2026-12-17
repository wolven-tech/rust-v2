//! Design review fixes that are structural: every categorical encoding carries a keyed legend.

use crate::common::{count, render};
use dioxus::prelude::*;
use rv2_kit::components::parallel_work_grid::{Item, ItemState, ParallelWorkGrid};

fn grid_app() -> Element {
    let item = |id: &str, state: ItemState| Item {
        item_id: id.into(),
        item_label: id.into(),
        item_state: state,
        worker_name: None,
        start_offset: None,
        end_offset: None,
        item_cost: None,
        attempt_count: 1,
        output_value: None,
        error_text: None,
    };
    rsx! {
        ParallelWorkGrid {
            job_items: vec![
                item("a", ItemState::Done),
                item("b", ItemState::InProgress),
                item("c", ItemState::Retrying),
                item("d", ItemState::Failed),
            ],
        }
    }
}

#[test]
fn parallel_work_grid_filter_chips_carry_a_swatch_for_each_state() {
    let html = render(grid_app);
    assert_eq!(count(&html, "kit-pwg__swatch"), 4, "{html}");
    assert!(html.contains("data-state=\"InProgress\""));
    assert!(html.contains(">In progress<"));
}
