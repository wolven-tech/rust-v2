use crate::kit::Item;
use crate::kit::screens::{domains, frame};
use dioxus::prelude::*;
use rv2_kit::screens::workspace_setup_checklist::{
    AgentTemplate, ConnectableTool, SetupValues, WorkspaceSetupChecklist,
};

#[component]
pub fn SetupDemo() -> Element {
    let tools = vec![
        ConnectableTool {
            id: "drive".into(),
            name: "Shared drive".into(),
            summary: "Read and write team documents.".into(),
            connected: true,
        },
        ConnectableTool {
            id: "crm".into(),
            name: "Customer records".into(),
            summary: "Look up accounts and orders.".into(),
            connected: false,
        },
        ConnectableTool {
            id: "calendar".into(),
            name: "Calendar".into(),
            summary: "Schedule meetings and read notes.".into(),
            connected: false,
        },
        ConnectableTool {
            id: "mail".into(),
            name: "Mail".into(),
            summary: "Read and send from shared inboxes.".into(),
            connected: false,
        },
        ConnectableTool {
            id: "forms".into(),
            name: "Forms".into(),
            summary: "Collect answers in a sheet.".into(),
            connected: false,
        },
        ConnectableTool {
            id: "invoices".into(),
            name: "Invoices".into(),
            summary: "Issue and track invoices.".into(),
            connected: false,
        },
    ];
    let templates = vec![
        AgentTemplate {
            id: "support".into(),
            name: "Support".into(),
            description: "Answers customer questions from your docs.".into(),
        },
        AgentTemplate {
            id: "research".into(),
            name: "Research".into(),
            description: "Gathers sources and writes briefs.".into(),
        },
    ];
    let mut from_step_three = use_signal(|| false);
    let mut last = use_signal(|| "no action yet".to_string());
    let step_three_on = from_step_three();
    let step_two_on = !step_three_on;
    let start_step = if step_three_on { 3usize } else { 2usize };
    rsx! {
        Item { slug: "workspace-setup-checklist", name: "WorkspaceSetupChecklist",
            div { style: "display: flex; gap: 8px; align-items: center; flex-wrap: wrap; margin-bottom: 8px;",
                button { r#type: "button", "aria-pressed": "{step_two_on}", onclick: move |_| from_step_three.set(false), "Start at step 2" }
                button { r#type: "button", "aria-pressed": "{step_three_on}", onclick: move |_| from_step_three.set(true), "Start at step 3" }
                div { class: "gl-out", "data-out": "workspace-setup-checklist", "{last}" }
            }
            {frame(720, rsx! {
                WorkspaceSetupChecklist {
                    key: "{start_step}",
                    workspace_name: "Harbor lane",
                    account_first_name: "Ana",
                    default_step: start_step,
                    default_invites: domains(&["ben@harbor-lane.com"]),
                    connected_tools: tools,
                    templates,
                    crumbs: domains(&["Workspace home", "Set up Harbor lane"]),
                    on_complete: move |values: SetupValues| {
                        last.set(format!("complete {} with {}", values.workspace_name, values.agent_template));
                    },
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                }
            })}
        }
    }
}
