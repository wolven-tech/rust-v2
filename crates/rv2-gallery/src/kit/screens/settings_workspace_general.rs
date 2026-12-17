use crate::kit::Item;
use crate::kit::screens::FRAME_HEIGHT;
use dioxus::prelude::*;
use rv2_kit::screens::settings_workspace_general::{SettingsWorkspaceGeneral, WorkspaceRecord};

#[component]
pub fn SettingsWorkspaceGeneralDemo() -> Element {
    let mut last = use_signal(|| "no save yet".to_string());
    rsx! {
        Item { slug: "settings-workspace-general", name: "SettingsWorkspaceGeneral",
            div { class: "gl-canvas", style: FRAME_HEIGHT,
                SettingsWorkspaceGeneral {
                    workspace_record: WorkspaceRecord {
                        display_name: "Northwind".into(),
                        url_slug: "northwind".into(),
                        company_context: "Northwind builds planning tools for small product teams. We sell to founders and ops leads.".into(),
                        icon_url: Some("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' width='56' height='56'><rect width='56' height='56' rx='12' fill='%23334155'/></svg>".into()),
                    },
                    account_name: Some("Decebal Dobrica".to_string()),
                    on_save: move |ws: WorkspaceRecord| last.set(format!("on_save name={}", ws.display_name)),
                    on_delete: move |_| last.set("on_delete".to_string()),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                }
            }
            p { class: "gl-out", "data-out": "settings-workspace-general", "{last()}" }
        }
    }
}
