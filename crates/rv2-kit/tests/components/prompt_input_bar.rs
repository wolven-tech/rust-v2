use rv2_kit::components::prompt_input_bar::{Submission, folder_after_pick, sendable, toggle_link};

#[test]
fn send_ignores_blank_text_and_links_toggle_both_ways() {
    assert_eq!(sendable("   \n "), None);
    assert_eq!(sendable("  hi  "), Some("hi".into()));
    let linked = toggle_link(&["a".into()], "b");
    assert_eq!(linked, vec!["a".to_string(), "b".to_string()]);
    assert_eq!(toggle_link(&linked, "a"), vec!["b".to_string()]);
    assert_eq!(folder_after_pick(Some("docs"), "docs"), None);
    assert_eq!(folder_after_pick(None, "docs"), Some("docs".into()));
}

#[test]
fn submission_type_is_reachable_from_the_composer() {
    let submission = Submission {
        text: "hi".into(),
        model_id: "standard".into(),
    };
    assert_eq!(submission.text, "hi");
}
