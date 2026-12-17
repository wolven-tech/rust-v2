use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::agent_question_card::{
    AgentQuestionCard, number_key_choice, pager_text, step_row,
};

#[test]
fn number_keys_map_to_choices_within_range() {
    assert_eq!(number_key_choice("2", 3), Some(1));
    assert_eq!(number_key_choice("4", 3), None);
    assert_eq!(number_key_choice("0", 3), None);
    assert_eq!(pager_text(0, 3), "1 of 3");
    assert_eq!(step_row(0, 3, -1), 2);
}

#[test]
fn question_card_renders_nothing_without_questions() {
    fn app() -> Element {
        rsx! { AgentQuestionCard { pending_questions: Vec::new() } }
    }
    assert!(!render(app).contains("kit-aqc"));
}
