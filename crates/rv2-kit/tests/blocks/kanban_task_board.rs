use crate::common::render;
use crate::sales_breakdown_app;
use dioxus::prelude::*;
use rv2_kit::blocks::kanban_task_board::{
    KanbanTaskBoard, StatusColumn, WorkItem, due_words, filter_items, keyboard_move_words,
    move_column, move_to_status, reorder_in_column,
};

fn work_item(
    id: &str,
    identifier: &str,
    status: &str,
    assignee: Option<&str>,
    pr: Option<&str>,
) -> WorkItem {
    WorkItem {
        id: id.into(),
        identifier_line: identifier.into(),
        title: format!("Task {id}"),
        status_id: status.into(),
        priority: 2,
        label_ids: vec![],
        assignee_id: assignee.map(Into::into),
        due_in_days: None,
        subtasks_done: 0,
        subtasks_total: 0,
        pull_request_ref: pr.map(Into::into),
    }
}

#[test]
fn kanban_board_lists_four_columns_with_identifier_lines_and_neutral_avatars() {
    fn app() -> Element {
        let columns = ["todo", "review", "progress", "done"]
            .iter()
            .map(|id| StatusColumn {
                id: id.to_string(),
                label: id.to_string(),
            })
            .collect::<Vec<_>>();
        rsx! {
            KanbanTaskBoard {
                breadcrumb_segments: vec!["Meridian".into(), "Storefront".into(), "Sprint 9".into()],
                board_name: "Storefront",
                status_columns: columns,
                work_items: vec![
                    work_item("ST-214", "ST-214 · Size M · Created 3 Oct", "todo", None, None),
                    work_item("ST-188", "ST-188 · Created 25 Sep", "review", None, Some("#412")),
                ],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("2 tasks"));
    assert_eq!(
        html.matches("kit-kb__avatar--none").count(),
        2,
        "unassigned cards show a neutral avatar"
    );
    assert!(html.contains("ST-214 · Size M · Created 3 Oct"));
}

#[test]
fn kanban_pull_request_reference_shows_its_number_as_text() {
    fn app() -> Element {
        rsx! {
            KanbanTaskBoard {
                breadcrumb_segments: vec![],
                status_columns: vec![StatusColumn { id: "review".into(), label: "In review".into() }],
                work_items: vec![work_item("ST-188", "ST-188", "review", None, Some("#412"))],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("PR #412"));
}

fn work(id: &str, status: &str) -> WorkItem {
    WorkItem {
        id: id.into(),
        identifier_line: String::new(),
        title: id.into(),
        status_id: status.into(),
        priority: 0,
        label_ids: vec![],
        assignee_id: None,
        due_in_days: None,
        subtasks_done: 0,
        subtasks_total: 0,
        pull_request_ref: None,
    }
}

#[test]
fn kanban_moves_between_and_within_columns() {
    let columns = vec![
        StatusColumn {
            id: "todo".into(),
            label: "To do".into(),
        },
        StatusColumn {
            id: "done".into(),
            label: "Done".into(),
        },
    ];
    let items = vec![work("a", "todo"), work("b", "todo"), work("c", "done")];
    let moved = move_to_status(&items, "a", "done").unwrap_or_default();
    assert_eq!(moved.last().map(|i| i.status_id.as_str()), Some("done"));
    assert!(move_column(&items, &columns, "a", -1).is_none());
    assert_eq!(
        move_column(&items, &columns, "a", 1)
            .unwrap_or_default()
            .last()
            .map(|i| i.id.as_str()),
        Some("a")
    );
    let swapped = reorder_in_column(&items, "b", -1).unwrap_or_default();
    assert_eq!(swapped[0].id, "b");
    assert!(reorder_in_column(&items, "a", -1).is_none());
}

#[test]
fn kanban_due_words_and_search() {
    assert_eq!(due_words(0), "due today");
    assert_eq!(due_words(-2), "2 days late");
    assert_eq!(due_words(3), "due in 3 days");
    let items = vec![work("fix-vat", "todo"), work("csv", "todo")];
    assert_eq!(filter_items(&items, "VAT", &[]).len(), 1);
}

#[test]
fn ssr_kanban_columns_and_no_drop_line_at_rest() {
    use rv2_kit::blocks::kanban_task_board::ViewMode;
    fn app() -> Element {
        rsx! {
            KanbanTaskBoard {
                breadcrumb_segments: vec!["Acme".into()],
                status_columns: vec![StatusColumn { id: "todo".into(), label: "To do".into() }],
                work_items: vec![work("a", "todo")],
                initial_view: ViewMode::Compact,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("To do"));
    assert!(html.contains("data-compact=\"true\""));
    assert!(!html.contains("kit-kb__drop"));
    assert!(html.contains("aria-pressed=\"false\""));
}

#[test]
fn ssr_motion_layers_render_at_rest() {
    use rv2_kit::blocks::metric_overview_board::{MetricOverviewBoard, OverviewSeries, PickOption};
    fn kanban() -> Element {
        rsx! {
            KanbanTaskBoard {
                breadcrumb_segments: vec![],
                status_columns: vec![StatusColumn { id: "todo".into(), label: "To do".into() }],
                work_items: vec![],
            }
        }
    }
    fn overview() -> Element {
        rsx! {
            MetricOverviewBoard {
                stat_cards: vec![],
                overview_series: vec![OverviewSeries { label: "A".into(), values: vec![1.0] }],
                axis_labels: vec!["Mon".into()],
                segment_options: vec![PickOption { id: "all".into(), label: "All".into() }, PickOption { id: "A".into(), label: "A".into() }],
            }
        }
    }
    for html in [
        render(kanban),
        render(overview),
        render(sales_breakdown_app),
    ] {
        assert!(!html.contains("data-fading"));
    }
}

#[test]
fn kanban_drop_lands_in_front_of_target_or_at_column_end() {
    use rv2_kit::blocks::kanban_task_board::move_to_position;
    let items = vec![work("a", "todo"), work("b", "doing"), work("c", "doing")];
    let order = |v: &[WorkItem]| v.iter().map(|i| i.id.clone()).collect::<Vec<_>>();
    let front = move_to_position(&items, "a", "doing", Some("c")).unwrap();
    assert_eq!(order(&front), ["b", "a", "c"]);
    assert_eq!(front[1].status_id, "doing");
    let end = move_to_position(&items, "a", "doing", None).unwrap();
    assert_eq!(order(&end), ["b", "c", "a"]);
    assert_eq!(
        move_to_position(&items, "a", "todo", Some("a")).unwrap(),
        items
    );
    assert!(move_to_position(&items, "a", "doing", Some("zz")).is_none());
}

#[test]
fn kanban_radio_arrows_clamp_at_both_ends() {
    use rv2_kit::blocks::kanban_task_board::radio_step;
    assert_eq!(radio_step(0, 3, false), 0);
    assert_eq!(radio_step(1, 3, false), 0);
    assert_eq!(radio_step(1, 3, true), 2);
    assert_eq!(radio_step(2, 3, true), 2);
}

#[test]
fn ssr_kanban_star_is_pressed_only_for_starred_cards() {
    fn app() -> Element {
        rsx! {
            KanbanTaskBoard {
                breadcrumb_segments: vec![],
                status_columns: vec![StatusColumn { id: "todo".into(), label: "To do".into() }],
                work_items: vec![work("a", "todo"), work("b", "todo")],
                starred_ids: vec!["b".into()],
            }
        }
    }
    let html = render(app);
    let stars: Vec<&str> = html.split("kit-kb__star").skip(1).collect();
    assert_eq!(stars.len(), 2, "one star per card");
    let pressed = |chunk: &str| {
        chunk
            .split("aria-label")
            .next()
            .unwrap_or("")
            .contains("aria-pressed=\"true\"")
    };
    assert!(!pressed(stars[0]), "card a is not starred");
    assert!(pressed(stars[1]), "card b is starred");
    assert!(html.contains("aria-label=\"Star b\""));
}

#[test]
fn kanban_keyboard_move_announces_the_column_and_place_not_the_card_id() {
    let columns = vec![
        StatusColumn {
            id: "todo".into(),
            label: "To do".into(),
        },
        StatusColumn {
            id: "review".into(),
            label: "In review".into(),
        },
    ];
    let items = vec![
        work_item("ST-188", "ST-188", "review", None, None),
        work_item("ST-214", "ST-214", "todo", None, None),
    ];
    let moved = move_column(&items, &columns, "ST-214", 1).expect("moves right");
    let words = keyboard_move_words(&moved, &columns, "ST-214");
    assert_eq!(words, "Moved to In review, position 2 of 2");
    assert!(!words.contains("ST-214"));
}
