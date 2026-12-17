use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn MidRunNotePanelDemo() -> Element {
    use rv2_kit::agents::mid_run_note_panel::{
        MidRunNotePanel, Note, NotePlacement, PlanStep, RunState, StepPhase,
    };
    let mut last = use_signal(String::new);
    let mut draft = use_signal(String::new);
    let mut queued = use_signal(|| {
        vec![Note {
            note_key: "q1".into(),
            text: "Use the Q3 figures, not Q2".into(),
            placed: None,
        }]
    });
    let mut state = use_signal(|| RunState::Running);
    let plan = vec![
        PlanStep {
            step_key: "s1".into(),
            label: "Collect sources".into(),
            phase: StepPhase::Done,
            began_at_ms: Some(NOW_MS - 90_000),
            took_ms: Some(42_000),
            step_notes: vec![],
        },
        PlanStep {
            step_key: "s2".into(),
            label: "Draft the summary".into(),
            phase: StepPhase::Active,
            began_at_ms: Some(NOW_MS - 20_000),
            took_ms: None,
            step_notes: vec![Note {
                note_key: "t1".into(),
                text: "Keep it under 300 words".into(),
                placed: Some(NotePlacement::Now),
            }],
        },
        PlanStep {
            step_key: "s3".into(),
            label: "Check citations".into(),
            phase: StepPhase::Upcoming,
            began_at_ms: None,
            took_ms: None,
            step_notes: vec![Note {
                note_key: "t2".into(),
                text: "Flag any source older than two years".into(),
                placed: Some(NotePlacement::Next),
            }],
        },
        PlanStep {
            step_key: "s4".into(),
            label: "Format for the newsletter".into(),
            phase: StepPhase::Upcoming,
            began_at_ms: None,
            took_ms: None,
            step_notes: vec![],
        },
    ];
    rsx! {
        Item { slug: "mid-run-note-panel", name: "MidRunNotePanel",
            MidRunNotePanel {
                run_heading: "Summary run",
                run_agent_name: Some("Writer".to_string()),
                run_started_ms: NOW_MS - 120_000,
                run_state: state(),
                clock_ms: Some(gallery_now()),
                plan_steps: plan,
                queued_notes: queued(),
                draft_text: draft(),
                draft_hint: Some("Press Enter to queue".to_string()),
                on_draft_change: move |t: String| draft.set(t),
                on_queue_note: move |t: String| {
                    last.set(format!("queue {t}"));
                    let next = queued.read().len() + 1;
                    queued.write().push(Note { note_key: format!("n{next}"), text: t, placed: None });
                    draft.set(String::new());
                },
                on_apply_note_now: move |(t, _): (String, Option<String>)| {
                    last.set(format!("apply now {t}"));
                    draft.set(String::new());
                },
                on_drop_note: move |k: String| {
                    last.set(format!("drop {k}"));
                    queued.write().retain(|n| n.note_key != k);
                },
                on_run_state_request: move |s: RunState| {
                    last.set(format!("state {s:?}"));
                    state.set(s);
                },
            }
            div { class: "gl-out", "data-out": "mid-run-note-panel", "{last()}" }
        }
    }
}
