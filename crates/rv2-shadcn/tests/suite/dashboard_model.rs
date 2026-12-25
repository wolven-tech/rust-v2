//! The dashboard data table's model: sort, select all, paging, column
//! visibility and keyboard reordering.

use rv2_shadcn::blocks::dashboard_01::table_model::{DocRow, SortDir, TableModel, reorder_key};

fn rows(count: u32) -> Vec<DocRow> {
    (1..=count)
        .map(|id| DocRow {
            id,
            header: format!("Section {:02}", (count + 1 - id)),
            kind: if id % 2 == 0 {
                "Narrative".into()
            } else {
                "Technical content".into()
            },
            status: if id % 3 == 0 {
                "Done".into()
            } else {
                "In Process".into()
            },
            target: format!("{}", id * 3),
            limit: format!("{}", id * 2),
            reviewer: "Eddie Lake".into(),
        })
        .collect()
}

#[test]
fn sorting_cycles_ascending_descending_off() {
    let mut table = TableModel::new(rows(3), 10);
    table.toggle_sort("header");
    assert_eq!(table.sort, Some(("header".to_string(), SortDir::Asc)));
    let ids: Vec<u32> = table.ordered().iter().map(|row| row.id).collect();
    assert_eq!(ids, vec![3, 2, 1]);
    table.toggle_sort("header");
    let ids: Vec<u32> = table.ordered().iter().map(|row| row.id).collect();
    assert_eq!(ids, vec![1, 2, 3]);
    table.toggle_sort("header");
    assert_eq!(table.sort, None);
}

#[test]
fn numeric_columns_sort_by_value_not_text() {
    let mut table = TableModel::new(rows(12), 20);
    table.toggle_sort("target");
    let targets: Vec<String> = table
        .ordered()
        .iter()
        .map(|row| row.target.clone())
        .collect();
    assert_eq!(targets.first().map(String::as_str), Some("3"));
    assert_eq!(targets.last().map(String::as_str), Some("36"));
}

#[test]
fn select_all_covers_the_page_and_toggles_back() {
    let mut table = TableModel::new(rows(15), 10);
    table.toggle_row(1);
    assert!(table.page_some_selected());
    table.toggle_page();
    assert!(table.page_all_selected());
    assert_eq!(table.selected.len(), 10);
    table.toggle_page();
    assert!(table.selected.is_empty());
}

#[test]
fn paging_clamps_and_reports_its_ends() {
    let mut table = TableModel::new(rows(25), 10);
    assert_eq!(table.page_count(), 3);
    assert!(!table.can_previous());
    table.set_page(9);
    assert_eq!(table.page, 2);
    assert_eq!(table.page_rows().len(), 5);
    assert!(!table.can_next());
    table.set_page_size(30);
    assert_eq!(table.page, 0);
    assert_eq!(table.page_count(), 1);
}

#[test]
fn columns_hide_and_show() {
    let mut table = TableModel::new(rows(2), 10);
    assert!(table.is_visible("status"));
    table.toggle_column("status");
    assert!(!table.is_visible("status"));
    table.toggle_column("status");
    assert!(table.is_visible("status"));
}

#[test]
fn rows_move_up_and_down_by_keyboard_and_by_drop() {
    let mut table = TableModel::new(rows(4), 10);
    assert_eq!(reorder_key("ArrowDown"), Some(1));
    assert_eq!(reorder_key("ArrowUp"), Some(-1));
    assert_eq!(reorder_key("Enter"), None);
    table.move_row(1, reorder_key("ArrowDown").unwrap());
    let ids: Vec<u32> = table.rows.iter().map(|row| row.id).collect();
    assert_eq!(ids, vec![2, 1, 3, 4]);
    table.move_row(2, -1);
    let ids: Vec<u32> = table.rows.iter().map(|row| row.id).collect();
    assert_eq!(ids, vec![2, 1, 3, 4], "already first");
    table.move_row_to(4, 2);
    let ids: Vec<u32> = table.rows.iter().map(|row| row.id).collect();
    assert_eq!(ids, vec![4, 2, 1, 3]);
}

#[test]
fn the_dashboard_renders_cards_chart_and_a_paged_table() {
    fn app() -> dioxus::prelude::Element {
        use dioxus::prelude::*;
        rsx! { rv2_shadcn::blocks::dashboard_01::Dashboard01 {} }
    }
    let mut dom = dioxus::prelude::VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("Total Revenue"), "cards");
    assert!(html.contains("Total Visitors"), "chart");
    assert!(html.contains("<path"), "area marks");
    assert!(html.contains("Page 1 of 7"), "68 rows at 10 per page");
    assert_eq!(
        html.matches(r#"aria-label="Drag to reorder""#).count(),
        10,
        "one handle per row"
    );
    assert!(
        html.contains("sh:fill-success"),
        "Done status icon is bridged, not a raw hue"
    );
}
