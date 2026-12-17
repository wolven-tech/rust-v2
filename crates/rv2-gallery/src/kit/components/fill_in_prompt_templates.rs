use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn FillInPromptTemplatesDemo() -> Element {
    use rv2_kit::components::fill_in_prompt_templates::{
        BlankSpec, FillInPromptTemplates, Template,
    };
    use std::collections::BTreeMap;
    let mut last = use_signal(String::new);
    let mut selected = use_signal(|| Some("t1".to_string()));
    let blanks = BTreeMap::from([
        (
            "client".to_string(),
            BlankSpec {
                hint_text: Some("Client name".into()),
                fallback_value: None,
            },
        ),
        (
            "account".to_string(),
            BlankSpec {
                hint_text: Some("Account owner".into()),
                fallback_value: None,
            },
        ),
        (
            "tone".to_string(),
            BlankSpec {
                hint_text: Some("Tone".into()),
                fallback_value: Some("friendly".into()),
            },
        ),
        (
            "topic".to_string(),
            BlankSpec {
                hint_text: Some("Topic".into()),
                fallback_value: None,
            },
        ),
    ]);
    let templates = vec![
        Template {
            template_id: "t1".into(),
            template_title: "Client summary".into(),
            group_label: Some("Sales".into()),
            group_key: Some("sales".into()),
            template_body: "Summarise the last call with {client} for {account} in a {tone} tone, covering {topic}.".into(),
            blank_specs: blanks,
        },
        Template {
            template_id: "t4".into(),
            template_title: "Ticket reply".into(),
            group_label: Some("Support".into()),
            group_key: Some("support".into()),
            template_body: "Reply to {customer} about ticket {ticket}.".into(),
            blank_specs: BTreeMap::new(),
        },
        Template {
            template_id: "t2".into(),
            template_title: "Release note".into(),
            group_label: Some("Product".into()),
            group_key: None,
            template_body: "Write a release note for version 2.".into(),
            blank_specs: BTreeMap::new(),
        },
        Template {
            template_id: "t3".into(),
            template_title: "Follow-up email".into(),
            group_label: Some("Sales".into()),
            group_key: Some("sales".into()),
            template_body: "Draft a follow-up to {client} about {topic}.".into(),
            blank_specs: BTreeMap::from([
                (
                    "client".to_string(),
                    BlankSpec {
                        hint_text: Some("Client name".into()),
                        fallback_value: None,
                    },
                ),
                (
                    "topic".to_string(),
                    BlankSpec {
                        hint_text: Some("Topic".into()),
                        fallback_value: None,
                    },
                ),
            ]),
        },
    ];
    rsx! {
        Item { slug: "fill-in-prompt-templates", name: "FillInPromptTemplates",
            FillInPromptTemplates {
                template_list: templates,
                selected_id: selected(),
                on_select: move |id: String| {
                    last.set(format!("select {id}"));
                    selected.set(Some(id));
                },
                on_submit: move |(id, _, fills): (String, Template, BTreeMap<String, String>)| last.set(format!("submit {id} {fills:?}")),
                on_copy: move |t: String| last.set(format!("copy {} chars", t.len())),
            }
            div { class: "gl-out", "data-out": "fill-in-prompt-templates", "{last()}" }
        }
    }
}
