use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn PromptInputBarDemo() -> Element {
    use rv2_kit::components::prompt_input_bar::{
        AttachAction, Model, PromptInputBar, Service, Submission,
    };
    let mut last = use_signal(String::new);
    let mut links =
        use_signal(|| vec!["drive".to_string(), "notion".to_string(), "cal".to_string()]);
    rsx! {
        Item { slug: "prompt-input-bar", name: "PromptInputBar",
            PromptInputBar {
                on_model_pick: move |m: Model| last.set(format!("model {}", m.model_id)),
                on_links_change: move |ids: Vec<String>| {
                    last.set(format!("links {}", ids.len()));
                    links.set(ids);
                },
                linked_service_ids: links(),
                model_options: vec![
                    Model { model_id: "a".into(), model_name: "Model A".into(), model_mark: Some("A".into()), model_note: Some("Fast".into()) },
                    Model { model_id: "b".into(), model_name: "Model B".into(), model_mark: Some("B".into()), model_note: Some("Deep reasoning".into()) },
                ],
                folder_options: vec![
                    "~/Projects/notes".to_string(),
                    "~/Projects/invoices".to_string(),
                    "~/Downloads".to_string(),
                ],
                selected_folder: Some("~/Projects/notes".to_string()),
                service_options: vec![
                    Service { service_id: "drive".into(), service_name: "Drive".into(), service_mark: Some("D".into()) },
                    Service { service_id: "notion".into(), service_name: "Notion".into(), service_mark: Some("N".into()) },
                    Service { service_id: "cal".into(), service_name: "Calendar".into(), service_mark: Some("C".into()) },
                    Service { service_id: "mail".into(), service_name: "Mail".into(), service_mark: Some("M".into()) },
                ],
                voice_sample_text: "Summarise the notes folder",
                show_context_row: true,
                on_submit: move |s: Submission| last.set(format!("submit {}", s.text)),
                on_attach_pick: move |a: AttachAction| last.set(format!("attach {a:?}")),
            }
            div { class: "gl-out", "data-out": "prompt-input-bar", "{last()}" }
        }
    }
}
