use crate::common::{count, render};
use dioxus::prelude::*;
use rv2_kit::components::fill_in_prompt_templates::{
    FillInPromptTemplates, Template, blank_names, estimate_tokens, parse_body, render_prompt,
};
use std::collections::BTreeMap;

#[test]
fn fill_in_footer_states_how_many_blanks_are_filled() {
    fn app() -> Element {
        let mut specs = BTreeMap::new();
        specs.insert(
            "tone".to_string(),
            rv2_kit::components::fill_in_prompt_templates::BlankSpec {
                hint_text: Some("Tone".into()),
                fallback_value: Some("friendly".into()),
            },
        );
        rsx! {
            FillInPromptTemplates {
                template_list: vec![Template {
                    template_id: "t1".into(),
                    template_title: "Client summary".into(),
                    group_label: Some("Sales".into()),
                    group_key: Some("sales".into()),
                    template_body: "Summarise {client} for {account} in a {tone} tone, covering {topic}.".into(),
                    blank_specs: specs,
                }],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("1 of 4 filled"));
    assert_eq!(count(&html, "class=\"kit-fpt__blank\""), 4);
}

#[test]
fn unfilled_blank_stays_visible_by_name_in_the_raw_prompt() {
    let body = "Draft a follow-up to {client} about {topic}.";
    let mut values = BTreeMap::new();
    values.insert("topic".to_string(), "pricing".to_string());
    assert_eq!(
        render_prompt(body, &values),
        "Draft a follow-up to {client} about pricing."
    );
}

#[test]
fn prompt_blanks_parse_repeat_and_substitute() {
    let body = "Write for {audience}, then {audience} again. {bad name} {}";
    assert_eq!(blank_names(body), vec!["audience".to_string()]);
    let mut values = std::collections::BTreeMap::new();
    values.insert("audience".to_string(), "kids".to_string());
    assert_eq!(
        render_prompt(body, &values),
        "Write for kids, then kids again. {bad name} {}"
    );
    assert!(parse_body("{x}").len() == 1);
    assert_eq!(estimate_tokens("abcdefgh"), 2);
    let _ = Template {
        template_id: String::new(),
        template_title: String::new(),
        group_label: None,
        group_key: None,
        template_body: String::new(),
        blank_specs: Default::default(),
    };
}

#[test]
fn prompt_templates_render_listbox_and_disabled_use() {
    let html = render(|| {
        rsx! {
            rv2_kit::components::fill_in_prompt_templates::FillInPromptTemplates {
                template_list: vec![Template {
                    template_id: "t".into(),
                    template_title: "Summary".into(),
                    group_label: None,
                    group_key: None,
                    template_body: "Hi {name}".into(),
                    blank_specs: Default::default(),
                }],
            }
        }
    });
    assert!(html.contains("role=\"listbox\""));
    assert!(html.contains("0 of 1 filled"));
    assert!(html.contains("aria-disabled=\"true\""));
}

#[test]
fn fill_in_footer_counts_blanks_still_empty() {
    use rv2_kit::components::fill_in_prompt_templates::blanks_remaining_text;
    assert_eq!(blanks_remaining_text(1), "1 blank still empty");
    assert_eq!(blanks_remaining_text(2), "2 blanks still empty");
}
