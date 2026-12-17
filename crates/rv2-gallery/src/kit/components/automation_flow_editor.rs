use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn AutomationFlowEditorDemo() -> Element {
    use rv2_kit::components::automation_flow_editor::{
        AutomationFlowEditor, RunResult, Step, StepIcon, StepKind, Template,
    };
    let mut last = use_signal(String::new);
    let step = |id: &str, kind: StepKind, title: &str, icon: StepIcon| Step {
        step_id: id.into(),
        step_kind: kind,
        step_title: title.into(),
        step_detail: Some("Runs on every new ticket".into()),
        step_note: None,
        step_icon: Some(icon),
        branch_paths: vec![],
    };
    let steps = vec![
        step("s1", StepKind::Trigger, "New ticket", StepIcon::Webhook),
        step(
            "s2",
            StepKind::Action,
            "Summarise with agent",
            StepIcon::Flash,
        ),
        step("s3", StepKind::Action, "Post to chat", StepIcon::Chat),
        step("s4", StepKind::Action, "Close the ticket", StepIcon::Flash),
        step(
            "s5",
            StepKind::Wait,
            "Wait for customer reply",
            StepIcon::Wait,
        ),
    ];
    let template = |kind: StepKind, title: &str, icon: StepIcon| Template {
        step_kind: kind,
        step_title: title.into(),
        step_detail: Some("Added from the library".into()),
        step_icon: Some(icon),
        branch_paths: vec![],
    };
    rsx! {
        Item { slug: "automation-flow-editor", name: "AutomationFlowEditor",
            AutomationFlowEditor {
                flow_name: "Ticket triage",
                default_flow_steps: steps,
                insert_templates: vec![
                    template(StepKind::Action, "Tag by priority", StepIcon::Flash),
                    template(StepKind::Action, "Notify on-call", StepIcon::Chat),
                    Template {
                        step_kind: StepKind::Branch,
                        step_title: "Split by priority".into(),
                        step_detail: Some("Urgent or routine".into()),
                        step_icon: Some(StepIcon::Flash),
                        branch_paths: vec!["Urgent".into(), "Routine".into()],
                    },
                ],
                trigger_templates: vec![template(StepKind::Trigger, "Ticket updated", StepIcon::Webhook)],
                run_results: vec![
                    ("s1".to_string(), RunResult::Done),
                    ("s2".to_string(), RunResult::Failed),
                    ("s3".to_string(), RunResult::InProgress),
                    ("s4".to_string(), RunResult::Skipped),
                ],
                on_flow_change: move |s: Vec<Step>| last.set(format!("flow {} steps", s.len())),
                on_select: move |id: Option<String>| last.set(format!("select {id:?}")),
                on_run: move |_| last.set("run".into()),
                on_stop: move |_| last.set("stop".into()),
            }
            div { class: "gl-out", "data-out": "automation-flow-editor", "{last()}" }
        }
    }
}
