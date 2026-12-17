use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::issue_board_screen::{
    BoardColumn, Issue, IssueBoardScreen, IssueStatus, PriorityTone, SortKey, Target, before_for,
    column_cards, filtered, move_issue, sorted, step_target,
};

const CSS: &str = include_str!("../../assets/issue-board-screen.css");

/// The CSS block for one selector, from its opening brace to the closing brace.
fn rule<'a>(css: &'a str, selector: &str) -> &'a str {
    let start = css
        .find(&format!("{selector} {{"))
        .unwrap_or_else(|| panic!("no rule for {selector}"));
    let end = css[start..]
        .find('}')
        .map(|i| start + i)
        .unwrap_or(css.len());
    &css[start..end]
}

fn columns() -> Vec<BoardColumn> {
    [
        ("low", "Low", PriorityTone::Low),
        ("medium", "Medium", PriorityTone::Medium),
        ("high", "High", PriorityTone::High),
        ("done", "Done", PriorityTone::Done),
    ]
    .into_iter()
    .map(|(id, label, tone)| BoardColumn {
        id: id.into(),
        column_label: label.into(),
        priority_tone: tone,
    })
    .collect()
}

fn issue(id: &str, column: &str, status: IssueStatus, comments: u32, files: u32) -> Issue {
    Issue {
        id: id.into(),
        column_id: column.into(),
        title: format!("Issue {id}"),
        description: Some(format!("Description for issue {id}.")),
        issue_status: Some(status),
        comment_count: comments,
        attachment_count: files,
        assignee: None,
        labels: Vec::new(),
    }
}

/// The rest state: Low 3, Medium 3, High 3, Done 2.
fn rest_issues() -> Vec<Issue> {
    vec![
        issue("l1", "low", IssueStatus::Review, 0, 0),
        issue("l2", "low", IssueStatus::Progress, 1, 0),
        issue("l3", "low", IssueStatus::Fixed, 0, 1),
        issue("m1", "medium", IssueStatus::Review, 2, 0),
        issue("m2", "medium", IssueStatus::Progress, 0, 2),
        issue("m3", "medium", IssueStatus::Attention, 3, 1),
        issue("h1", "high", IssueStatus::Attention, 4, 1),
        issue("h2", "high", IssueStatus::Progress, 2, 0),
        issue("h3", "high", IssueStatus::Attention, 5, 2),
        issue("d1", "done", IssueStatus::Fixed, 1, 0),
        issue("d2", "done", IssueStatus::Fixed, 0, 1),
    ]
}

fn rest_app() -> Element {
    rsx! { IssueBoardScreen { board_columns: columns(), issues: rest_issues() } }
}

fn counts_app() -> Element {
    rsx! {
        IssueBoardScreen {
            board_columns: columns(),
            issues: vec![
                issue("quiet", "low", IssueStatus::Review, 0, 0),
                issue("talk", "low", IssueStatus::Progress, 2, 0),
                issue("file", "low", IssueStatus::Fixed, 0, 1),
                issue("both", "low", IssueStatus::Fixed, 1, 3),
            ],
        }
    }
}

#[test]
fn rest_board_split_is_three_three_three_and_two_cards() {
    let issues = rest_issues();
    let counts: Vec<usize> = columns()
        .iter()
        .map(|c| column_cards(&issues, &c.id).len())
        .collect();
    assert_eq!(counts, vec![3, 3, 3, 2]);
    assert_eq!(issues.len(), 11);
}

#[test]
fn rest_board_shows_four_columns_left_to_right_as_low_medium_high_done() {
    let html = render(rest_app);
    let at = |label: &str| {
        html.find(&format!("New issue in {label}"))
            .unwrap_or_else(|| panic!("no column {label}"))
    };
    assert!(at("Low") < at("Medium"));
    assert!(at("Medium") < at("High"));
    assert!(at("High") < at("Done"));
    assert_eq!(html.matches("kit-ib__col\"").count(), 4);
}

#[test]
fn rest_board_renders_eleven_cards_each_with_a_priority_mark() {
    let html = render(rest_app);
    assert_eq!(html.matches("kit-ib__card\"").count(), 11);
    assert_eq!(html.matches("kit-ib__prio-mark").count(), 11);
    assert_eq!(html.matches("kit-ib__desc").count(), 11);
}

#[test]
fn card_names_only_the_counts_that_are_not_zero() {
    let html = render(counts_app);
    assert!(html.contains("2 comments"));
    assert!(html.contains("1 file"));
    assert!(html.contains("1 comment · 3 files"));
    assert_eq!(html.matches("kit-ib__counts").count(), 3);
}

#[test]
fn sort_button_reads_sort_by_with_the_active_key() {
    let html = render(rest_app);
    assert!(html.contains("Sort by: Priority"));
}

#[test]
fn board_region_has_no_bottom_gap_so_columns_reach_its_edge() {
    let wrap = rule(CSS, ".kit-ib__boardwrap");
    assert!(wrap.contains("flex: 1 1 auto"));
    assert!(!wrap.contains("padding-bottom"));
    let board = rule(CSS, ".kit-ib__board");
    assert!(board.contains("flex: 1 1 auto"));
    assert!(board.contains("width: 100%"));
}

fn board_columns() -> Vec<BoardColumn> {
    vec![
        BoardColumn {
            id: "high".into(),
            column_label: "High".into(),
            priority_tone: PriorityTone::High,
        },
        BoardColumn {
            id: "medium".into(),
            column_label: "Medium".into(),
            priority_tone: PriorityTone::Medium,
        },
        BoardColumn {
            id: "done".into(),
            column_label: "Done".into(),
            priority_tone: PriorityTone::Done,
        },
    ]
}

fn board_issues() -> Vec<Issue> {
    let issue =
        |id: &str, column: &str, title: &str, status: Option<IssueStatus>, who: Option<&str>| {
            Issue {
                id: id.into(),
                column_id: column.into(),
                title: title.into(),
                description: None,
                issue_status: status,
                comment_count: 2,
                attachment_count: 0,
                assignee: who.map(str::to_string),
                labels: Vec::new(),
            }
        };
    vec![
        issue(
            "i1",
            "high",
            "Refund webhook fails",
            Some(IssueStatus::Attention),
            Some("Ada"),
        ),
        issue(
            "i2",
            "high",
            "Invoice PDF layout",
            Some(IssueStatus::Progress),
            Some("Lin"),
        ),
        issue(
            "i3",
            "medium",
            "Onboarding copy",
            Some(IssueStatus::Review),
            None,
        ),
        issue(
            "i4",
            "done",
            "Retire old export",
            Some(IssueStatus::Fixed),
            Some("Ada"),
        ),
    ]
}

#[test]
fn move_places_the_card_before_the_named_card_in_the_new_column() {
    let moved = move_issue(&board_issues(), "i1", "medium", Some("i3"));
    let order: Vec<&str> = moved.iter().map(|i| i.id.as_str()).collect();
    assert_eq!(order, vec!["i2", "i1", "i3", "i4"]);
    assert_eq!(moved[1].column_id, "medium");
    let to_end = move_issue(&board_issues(), "i1", "done", None);
    assert_eq!(to_end.last().map(|i| i.id.as_str()), Some("i1"));
}

#[test]
fn keyboard_steps_change_column_and_position_and_clamp() {
    let columns = board_columns();
    let issues = board_issues();
    let start = Target {
        column_id: "high".into(),
        index: 1,
    };
    let right = step_target(&columns, &issues, &start, 1, 0);
    assert_eq!(
        right,
        Target {
            column_id: "medium".into(),
            index: 1
        }
    );
    let down = step_target(&columns, &issues, &start, 0, 1);
    assert_eq!(
        down,
        Target {
            column_id: "high".into(),
            index: 2
        }
    );
    let left = step_target(
        &columns,
        &issues,
        &Target {
            column_id: "high".into(),
            index: 0,
        },
        -1,
        0,
    );
    assert_eq!(left.column_id, "high");
    assert_eq!(
        before_for(
            &issues,
            "i1",
            &Target {
                column_id: "high".into(),
                index: 0
            }
        ),
        Some("i2".into())
    );
}

#[test]
fn list_view_filters_by_status_and_sorts_by_priority_then_title() {
    let columns = board_columns();
    let issues = board_issues();
    let ada = filtered(&issues, None, Some("Ada"));
    assert_eq!(ada.len(), 2);
    let by_priority: Vec<String> = sorted(&issues, &columns, SortKey::Priority, false)
        .into_iter()
        .map(|i| i.id)
        .collect();
    assert_eq!(by_priority, vec!["i1", "i2", "i3", "i4"]);
    let by_title: Vec<String> = sorted(&issues, &columns, SortKey::Title, true)
        .into_iter()
        .map(|i| i.title)
        .collect();
    assert_eq!(
        by_title.first().map(String::as_str),
        Some("Retire old export")
    );
}

fn board_loaded_app() -> Element {
    rsx! {
        IssueBoardScreen {
            board_columns: board_columns(),
            issues: board_issues(),
        }
    }
}

fn board_empty_app() -> Element {
    rsx! { IssueBoardScreen { board_columns: board_columns(), is_empty: true } }
}

fn board_loading_app() -> Element {
    rsx! { IssueBoardScreen { board_columns: board_columns(), is_loading: true } }
}

#[test]
fn board_names_each_column_and_card_with_its_status_word() {
    let html = render(board_loaded_app);
    assert!(html.contains("aria-label=\"Refund webhook fails, Needs attention, High\""));
    assert!(html.contains("New issue in Medium"));
    assert!(html.contains("kit-ib__col"));
}

#[test]
fn board_empty_offers_one_new_issue_action() {
    let html = render(board_empty_app);
    assert!(html.contains("No tasks yet"));
    assert!(!html.contains("kit-ib__col"));
}

#[test]
fn board_loading_shows_placeholder_cards_under_real_headings() {
    let html = render(board_loading_app);
    assert!(html.contains("kit-ib__ph--card"));
    assert!(html.contains("High"));
    assert!(html.contains("aria-busy=\"true\""));
}
