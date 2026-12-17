use crate::kit::Item;
use dioxus::prelude::*;
use rv2_kit::screens::agent_run_timeline::{
    AgentRunTimeline, RunRecord, StepRecord as RunStepRec, StepType,
};

fn timeline_step(
    id: &str,
    label: &str,
    step_type: StepType,
    start: f64,
    duration: Option<f64>,
    app: Option<&str>,
    sub_agent: Option<&str>,
) -> RunStepRec {
    RunStepRec {
        id: id.into(),
        entry_label: label.into(),
        step_type,
        start_seconds: start,
        duration_seconds: duration,
        nesting_depth: 0,
        app_name: app.map(str::to_string),
        sub_agent_name: sub_agent.map(str::to_string),
        has_failed: false,
        error_text: None,
        token_counts: (step_type == StepType::Model).then_some((420, 60)),
        cost_label: None,
        input_text: Some(format!("{label}: input")),
        output_text: Some(format!("{label}: output")),
    }
}

fn timeline_steps() -> Vec<RunStepRec> {
    use StepType::{Model, SubAgent, Tool};
    let nested = |mut step: RunStepRec| {
        step.nesting_depth = 1;
        step
    };
    let mut failed = timeline_step("s10", "Label tickets", Model, 170.0, Some(10.0), None, None);
    failed.has_failed = true;
    failed.error_text = Some("Rate limit reached, retried later.".into());
    failed.output_text = None;
    let mut write = timeline_step(
        "s15",
        "Write the status note",
        Tool,
        258.0,
        Some(22.0),
        Some("Docs"),
        None,
    );
    write.input_text = Some("title: Status, 14 tickets closed".into());
    write.output_text = Some("Saved status-note.md (1.2 kB)".into());
    write.token_counts = Some((520, 180));
    write.cost_label = Some("$0.06".into());
    vec![
        timeline_step("s1", "Plan the review", Model, 0.0, Some(8.0), None, None),
        timeline_step(
            "s2",
            "Read the queue",
            Tool,
            8.0,
            Some(20.0),
            Some("Helpdesk"),
            None,
        ),
        timeline_step(
            "s3",
            "Pull the metrics",
            Tool,
            28.0,
            Some(18.0),
            Some("Analytics"),
            None,
        ),
        timeline_step(
            "s4",
            "Classify tickets",
            SubAgent,
            46.0,
            Some(74.0),
            None,
            Some("Classifier"),
        ),
        nested(timeline_step(
            "s5",
            "Label batch one",
            Model,
            48.0,
            Some(22.0),
            None,
            Some("Classifier"),
        )),
        nested(timeline_step(
            "s6",
            "Label batch two",
            Model,
            70.0,
            Some(26.0),
            None,
            Some("Classifier"),
        )),
        timeline_step(
            "s7",
            "Tag the topics",
            Tool,
            120.0,
            Some(16.0),
            Some("Helpdesk"),
            None,
        ),
        timeline_step(
            "s8",
            "Score the risks",
            Model,
            136.0,
            Some(22.0),
            None,
            None,
        ),
        timeline_step(
            "s9",
            "Fetch the account",
            Tool,
            158.0,
            Some(12.0),
            Some("CRM"),
            None,
        ),
        failed,
        timeline_step(
            "s11",
            "Label tickets, retry",
            Model,
            180.0,
            Some(20.0),
            None,
            None,
        ),
        timeline_step(
            "s12",
            "Draft the reply",
            Tool,
            200.0,
            Some(12.0),
            Some("Mail"),
            None,
        ),
        timeline_step(
            "s13",
            "Check the policy",
            Tool,
            212.0,
            Some(14.0),
            Some("Docs"),
            None,
        ),
        timeline_step(
            "s14",
            "Review the draft",
            Model,
            226.0,
            Some(32.0),
            None,
            None,
        ),
        write,
        timeline_step("s16", "Write the summary", Model, 280.0, None, None, None),
    ]
}

#[component]
pub fn AgentRunTimelineDemo() -> Element {
    let elapsed = 296.0;
    let run = RunRecord {
        id: "r1".into(),
        entry_title: "Summarise the support queue".into(),
        agent_name: "Ada".into(),
        model_name: "Claude Sonnet".into(),
        started_at_ms: 1_795_219_200_000,
        total_seconds: None,
        cost_label: Some("$4.82".into()),
        step_records: timeline_steps(),
    };
    let mut finished_steps = run.step_records.clone();
    if let Some(last) = finished_steps.last_mut() {
        last.duration_seconds = Some(16.0);
    }
    let finished = RunRecord {
        total_seconds: Some(296.0),
        step_records: finished_steps,
        ..run.clone()
    };
    let mut last = use_signal(|| "no callback yet".to_string());
    rsx! {
        Item { slug: "agent-run-timeline", name: "AgentRunTimeline",
            AgentRunTimeline {
                run_record: Some(run),
                elapsed_seconds: Some(elapsed),
                initial_step_id: Some("s15".to_string()),
                on_stop: move |_: ()| last.set("stop".to_string()),
                on_rerun: move |_: ()| last.set("rerun".to_string()),
                on_navigate: move |target: String| last.set(format!("navigate {target}")),
            }
            div { class: "gl-out", "data-out": "agent-run-timeline", "{last()}" }
        }
        Item { slug: "agent-run-timeline-finished", name: "AgentRunTimeline (finished)",
            AgentRunTimeline {
                run_record: Some(finished),
                initial_step_id: Some("s2".to_string()),
                on_rerun: move |_: ()| last.set("rerun".to_string()),
            }
        }
        Item { slug: "agent-run-timeline-empty", name: "AgentRunTimeline (empty)",
            AgentRunTimeline { is_empty: true }
        }
        Item { slug: "agent-run-timeline-loading", name: "AgentRunTimeline (loading)",
            AgentRunTimeline { is_loading: true }
        }
    }
}
