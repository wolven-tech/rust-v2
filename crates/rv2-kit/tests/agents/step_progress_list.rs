use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::agents::step_progress_list::{
    ItemState, ProgressItem, StepProgressList, SubItem, SubState, count_line, default_open_keys,
    fold_window, item_name,
};

#[test]
fn count_line_and_fold_window_follow_the_spec() {
    let item = |key: &str, state: ItemState| ProgressItem {
        item_key: key.to_string(),
        title_text: key.to_string(),
        item_state: state,
        took_ms: None,
        began_at_ms: None,
        live_note: None,
        needs_approval: false,
        tool_badge: None,
        approval_request: None,
        sub_items: Vec::new(),
    };
    let items = vec![
        item("a", ItemState::Finished),
        item("b", ItemState::InProgress),
        item("c", ItemState::Queued),
    ];
    assert_eq!(count_line(&items), "1 of 3 steps finished");
    assert_eq!(default_open_keys(&items), vec!["b".to_string()]);
    assert_eq!(fold_window(4, Some(0)), (0, 4));
    assert_eq!(fold_window(10, Some(5)), (3, 8));
    assert_eq!(fold_window(10, Some(9)), (5, 10));
    assert_eq!(item_name("Deploy", "Dropped", ""), "Deploy, Dropped");
}

#[test]
fn progress_list_renders_current_step_and_awaiting_wording() {
    let html = render(|| {
        let sub = SubItem {
            sub_key: "s1".to_string(),
            text: "compile".to_string(),
            sub_state: Some(SubState::InProgress),
            fact_text: Some("3 files".to_string()),
        };
        let items = vec![ProgressItem {
            item_key: "build".to_string(),
            title_text: "Build".to_string(),
            item_state: ItemState::InProgress,
            took_ms: None,
            began_at_ms: None,
            live_note: Some("compiling".to_string()),
            needs_approval: false,
            tool_badge: None,
            approval_request: None,
            sub_items: vec![sub],
        }];
        rsx! { StepProgressList { list_heading: "Task".to_string(), progress_items: items } }
    });
    assert!(html.contains("aria-current=\"step\""));
    assert!(html.contains("0 of 1 steps finished"));
}
