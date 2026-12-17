use crate::common::render;
use crate::domains;
use dioxus::prelude::*;
use rv2_kit::screens::assistant_naming_step::{
    AssistantNamingStep, greeting, initial_names, names_line, proposed_name,
};

fn naming_at_rest() -> Element {
    rsx! {
        AssistantNamingStep {
            website_domain: "northwind.com",
            default_names: vec!["Northwind".to_string(), "Northwind Co.".to_string()],
            on_continue: move |_: Vec<String>| {},
            on_back: move |_| {},
            on_logout: move |_| {},
            account_email: "ana@northwind.com",
        }
    }
}

#[test]
fn naming_step_at_rest_holds_one_field_with_two_chips_and_a_count_line() {
    let html = render(naming_at_rest);
    assert_eq!(html.matches("kit-nm__input").count(), 1, "{html}");
    assert_eq!(html.matches("class=\"kit-nm__chip\"").count(), 2, "{html}");
    assert!(
        html.contains("2 names. Primary: Northwind. Short forms: Northwind Co."),
        "{html}"
    );
}

#[test]
fn naming_step_at_rest_has_back_and_log_out_and_one_question_with_one_field() {
    let html = render(naming_at_rest);
    assert!(html.contains("Back"), "{html}");
    assert!(html.contains("Log out"), "{html}");
    assert_eq!(html.matches("<input").count(), 1, "{html}");
    assert_eq!(html.matches("aria-label=\"Continue\"").count(), 1, "{html}");
    assert!(!html.contains(">Continue<"), "{html}");
}

#[test]
fn naming_step_preview_shows_draft_card_tag_greeting_and_test_chat() {
    let html = render(naming_at_rest);
    assert!(html.contains("Draft"), "{html}");
    assert!(
        html.contains("Hi, I&#39;m Northwind. How can I help?"),
        "{html}"
    );
    assert!(html.contains("kit-onb__pv-tag"), "{html}");
    assert!(html.contains("What are your opening hours?"), "{html}");
    assert!(
        html.contains("We are open Monday to Friday, 9 to 5."),
        "{html}"
    );
}

#[test]
fn naming_step_chip_row_sits_under_the_field_and_the_hint_under_the_chips() {
    let html = render(naming_at_rest);
    let field = html.find("kit-nm__field").expect("field");
    let chips = html.find("kit-nm__chips").expect("chip row");
    let hint = html.find("kit-nm__hint").expect("hint");
    assert!(field < chips && chips < hint, "{html}");
}

#[test]
fn naming_step_primary_chip_carries_one_dot_and_no_primary_word() {
    let html = render(naming_at_rest);
    assert_eq!(html.matches("kit-nm__dot").count(), 1, "{html}");
    assert!(html.contains("data-primary=\"true\""), "{html}");
    assert!(!html.contains(">Primary<"), "{html}");
    assert!(!html.contains("Primary</"), "{html}");
}

#[test]
fn naming_step_submit_arrow_sits_inside_the_field_and_names_continue() {
    let html = render(naming_at_rest);
    let field = html.find("kit-nm__field").expect("field");
    let submit = html.find("kit-nm__submit").expect("submit");
    let chips = html.find("kit-nm__chips").expect("chip row");
    assert!(field < submit && submit < chips, "{html}");
    assert!(html.contains("aria-label=\"Continue\""), "{html}");
}

#[test]
fn naming_step_back_control_sits_before_the_product_mark_at_the_top_left() {
    let html = render(naming_at_rest);
    let back = html.find(">Back<").expect("back");
    let product = html.find("kit-onb__product").expect("product");
    assert!(back < product, "{html}");
}

#[test]
fn naming_step_card_lists_also_answers_to_with_one_tag_per_short_form() {
    let html = render(naming_at_rest);
    assert!(html.contains("Also answers to"), "{html}");
    assert_eq!(
        html.matches("class=\"kit-onb__pv-tag\"").count(),
        1,
        "{html}"
    );
    assert!(html.contains("Northwind Co.<"), "{html}");
}

#[test]
fn naming_step_domain_row_reads_learning_under_the_knowledge_table() {
    let html = render(naming_at_rest);
    assert!(html.contains("data-status=\"learning\""), "{html}");
    assert!(html.contains("northwind.com<"), "{html}");
    assert_eq!(html.matches("kit-onb__pv-skel-row").count(), 3, "{html}");
}

#[test]
fn naming_step_preview_is_a_sketch_with_tiles_chart_and_test_chat_headings() {
    let html = render(naming_at_rest);
    assert_eq!(html.matches("kit-onb__pv-tile").count(), 3, "{html}");
    assert_eq!(html.matches("kit-onb__pv-col").count(), 7, "{html}");
    assert_eq!(html.matches("kit-onb__pv-bar\"").count(), 6, "{html}");
    assert!(html.contains("Test chat"), "{html}");
    assert!(!html.contains("Conversations"), "{html}");
}

#[test]
fn naming_step_hint_states_the_first_name_rule_in_one_line() {
    let html = render(naming_at_rest);
    assert!(
        html.contains("Your assistant calls itself by the first name."),
        "{html}"
    );
}

#[test]
fn naming_step_count_line_is_visually_hidden_and_polite() {
    let html = render(naming_at_rest);
    assert!(
        html.contains("class=\"kit-sr\" role=\"status\" aria-live=\"polite\""),
        "{html}"
    );
}

#[test]
fn names_line_ends_a_short_form_that_already_ends_in_a_stop_with_one_stop() {
    use rv2_kit::screens::assistant_naming_step::names_line;
    let names = vec!["Northwind".to_string(), "Northwind Co.".to_string()];
    assert_eq!(
        names_line(&names),
        "2 names. Primary: Northwind. Short forms: Northwind Co."
    );
}

#[test]
fn adding_names_skips_empty_and_repeated_parts_and_keeps_order() {
    use rv2_kit::screens::assistant_naming_step::{add_names, promote_primary};
    let list = vec!["Northwind".to_string()];
    let parts = vec![
        "Northwind Co.".to_string(),
        "Northwind".to_string(),
        "NW".to_string(),
    ];
    assert_eq!(
        add_names(&list, &parts),
        vec![
            "Northwind".to_string(),
            "Northwind Co.".to_string(),
            "NW".to_string()
        ]
    );
    assert_eq!(
        promote_primary(&add_names(&list, &parts), "NW"),
        vec![
            "NW".to_string(),
            "Northwind".to_string(),
            "Northwind Co.".to_string()
        ]
    );
}

#[test]
fn proposed_name_title_cases_the_first_label() {
    assert_eq!(proposed_name("harbor-lane.com"), "Harbor lane");
    assert_eq!(proposed_name(""), "");
    assert_eq!(
        initial_names("harbor-lane.com", &[]),
        vec!["Harbor lane".to_string()]
    );
    assert_eq!(
        initial_names("harbor-lane.com", &domains(&["Harbor Co", "HC"])),
        domains(&["Harbor Co", "HC"])
    );
    assert_eq!(
        greeting("Harbor lane"),
        "Hi, I'm Harbor lane. How can I help?"
    );
    assert!(names_line(&domains(&["A", "B", "C"])).contains("Short forms: B, C."));
}

fn naming_app() -> Element {
    rsx! {
        rv2_kit::screens::assistant_naming_step::AssistantNamingStep {
            website_domain: "harbor-lane.com",
            on_continue: move |_: Vec<String>| {},
        }
    }
}

#[test]
fn naming_step_proposes_the_name_before_any_input() {
    let html = render(naming_app);
    assert!(html.contains("Harbor lane"), "{html}");
    assert!(html.contains("Primary: Harbor lane."), "{html}");
}

#[test]
fn make_primary_moves_the_chosen_name_to_the_front() {
    use rv2_kit::screens::assistant_naming_step::promote_primary;
    let names = domains(&["Harbor Lane", "HL", "Harbor"]);
    assert_eq!(
        promote_primary(&names, "Harbor"),
        domains(&["Harbor", "Harbor Lane", "HL"])
    );
    assert_eq!(promote_primary(&names, "Missing"), names);
}
