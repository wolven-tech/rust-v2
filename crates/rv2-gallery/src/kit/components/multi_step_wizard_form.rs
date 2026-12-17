use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn MultiStepWizardFormDemo() -> Element {
    use rv2_affect::text_field::TextField;
    use rv2_kit::components::multi_step_wizard_form::{
        FieldMessage, FormValues, MultiStepWizardForm, ReviewRow, StepContext, Task, WizardField,
        WizardReview, WizardStep,
    };
    let mut last = use_signal(String::new);
    let steps = vec![
        WizardStep {
            step_id: "workspace".into(),
            step_title: "Workspace".into(),
            step_heading: Some("Who is this workspace for?".into()),
            step_description: Some("Name it and choose its address.".into()),
            render_step: Callback::new(move |ctx: StepContext| {
                let mut values = ctx.set_form_values;
                let name = ctx.form_values.get("name").cloned().unwrap_or_default();
                let address = ctx.form_values.get("address").cloned().unwrap_or_default();
                rsx! {
                    TextField {
                        id: "wizard-name",
                        name: "name",
                        label: rsx! { "Name" },
                        value: name,
                        on_input: move |e: FormEvent| {
                            values.write().insert("name".to_string(), e.value());
                        },
                    }
                    WizardField {
                        field_id: "wizard-address",
                        field_name: "address",
                        label: "Address",
                        prefix: "workspace.example/",
                        value: address,
                        hint: "Lowercase letters and dashes.",
                        on_input: move |v: String| {
                            values.write().insert("address".to_string(), v);
                        },
                    }
                }
            }),
            check_step: Some(Callback::new(|v: FormValues| {
                if v.get("name").is_none_or(|s| s.trim().is_empty()) {
                    vec![FieldMessage {
                        field: "name".into(),
                        text: "Name is required".into(),
                    }]
                } else {
                    vec![]
                }
            })),
        },
        WizardStep {
            step_id: "team".into(),
            step_title: "Team".into(),
            step_heading: Some("Who else will work here?".into()),
            step_description: None,
            render_step: Callback::new(
                |_ctx: StepContext| rsx! { p { "Invite teammates from settings after setup." } },
            ),
            check_step: None,
        },
        WizardStep {
            step_id: "plan".into(),
            step_title: "Plan".into(),
            step_heading: Some("Pick a plan".into()),
            step_description: None,
            render_step: Callback::new(
                |_ctx: StepContext| rsx! { p { "Plans can change later." } },
            ),
            check_step: None,
        },
        WizardStep {
            step_id: "review".into(),
            step_title: "Review".into(),
            step_heading: Some("Check the details".into()),
            step_description: None,
            render_step: Callback::new(move |ctx: StepContext| {
                let name = ctx.form_values.get("name").cloned().unwrap_or_default();
                let address = ctx.form_values.get("address").cloned().unwrap_or_default();
                rsx! {
                    WizardReview {
                        rows: vec![
                            ReviewRow { row_label: "Name".into(), row_value: name, edit_step: Some(0) },
                            ReviewRow { row_label: "Address".into(), row_value: address, edit_step: Some(0) },
                            ReviewRow { row_label: "Plan".into(), row_value: "Starter".into(), edit_step: Some(2) },
                        ],
                        go_to: ctx.go_to,
                    }
                }
            }),
            check_step: None,
        },
    ];
    rsx! {
        Item { slug: "multi-step-wizard-form", name: "MultiStepWizardForm",
            MultiStepWizardForm {
                step_list: steps,
                final_label: "Create workspace",
                on_complete: move |v: FormValues| {
                    last.set(format!("complete {}", v.get("name").cloned().unwrap_or_default()));
                    let task: Task = Box::pin(async { Ok(()) });
                    task
                },
            }
            div { class: "gl-out", "data-out": "multi-step-wizard-form", "{last()}" }
        }
    }
}
