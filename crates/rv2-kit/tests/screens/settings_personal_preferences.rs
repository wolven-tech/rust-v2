use rv2_kit::screens::settings_model_access::ModelKind;
use rv2_kit::screens::settings_personal_preferences::{
    AllowedModel, INSTRUCTION_LIMIT, Theme, choosable, clip_instruction,
};

#[test]
fn preferences_limit_and_choice_rules() {
    assert_eq!(
        clip_instruction(&"x".repeat(INSTRUCTION_LIMIT + 10))
            .chars()
            .count(),
        INSTRUCTION_LIMIT
    );
    let allowed = vec![AllowedModel {
        id: "chat-1".into(),
        name: "Chat One".into(),
        kind: ModelKind::Chat,
    }];
    assert!(choosable(&allowed, "chat-1", ModelKind::Chat));
    assert!(!choosable(&allowed, "chat-1", ModelKind::Image));
    assert!(!choosable(&allowed, "chat-9", ModelKind::Chat));
    assert_eq!(Theme::parse("dark"), Theme::Dark);
}
