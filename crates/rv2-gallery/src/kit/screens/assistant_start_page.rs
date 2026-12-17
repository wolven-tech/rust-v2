use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick, frame};
use dioxus::prelude::*;
use rv2_kit::screens::assistant_start_page::{
    Artifact, AssistantStartPage, ConnectedApp, OutputKind as StartOutputKind, SendRequest,
    Suggestion, ToolChip,
};

#[component]
pub fn StartDemo() -> Element {
    let tools = [
        (
            "company",
            "Company knowledge",
            "Search company knowledge for ",
        ),
        ("doc", "Document", "Write a document about "),
        ("slides", "Presentation", "Make a presentation about "),
        ("table", "Table", "Build a table of "),
        ("image", "Image", "Create an image of "),
        ("research", "Deep research", "Research "),
        ("chart", "Data visualisation", "Chart "),
    ]
    .into_iter()
    .map(|(id, label, template)| ToolChip {
        id: id.into(),
        entry_label: label.into(),
        prompt_template: template.into(),
    })
    .collect::<Vec<_>>();
    let apps = ["Mail", "Drive", "Calendar"]
        .into_iter()
        .enumerate()
        .map(|(index, name)| ConnectedApp {
            id: format!("app-{index}"),
            entry_name: name.into(),
            app_mark: Some(name.chars().take(1).collect()),
        })
        .collect::<Vec<_>>();
    let suggestions = vec![
        Suggestion {
            id: "s1".into(),
            entry_label: "Summarise last week's orders".into(),
            prompt_text: "Summarise last week's orders".into(),
            artifact: None,
        },
        Suggestion {
            id: "s2".into(),
            entry_label: "Q4 pricing plan".into(),
            prompt_text: String::new(),
            artifact: Some("q4-pricing-plan.md".into()),
        },
    ];
    let artifacts = vec![Artifact {
        entry_name: "q4-pricing-plan.md".into(),
        output_kind: StartOutputKind::Document,
        preview_text: "Tier one holds at 49. Tier two moves to 79 for teams above ten seats."
            .into(),
    }];
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "no action yet".to_string());
    let current = mode();
    let loading = current == Mode::Loading;
    let empty = current == Mode::Empty;
    let apps = if empty { Vec::new() } else { apps };
    rsx! {
        Item { slug: "assistant-start-page", name: "AssistantStartPage",
            ModePick { slug: "assistant-start-page", mode, last: last() }
            {frame(720, rsx! {
                AssistantStartPage {
                    greeting_text: "Good afternoon, Ana",
                    invitation_text: "What should we work on today?",
                    working_folder: "Harbor lane",
                    approval_mode: "Automatic",
                    tool_chip_list: tools,
                    connected_app_list: apps,
                    suggestion_list: suggestions,
                    suggested_artifacts: artifacts,
                    is_loading: loading,
                    is_empty: empty,
                    on_send: move |request: SendRequest| last.set(format!("send {}", request.text)),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                    on_attach: move |_| last.set("attach".to_string()),
                }
            })}
        }
    }
}
