use crate::common::{render, rule_body};
use dioxus::prelude::*;
use rv2_kit::components::sheet_grid::{
    Cell, CheckState, Column, ColumnKind, GridRow, History, SheetGrid, TagTone, Tone, copy_text,
    format_number, header_check, move_cell, next_sort, parse_paste, paste_into,
};
use std::collections::BTreeMap;

#[test]
fn tag_column_minimum_width_holds_the_widest_chip() {
    use rv2_kit::components::sheet_grid::{Column, ColumnKind, GridRow, SheetGrid, tag_min_width};
    assert_eq!(
        tag_min_width(&["Due".to_string(), "Needs review".to_string()]),
        12 * 7 + 16
    );
    fn app() -> Element {
        let mut tag = Column::new("status", "Status", ColumnKind::Tag);
        tag.column_width = Some(80);
        tag.tag_choices = vec!["Needs review".to_string()];
        let row = GridRow {
            row_id: "r1".into(),
            ..GridRow::default()
        };
        rsx! {
            SheetGrid { grid_heading: "Renewals", grid_columns: vec![tag], grid_rows: vec![row], read_only: true }
        }
    }
    let html = render(app);
    assert!(html.contains(&format!("min-width: {}px", 12 * 7 + 16)));
}

#[test]
fn footer_count_and_hint_sit_in_one_status_group_after_add_row() {
    use rv2_kit::components::sheet_grid::{Column, ColumnKind, SheetGrid};
    fn app() -> Element {
        rsx! {
            SheetGrid { grid_heading: "Renewals", grid_columns: vec![Column::new("name", "Name", ColumnKind::Text)] }
        }
    }
    let html = render(app);
    let add = html.find("class=\"kit-sg__add\"").expect("add row");
    let status = html.find("class=\"kit-sg__status\"").expect("status group");
    let count = html.find("class=\"kit-sg__count\"").expect("count");
    let hint = html.find("class=\"kit-sg__hint\"").expect("hint");
    assert!(add < status && status < count && count < hint);
}

#[test]
fn sheet_chips_stay_whole_and_the_status_group_takes_its_own_phone_row() {
    let css = include_str!("../../assets/sheet-grid.css");
    assert!(rule_body(css, ".kit-sg__chip {").contains("white-space: nowrap"));
    assert!(css.contains(".kit-sg__status { flex: 1 1 100%; margin-left: 0; }"));
}

#[test]
fn sheet_moves_clamp_and_jump_to_edges() {
    let start = Cell { row: 0, col: 0 };
    assert_eq!(move_cell(start, 3, 3, (-1, 0), false), start);
    assert_eq!(
        move_cell(start, 3, 3, (1, 1), true),
        Cell { row: 2, col: 2 }
    );
}

#[test]
fn sheet_copy_and_paste_round_trip_tsv() {
    let columns = vec![
        Column::new("a", "A", ColumnKind::Text),
        Column::new("b", "B", ColumnKind::Number),
    ];
    let mut rows = vec![
        GridRow {
            row_id: "1".into(),
            row_logo: None,
            values: [
                ("a".to_string(), "x".to_string()),
                ("b".to_string(), "1".to_string()),
            ]
            .into_iter()
            .collect(),
        },
        GridRow {
            row_id: "2".into(),
            row_logo: None,
            values: Default::default(),
        },
    ];
    assert_eq!(copy_text(&rows, &columns, (0, 1, 0, 1)), "x\t1\n\t");
    let grid = parse_paste("p\tq\nr\ts");
    paste_into(&mut rows, &columns, Cell { row: 0, col: 0 }, &grid);
    assert_eq!(rows[1].values.get("b").map(String::as_str), Some("s"));
}

#[test]
fn sheet_sort_header_check_and_numbers() {
    assert_eq!(next_sort(None, 1), Some((1, true)));
    assert_eq!(next_sort(Some((1, true)), 1), Some((1, false)));
    assert_eq!(header_check(1, 3), CheckState::Mixed);
    assert_eq!(format_number("1234567.5"), "1,234,567.5");
    assert_eq!(format_number("-4200"), "−4,200");
}

#[test]
fn sheet_history_caps_undo_and_clears_redo() {
    let mut history = History::default();
    history.record(1);
    assert_eq!(history.undo(2), Some(1));
    assert_eq!(history.redo(1), Some(2));
    for i in 0..150 {
        history.record(i);
    }
    let mut undone = 0;
    while history.undo(0).is_some() {
        undone += 1;
    }
    assert_eq!(undone, 100);
}

#[test]
fn sheet_renders_grid_roles() {
    let html = render(|| {
        rsx! {
            rv2_kit::components::sheet_grid::SheetGrid {
                grid_columns: vec![Column::new("a", "Name", ColumnKind::Title)],
                grid_rows: vec![GridRow { row_id: "r".into(), row_logo: None, values: Default::default() }],
                read_only: true,
            }
        }
    });
    assert!(html.contains("role=\"grid\""));
    assert!(!html.contains("Add row"));
}

#[test]
fn sheet_edits_read_back_in_column_order() {
    use rv2_kit::components::sheet_grid::GridRow;
    use rv2_kit::screens::decision_queue::sheet_rows_back;
    let grid = vec![GridRow {
        row_id: "r0".into(),
        row_logo: None,
        values: BTreeMap::from([
            ("c0".to_string(), "Order 1042".to_string()),
            ("c1".to_string(), "$700".to_string()),
        ]),
    }];
    assert_eq!(
        sheet_rows_back(2, &grid),
        vec![vec!["Order 1042".to_string(), "$700".to_string()]]
    );
}

#[test]
fn sheet_tab_moves_right_and_wraps_to_the_next_row() {
    use rv2_kit::components::sheet_grid::{Cell, tab_cell};
    let at = |row, col| Cell { row, col };
    assert_eq!(tab_cell(at(0, 0), 3, 2, false), Some(at(0, 1)));
    assert_eq!(tab_cell(at(0, 1), 3, 2, false), Some(at(1, 0)));
    assert_eq!(tab_cell(at(2, 1), 3, 2, false), None);
    assert_eq!(tab_cell(at(1, 0), 3, 2, true), Some(at(0, 1)));
    assert_eq!(tab_cell(at(0, 0), 3, 2, true), None);
    assert_eq!(tab_cell(at(0, 0), 0, 2, false), None);
}

fn columns() -> Vec<Column> {
    vec![
        Column::new("title", "Tool", ColumnKind::Title),
        Column {
            tag_choices: ["Core", "Trial"].map(String::from).to_vec(),
            ..Column::new("tag", "Status", ColumnKind::Tag)
        },
        Column::new("link", "Site", ColumnKind::Link),
        Column::new("renews", "Renews", ColumnKind::Text),
    ]
}

fn rows() -> Vec<GridRow> {
    [
        (
            "ledger",
            "Ledger Pro",
            "Core",
            "ledgerpro.example",
            "2027-03-01",
        ),
        (
            "mailroom",
            "Mailroom",
            "Trial",
            "mailroom.example",
            "2027-01-15",
        ),
        (
            "pixel",
            "Pixel Tools",
            "Core",
            "pixeltools.example",
            "2026-12-09",
        ),
        (
            "atlas",
            "Atlas Notes",
            "Core",
            "atlas.example",
            "2027-06-30",
        ),
        (
            "forms",
            "Old Forms",
            "Trial",
            "oldforms.example",
            "2026-11-30",
        ),
    ]
    .into_iter()
    .map(|(id, title, tag, site, renews)| GridRow {
        row_id: id.into(),
        row_logo: None,
        values: BTreeMap::from([
            ("title".to_string(), title.to_string()),
            ("tag".to_string(), tag.to_string()),
            ("link".to_string(), site.to_string()),
            ("renews".to_string(), renews.to_string()),
        ]),
    })
    .collect()
}

fn tones() -> Vec<TagTone> {
    vec![
        TagTone {
            tag: "Core".into(),
            tone: Tone::Positive,
        },
        TagTone {
            tag: "Trial".into(),
            tone: Tone::Caution,
        },
    ]
}

fn card(read_only: bool) -> String {
    let app: fn() -> Element = if read_only {
        || {
            rsx! {
                SheetGrid {
                    grid_heading: "Tool renewals",
                    grid_columns: columns(),
                    grid_rows: rows(),
                    tag_tones: tones(),
                    read_only: true,
                }
            }
        }
    } else {
        || {
            rsx! {
                SheetGrid {
                    grid_heading: "Tool renewals",
                    grid_columns: columns(),
                    grid_rows: rows(),
                    tag_tones: tones(),
                }
            }
        }
    };
    render(app)
}

#[test]
fn card_stacks_title_row_then_grid_then_footer() {
    let html = card(false);
    let title = html.find("kit-sg__title").expect("title row");
    let scroll = html.find("kit-sg__scroll").expect("grid");
    let footer = html.find("kit-sg__foot").expect("footer");
    assert!(title < scroll && scroll < footer);
}

#[test]
fn header_row_leads_with_a_checkbox_then_sorts_title_tag_link_text() {
    let html = card(false);
    assert_eq!(html.matches("class=\"kit-sg__head-cell\"").count(), 4);
    let first_head = html.find("class=\"kit-sg__head-cell\"").expect("header");
    let heads = &html[first_head..];
    let order: Vec<usize> = ["Tool", "Status", "Site", "Renews"]
        .iter()
        .map(|label| heads.find(label).expect("head label"))
        .collect();
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(html.find("Select all rows").expect("select all") < first_head);
}

#[test]
fn body_shows_five_rows_with_a_logo_tile_chip_host_and_date_text() {
    let html = card(false);
    assert_eq!(html.matches("aria-rowindex").count(), 5);
    assert_eq!(html.matches("class=\"kit-sg__tile\"").count(), 5);
    assert_eq!(html.matches("class=\"kit-sg__chip\"").count(), 5);
    assert!(html.contains("data-tone=\"positive\""));
    assert!(html.contains("ledgerpro.example"));
    assert!(html.contains("2027-03-01"));
}

#[test]
fn footer_holds_add_row_then_count_and_editing_hint() {
    let html = card(false);
    let add = html.find("Add row").expect("add row");
    let count = html.find("5 rows").expect("count");
    let hint = html.find("Double-click a cell to edit").expect("hint");
    assert!(add < count && count < hint);
}

#[test]
fn rest_state_selects_nothing_edits_nothing_and_sorts_nothing() {
    let html = card(false);
    assert!(!html.contains("data-selected"));
    assert!(!html.contains("data-active"));
    assert!(!html.contains("kit-sg__editor"));
    assert!(!html.contains("aria-sort=\"ascending\""));
    assert!(!html.contains("aria-sort=\"descending\""));
}

#[test]
fn read_only_grid_drops_add_row_and_the_editing_hint_but_keeps_checkboxes() {
    let html = card(true);
    assert!(!html.contains("Add row"));
    assert!(!html.contains("Double-click a cell to edit"));
    assert!(html.contains("class=\"kit-sg__check\""));
    assert!(html.contains("5 rows"));
}

#[test]
fn sheet_grid_stylesheet_names_no_literal_colour_in_its_rules() {
    let css = include_str!("../../assets/sheet-grid.css");
    assert!(!css.contains('#'));
    assert!(!css.contains("rgb("));
}
