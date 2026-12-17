use crate::kit::Item;
use crate::kit::screens::{FRAME_HEIGHT, account, chats, menu, profile};
use dioxus::prelude::*;
use rv2_kit::screens::settings_profile::SettingsProfile;
use rv2_kit::screens::workspace_frame_inset::WorkspaceFrame;

#[component]
pub fn WorkspaceFrameInsetDemo() -> Element {
    let mut last = use_signal(|| "no navigation yet".to_string());
    rsx! {
        Item { slug: "workspace-frame-inset", name: "WorkspaceFrame",
            div { class: "gl-canvas", style: FRAME_HEIGHT,
                WorkspaceFrame {
                    frame_style: rv2_kit::screens::workspace_frame_inset::FrameStyle::Inset,
                    current_item: "New chat".to_string(),
                    workspace_name: "Northwind".to_string(),
                    account: account(),
                    menu_items: menu(),
                    project_list: vec!["Growth".to_string()],
                    chat_list: chats(),
                    work_area: true,
                    side_panel: rsx! { p { class: "gl-tag", "Notes for this page" } },
                    on_navigate: move |label: String| last.set(format!("navigate: {label}")),
                    content: rsx! {
                        div { style: "padding: 16px;",
                            SettingsProfile {
                                profile_record: profile(),
                                role_options: vec!["Founder".to_string()],
                                timezone_options: vec!["Europe/Bucharest".to_string()],
                            }
                        }
                    },
                }
            }
            p { class: "gl-out", "data-out": "workspace-frame-inset", "{last()}" }
        }
    }
}
