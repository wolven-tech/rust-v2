//! SSR and pure-logic checks for the parallel work grid: the keyed state legend, grid keyboard moves, and the resting grid.

use crate::common::{count, render};
use dioxus::prelude::*;
use rv2_kit::components::parallel_work_grid::{
    GridMove, Item, ItemState, ParallelWorkGrid, cell_after,
};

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

#[test]
fn arrow_down_moves_one_full_row_of_the_auto_fill_grid() {
    assert_eq!(cell_after(0, GridMove::Down, 20, 60), 20);
    assert_eq!(cell_after(25, GridMove::Up, 20, 60), 5);
    assert_eq!(cell_after(5, GridMove::Up, 20, 60), 5);
    assert_eq!(cell_after(45, GridMove::Down, 20, 60), 59);
    assert_eq!(cell_after(3, GridMove::Next, 20, 60), 4);
    assert_eq!(cell_after(0, GridMove::Prev, 20, 60), 0);
    assert_eq!(cell_after(7, GridMove::Last, 20, 60), 59);
    assert_eq!(cell_after(7, GridMove::First, 0, 60), 0);
    assert_eq!(
        cell_after(0, GridMove::Down, 0, 60),
        1,
        "an unmeasured grid steps at least one cell"
    );
}

fn resting_grid_app() -> Element {
    let items: Vec<Item> = (0..16)
        .map(|n| Item {
            item_id: format!("chunk-{n}"),
            item_label: format!("Chunk {}", n + 1),
            item_state: ItemState::Done,
            worker_name: Some("Worker".into()),
            start_offset: Some(0.0),
            end_offset: Some(4.0),
            item_cost: Some(0.03),
            attempt_count: 1,
            output_value: Some("ok".into()),
            error_text: None,
        })
        .collect();
    rsx! {
        ParallelWorkGrid { job_items: items, job_name: "Translate 16 chunks", concurrency: Some(3) }
    }
}

#[test]
fn parallel_work_grid_at_rest_draws_cells_and_no_details_popover() {
    let html = render(resting_grid_app);
    assert_eq!(html.matches("role=\"gridcell\"").count(), 16);
    assert!(!html.contains("kit-pwg__details"));
}
