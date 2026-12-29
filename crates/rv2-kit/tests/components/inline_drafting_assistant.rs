use rv2_kit::components::inline_drafting_assistant::{
    ReplyResult, Role, dictation_message, next_reply,
};

#[test]
fn dictation_produces_a_message_only_when_not_blank() {
    assert_eq!(
        dictation_message("  Make it shorter. "),
        Some("Make it shorter.".into())
    );
    assert_eq!(dictation_message("   "), None);
}

#[test]
fn a_repeated_answer_is_appended_once_the_host_clears_the_reply_between_answers() {
    let mut seen = None;
    let first = next_reply(&mut seen, Some(ReplyResult::Ok("Done.".into())));
    assert_eq!(first.map(|m| m.role), Some(Role::Assistant));
    assert_eq!(
        next_reply(&mut seen, Some(ReplyResult::Ok("Done.".into()))),
        None,
        "the same value re-delivered is not a new answer"
    );
    assert_eq!(next_reply(&mut seen, None), None);
    let second = next_reply(&mut seen, Some(ReplyResult::Ok("Done.".into())));
    assert_eq!(second.map(|m| m.text), Some("Done.".to_string()));
}
