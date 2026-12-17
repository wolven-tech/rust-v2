use crate::kit::Item;
use crate::kit::screens::{FRAME_HEIGHT, account, menu};
use dioxus::prelude::*;
use rv2_kit::screens::workspace_frame_flat::{FlatStartPanel, StartRow, WorkspaceFrameFlat};
use rv2_kit::screens::workspace_frame_inset::ChatRow;

/// Four chats at rest: one pinned, two in Growth, one in Operations.
fn flat_rest_chats() -> Vec<ChatRow> {
    let chat = |id: &str, title: &str, pinned: bool, project: Option<&str>| ChatRow {
        id: id.into(),
        title: title.into(),
        pinned,
        unread: false,
        project_id: project.map(str::to_string),
        section: None,
    };
    vec![
        chat("f1", "Pricing review", true, None),
        chat("f2", "Hiring plan Q1", false, Some("Growth")),
        chat("f3", "Churn analysis", false, Some("Growth")),
        chat("f4", "Vendor renewals", false, Some("Operations")),
    ]
}

#[component]
pub fn WorkspaceFrameFlatDemo() -> Element {
    let mut last = use_signal(|| "no navigation yet".to_string());
    rsx! {
        Item { slug: "workspace-frame-flat", name: "WorkspaceFrameFlat",
            div { class: "gl-canvas", style: FRAME_HEIGHT,
                WorkspaceFrameFlat {
                    current_item: "Folders".to_string(),
                    workspace_name: "Northwind".to_string(),
                    account: account(),
                    menu_items: menu(),
                    project_list: vec!["Growth".to_string(), "Operations".to_string(), "Finance".to_string()],
                    chat_list: flat_rest_chats(),
                    top_bar_title: rsx! { "Folders" },
                    on_navigate: move |label: String| last.set(format!("navigate: {label}")),
                    work_area: true,
                    panel_heading: "Start".to_string(),
                    side_panel: rsx! {
                        FlatStartPanel {
                            tools: vec![
                                StartRow { title: "Web search".into(), source: "Searches the open web".into() },
                                StartRow { title: "Spreadsheet".into(), source: "Formulas and charts".into() },
                                StartRow { title: "Document".into(), source: "Drafts and edits".into() },
                            ],
                            suggested: vec![
                                StartRow { title: "Weekly revenue summary".into(), source: "From Revenue overview".into() },
                                StartRow { title: "Pipeline risks".into(), source: "From Company register".into() },
                                StartRow { title: "Onboarding checklist".into(), source: "From Workspace setup".into() },
                                StartRow { title: "Brand guidelines".into(), source: "From File library".into() },
                            ],
                        }
                    },
                    content: rsx! {
                        div { style: "padding: 24px;",
                            h2 { style: "margin: 0 0 8px; font-size: 18px;", "Folders" }
                            p { class: "gl-tag", "Two lines of placeholder text sit under the heading." }
                            p { class: "gl-tag", "The page area fills the space between the sidebar and the work area." }
                        }
                    },
                }
            }
            p { class: "gl-out", "data-out": "workspace-frame-flat", "{last()}" }
        }
    }
}
