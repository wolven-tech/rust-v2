use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn EditableStepPlanDemo() -> Element {
    use rv2_kit::agents::editable_step_plan::{EditableStepPlan, PlanPhase, PlanStep, StepState};
    let mut last = use_signal(String::new);
    let mut phase = use_signal(|| PlanPhase::Drafting);
    let step = |key: &str, title: &str, detail: Option<&str>, tool: Option<&str>| PlanStep {
        step_key: key.into(),
        step_title: title.into(),
        step_detail: detail.map(Into::into),
        tool_label: tool.map(Into::into),
        step_state: StepState::Pending,
        measured_ms: None,
        error_text: None,
    };
    let mut steps = use_signal(|| {
        vec![
            step("s1", "Read the brief", None, Some("Files")),
            step("s2", "Draft outline", Some("Three sections"), None),
            step("s3", "Pull figures from the sheet", None, Some("Sheets")),
            step(
                "s4",
                "Check claims against sources",
                Some("Two claims flagged"),
                Some("Search"),
            ),
            step("s5", "Write the summary", Some("Under 300 words"), None),
        ]
    });
    let run = |plan: Vec<PlanStep>| -> Vec<PlanStep> {
        plan.into_iter()
            .enumerate()
            .map(|(i, mut item)| {
                let (state, measured, error) = match i {
                    0 => (StepState::Succeeded, Some(42_000), None),
                    1 => (StepState::Succeeded, Some(96_000), None),
                    2 => (
                        StepState::Errored,
                        Some(18_000),
                        Some("Sheet not shared with the agent".to_string()),
                    ),
                    3 => (StepState::InProgress, None, None),
                    _ => (StepState::Pending, None, None),
                };
                item.step_state = state;
                item.measured_ms = measured;
                item.error_text = error;
                item
            })
            .collect()
    };
    let estimate = format!("{} steps", steps.read().len());
    rsx! {
        Item { slug: "editable-step-plan", name: "EditableStepPlan",
            EditableStepPlan {
                plan_heading: "Plan",
                plan_steps: steps(),
                plan_phase: phase(),
                estimate_text: Some(estimate),
                on_start: move |s: Vec<PlanStep>| {
                    last.set(format!("start {} steps", s.len()));
                    steps.set(run(s));
                    phase.set(PlanPhase::Executing);
                },
                on_cancel: move |_| {
                    last.set("cancel".into());
                    phase.set(PlanPhase::Drafting);
                },
                on_edit: move |s: Vec<PlanStep>| {
                    last.set(format!("edit {}", s.len()));
                    steps.set(s);
                },
                on_retry_from: move |k: String| last.set(format!("retry {k}")),
                on_repeat: move |_| last.set("repeat".into()),
            }
            div { class: "gl-out", "data-out": "editable-step-plan", "{last()}" }
        }
    }
}
