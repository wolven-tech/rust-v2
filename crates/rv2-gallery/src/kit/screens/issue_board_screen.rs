use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick};
use dioxus::prelude::*;
use rv2_kit::screens::issue_board_screen::{
    BoardColumn, Draft, Issue, IssueBoardScreen, IssuePatch, IssueStatus, PriorityTone,
};

#[component]
pub fn IssueBoardScreenDemo() -> Element {
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "no action yet".to_string());
    let loading = mode() == Mode::Loading;
    let empty = mode() == Mode::Empty;
    let issue = |id: &str,
                 column: &str,
                 title: &str,
                 text: &str,
                 status: IssueStatus,
                 counts: (u32, u32),
                 who: &str| Issue {
        id: id.into(),
        column_id: column.into(),
        title: title.into(),
        description: Some(text.into()),
        issue_status: Some(status),
        comment_count: counts.0,
        attachment_count: counts.1,
        assignee: Some(who.into()),
        labels: Vec::new(),
    };
    rsx! {
        Item { slug: "issue-board-screen", name: "IssueBoardScreen",
            ModePick { slug: "issue-board-screen", mode, last: last() }
            div { style: "height: 760px; overflow: hidden; border: 1px solid var(--kit-rule-soft);",
                IssueBoardScreen {
                    board_columns: vec![
                        BoardColumn { id: "low".into(), column_label: "Low".into(), priority_tone: PriorityTone::Low },
                        BoardColumn { id: "medium".into(), column_label: "Medium".into(), priority_tone: PriorityTone::Medium },
                        BoardColumn { id: "high".into(), column_label: "High".into(), priority_tone: PriorityTone::High },
                        BoardColumn { id: "done".into(), column_label: "Done".into(), priority_tone: PriorityTone::Done },
                    ],
                    issues: vec![
                        issue("l1", "low", "Tidy invoice email footer", "Align the footer links with the rest of the template.", IssueStatus::Review, (0, 0), "Sam"),
                        issue("l2", "low", "Shorten onboarding tooltips", "Cut each tip to one sentence and link the guide.", IssueStatus::Progress, (1, 0), "Lin"),
                        issue("l3", "low", "Rename legacy export column", "Match the label used in the CSV template.", IssueStatus::Fixed, (0, 1), "Ada"),
                        issue("m1", "medium", "Onboarding copy review", "Check the welcome steps read well for new admins.", IssueStatus::Review, (2, 0), "Sam"),
                        issue("m2", "medium", "Empty state for inbox", "Add a line on what appears here and a next step.", IssueStatus::Progress, (0, 2), "Lin"),
                        issue("m3", "medium", "Pricing page FAQ", "Answer the three questions sales hears most.", IssueStatus::Attention, (3, 1), "Ada"),
                        issue("h1", "high", "Refund webhook fails", "Retries stop after the second attempt on staging.", IssueStatus::Attention, (4, 1), "Ada"),
                        issue("h2", "high", "Invoice PDF layout", "Line totals overflow the page on long descriptions.", IssueStatus::Progress, (2, 0), "Lin"),
                        issue("h3", "high", "Duplicate charge on retry", "Idempotency key is not sent on the second request.", IssueStatus::Attention, (5, 2), "Sam"),
                        issue("d1", "done", "Retire old export", "Old CSV endpoint removed; links redirect to the new one.", IssueStatus::Fixed, (1, 0), "Ada"),
                        issue("d2", "done", "Login rate limit", "Limit lowered to ten attempts per minute.", IssueStatus::Fixed, (0, 1), "Lin"),
                    ],
                    is_loading: loading,
                    is_empty: empty,
                    on_create: move |draft: Draft| last.set(format!("create {} in {}", draft.title, draft.column_id)),
                    on_move: move |(id, column, before): (String, String, Option<String>)| last.set(format!("move {id} to {column} before {}", before.unwrap_or_default())),
                    on_update: move |(id, patch): (String, IssuePatch)| last.set(format!("update {id}: {}", patch.title.unwrap_or_default())),
                    on_open: move |id: String| last.set(format!("open {id}")),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                }
            }
        }
    }
}
