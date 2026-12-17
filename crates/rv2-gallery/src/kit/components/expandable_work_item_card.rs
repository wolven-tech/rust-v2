use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ExpandableWorkItemCardDemo() -> Element {
    use rv2_kit::components::expandable_work_item_card::{
        ExpandableWorkItemCard, Member, OpenOn, PrimaryAction, StatusOption, Subtask, Tone,
    };
    let mut last = use_signal(String::new);
    let mut subtasks = use_signal(|| {
        vec![
            Subtask {
                subtask_id: "t1".into(),
                subtask_text: "Draft the agenda".into(),
                is_done: true,
                assignee_name: Some("Ada".into()),
            },
            Subtask {
                subtask_id: "t2".into(),
                subtask_text: "Book the venue".into(),
                is_done: true,
                assignee_name: Some("Ben".into()),
            },
            Subtask {
                subtask_id: "t3".into(),
                subtask_text: "Confirm speakers".into(),
                is_done: false,
                assignee_name: Some("Ada".into()),
            },
            Subtask {
                subtask_id: "t4".into(),
                subtask_text: "Send invites".into(),
                is_done: false,
                assignee_name: None,
            },
            Subtask {
                subtask_id: "t5".into(),
                subtask_text: "Arrange catering".into(),
                is_done: false,
                assignee_name: Some("Chloe".into()),
            },
        ]
    });
    rsx! {
        Item { slug: "expandable-work-item-card", name: "ExpandableWorkItemCard",
            ExpandableWorkItemCard {
                item_title: "Plan the offsite",
                subtask_list: subtasks(),
                on_subtasks_update: move |list: Vec<Subtask>| {
                    last.set(format!("subtasks {}", list.iter().filter(|t| t.is_done).count()));
                    subtasks.set(list);
                },
                status_id: "doing",
                status_options: vec![
                    StatusOption { option_id: "todo".into(), option_label: "To do".into(), emphasis: Tone::Neutral, option_mark: None },
                    StatusOption { option_id: "doing".into(), option_label: "In progress".into(), emphasis: Tone::Neutral, option_mark: None },
                    StatusOption { option_id: "done".into(), option_label: "Done".into(), emphasis: Tone::Positive, option_mark: None },
                ],
                on_status_pick: move |id: String| last.set(format!("status {id}")),
                due_text: Some("Fri".to_string()),
                member_list: vec![
                    Member { member_name: "Ada".into(), avatar: None },
                    Member { member_name: "Ben".into(), avatar: None },
                    Member { member_name: "Chloe".into(), avatar: None },
                ],
                primary_action: Some(PrimaryAction { action_label: "Open thread".into(), on_activate: EventHandler::new(move |_| last.set("primary".into())) }),
                footer_hint: Some("Updated 10:42 by Ada".to_string()),
                open_on: OpenOn::Activate,
                default_open: true,
                on_open_change: move |o: bool| last.set(format!("open {o}")),
            }
            div { class: "gl-out", "data-out": "expandable-work-item-card", "{last()}" }
        }
    }
}
