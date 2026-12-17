use rv2_kit::components::inline_drafting_assistant::dictation_message;

#[test]
fn dictation_produces_a_message_only_when_not_blank() {
    assert_eq!(
        dictation_message("  Make it shorter. "),
        Some("Make it shorter.".into())
    );
    assert_eq!(dictation_message("   "), None);
}
