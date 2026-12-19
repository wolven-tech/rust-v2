use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn KanbanItem() -> Element {
    use rv2_kit::blocks::kanban_task_board::*;
    let columns = vec![
        StatusColumn {
            id: "todo".into(),
            label: "Todo".into(),
        },
        StatusColumn {
            id: "review".into(),
            label: "In review".into(),
        },
        StatusColumn {
            id: "progress".into(),
            label: "In progress".into(),
        },
        StatusColumn {
            id: "done".into(),
            label: "Done".into(),
        },
    ];
    let card = |id: &str,
                identifier: &str,
                title: &str,
                status: &str,
                labels: &[&str],
                due: Option<i64>,
                subtasks: (u32, u32),
                pr: Option<&str>,
                assignee: Option<&str>|
     -> WorkItem {
        WorkItem {
            id: id.into(),
            identifier_line: identifier.into(),
            title: title.into(),
            status_id: status.into(),
            priority: 2,
            label_ids: labels.iter().map(|l| l.to_string()).collect(),
            assignee_id: assignee.map(Into::into),
            due_in_days: due,
            subtasks_done: subtasks.0,
            subtasks_total: subtasks.1,
            pull_request_ref: pr.map(Into::into),
        }
    };
    let items = vec![
        card(
            "ST-214",
            "ST-214 · Size M · Created 3 Oct",
            "Add the spring banner to the home page",
            "todo",
            &["web"],
            Some(2),
            (0, 0),
            None,
            Some("ana"),
        ),
        card(
            "ST-209",
            "ST-209 · Created 1 Oct",
            "Fix rounding on annual invoices",
            "todo",
            &["payments", "bug"],
            None,
            (0, 0),
            None,
            None,
        ),
        card(
            "ST-197",
            "ST-197 · Created 28 Sep",
            "Ask beta shops about the new tier",
            "todo",
            &[],
            Some(2),
            (2, 4),
            None,
            Some("ben"),
        ),
        card(
            "ST-221",
            "ST-221 · Created 5 Oct",
            "Tighten the onboarding copy",
            "review",
            &["web"],
            Some(1),
            (0, 0),
            None,
            Some("ana"),
        ),
        card(
            "ST-205",
            "ST-205 · Size L · Created 2 Oct",
            "Cap stock alerts at one per day",
            "review",
            &["web", "feature"],
            None,
            (0, 0),
            None,
            None,
        ),
        card(
            "ST-188",
            "ST-188 · Created 25 Sep",
            "Push opt-in on iOS",
            "review",
            &["app"],
            None,
            (0, 0),
            Some("#412"),
            Some("ben"),
        ),
        card(
            "ST-230",
            "ST-230 · Created 6 Oct",
            "Write the help-centre export guide",
            "progress",
            &["web"],
            None,
            (1, 3),
            None,
            Some("ana"),
        ),
        card(
            "ST-201",
            "ST-201 · Created 30 Sep",
            "Prorate seat changes mid-month",
            "progress",
            &["payments"],
            Some(4),
            (0, 0),
            None,
            None,
        ),
        card(
            "ST-176",
            "ST-176 · Size XL · Created 20 Sep",
            "Offline mode for the task list",
            "progress",
            &["app"],
            None,
            (3, 5),
            Some("#398"),
            Some("ben"),
        ),
        card(
            "ST-160",
            "ST-160 · Created 12 Sep",
            "Dark mode for the dashboard",
            "done",
            &["web", "feature"],
            None,
            (0, 0),
            None,
            Some("ana"),
        ),
        card(
            "ST-171",
            "ST-171 · Created 14 Sep",
            "Crash on large avatar upload",
            "done",
            &["app", "bug"],
            None,
            (0, 0),
            None,
            None,
        ),
    ];
    // Card DOM ids come from item ids, so the second board on the page needs its own.
    let read_only_items: Vec<WorkItem> = items
        .iter()
        .take(4)
        .cloned()
        .map(|item| WorkItem {
            id: format!("ro-{}", item.id),
            ..item
        })
        .collect();
    let read_only_columns = columns.clone();
    let bare_columns = columns.clone();
    let bare_seed: Vec<WorkItem> = items
        .iter()
        .take(2)
        .cloned()
        .map(|item| WorkItem {
            id: format!("bare-{}", item.id),
            status_id: "todo".into(),
            priority: 0,
            ..item
        })
        .collect();
    let mut bare_items = use_signal(move || bare_seed);
    let mut opened = use_signal(String::new);
    rsx! {
        Item { slug: "kanban-task-board", name: "KanbanTaskBoard",
            KanbanTaskBoard {
                breadcrumb_segments: vec!["Meridian".into(), "Storefront".into(), "Sprint 9".into()],
                board_name: "Storefront",
                status_columns: columns,
                work_items: items,
                tag_options: vec![
                    TagOption { id: "web".into(), label: "Web".into() },
                    TagOption { id: "payments".into(), label: "Payments".into() },
                    TagOption { id: "app".into(), label: "App".into() },
                    TagOption { id: "bug".into(), label: "Bug".into() },
                    TagOption { id: "feature".into(), label: "Feature".into() },
                ],
                member_options: vec![
                    MemberOption { id: "ana".into(), name: "Ana Lopez".into(), avatar: "AL".into() },
                    MemberOption { id: "ben".into(), name: "Ben Ortiz".into(), avatar: "BO".into() },
                ],
                on_items_update: move |_: Vec<WorkItem>| {},
            }
            p { "Read only: no drag, quick add, star toggle or panel. Clicking a card reports it." }
            KanbanTaskBoard {
                breadcrumb_segments: vec!["Meridian".into(), "Storefront".into()],
                board_name: "Storefront (read only)",
                status_columns: read_only_columns,
                work_items: read_only_items,
                read_only: true,
                on_items_update: move |_: Vec<WorkItem>| {},
                on_open: move |item: WorkItem| opened.set(item.title),
            }
            p { "Opened: {opened}" }
            p { "Bare, with empty columns as rails and no counts, for a host that searches and counts elsewhere. Move advances a card through the host's data; the board follows it without remounting." }
            button {
                r#type: "button",
                onclick: move |_| {
                    let order = ["todo", "review", "progress", "done"];
                    bare_items.with_mut(|list| {
                        if let Some(card) = list.first_mut() {
                            let at = order.iter().position(|s| *s == card.status_id).unwrap_or(0);
                            card.status_id = order[(at + 1) % order.len()].to_string();
                        }
                    });
                },
                "Move"
            }
            KanbanTaskBoard {
                breadcrumb_segments: Vec::new(),
                status_columns: bare_columns,
                work_items: bare_items(),
                read_only: true,
                bare: true,
                collapse_empty: true,
                show_counts: false,
                on_open: move |item: WorkItem| opened.set(item.title),
            }
        }
    }
}
