use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn RunCostBreakdownDemo() -> Element {
    use rv2_kit::components::run_cost_breakdown::{
        Measure, RunCostBreakdown, Step, StepKind, StepStatus,
    };
    let mut last = use_signal(String::new);
    let step = |id: &str,
                name: &str,
                kind: StepKind,
                status: StepStatus,
                cost: f64,
                children: Vec<Step>| Step {
        step_id: id.into(),
        step_name: name.into(),
        step_kind: kind,
        step_status: status,
        model_name: Some("model A".into()),
        step_note: None,
        in_tokens: Some(4_200.0),
        out_tokens: Some(860.0),
        step_cost: Some(cost),
        step_elapsed: Some(3.2),
        prompt_text: Some("Summarise the thread".into()),
        result_text: Some("Three points.".into()),
        error_text: None,
        child_steps: children,
    };
    let plan_steps = vec![
        step(
            "plan",
            "Plan the report",
            StepKind::Agent,
            StepStatus::Done,
            0.04,
            vec![],
        ),
        step(
            "research",
            "Researcher",
            StepKind::Agent,
            StepStatus::Done,
            0.03,
            vec![step(
                "search",
                "Web search",
                StepKind::ToolCall,
                StepStatus::Done,
                0.03,
                vec![],
            )],
        ),
    ];
    let thread_steps = vec![
        step(
            "root",
            "Summarise thread",
            StepKind::Agent,
            StepStatus::Done,
            0.0,
            vec![
                step(
                    "m1",
                    "Read messages",
                    StepKind::ToolCall,
                    StepStatus::Done,
                    0.01,
                    vec![],
                ),
                step(
                    "m2",
                    "Write summary",
                    StepKind::ModelCall,
                    StepStatus::Failed,
                    0.08,
                    vec![],
                ),
            ],
        ),
        step(
            "root2",
            "Index documents",
            StepKind::Agent,
            StepStatus::Done,
            0.0,
            vec![
                step(
                    "i1",
                    "Fetch files",
                    StepKind::ToolCall,
                    StepStatus::Done,
                    0.0,
                    vec![],
                ),
                step(
                    "i2",
                    "Embed chunks",
                    StepKind::ModelCall,
                    StepStatus::Done,
                    0.03,
                    vec![],
                ),
            ],
        ),
    ];
    rsx! {
        Item { slug: "run-cost-breakdown", name: "RunCostBreakdown",
            RunCostBreakdown {
                step_list: plan_steps,
                run_label: "Plan run",
                run_summary: Some("Plan the report, then research it".to_string()),
                starting_measure: Measure::Cost,
                on_measure_change: move |m: Measure| last.set(format!("measure {m:?}")),
                on_fold_change: move |ids: Vec<String>| last.set(format!("folded {}", ids.len())),
                on_detail_change: move |(id, _): (Option<String>, Option<Step>)| last.set(format!("detail {id:?}")),
            }
            div { class: "gl-out", "data-out": "run-cost-breakdown", "{last()}" }
        }
        Item { slug: "run-cost-breakdown-failed", name: "RunCostBreakdown",
            RunCostBreakdown {
                step_list: thread_steps,
                run_label: "Summary run",
                run_summary: Some("2 steps, 1 failed".to_string()),
                starting_folded_step_ids: vec!["root2".to_string()],
                starting_detail_step_id: Some("m2".to_string()),
                on_measure_change: move |m: Measure| last.set(format!("measure {m:?}")),
                on_fold_change: move |ids: Vec<String>| last.set(format!("folded {}", ids.len())),
                on_detail_change: move |(id, _): (Option<String>, Option<Step>)| last.set(format!("detail {id:?}")),
            }
            div { class: "gl-out", "data-out": "run-cost-breakdown-failed", "{last()}" }
        }
    }
}
