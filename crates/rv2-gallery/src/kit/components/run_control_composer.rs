use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn RunControlComposerDemo() -> Element {
    use rv2_kit::components::run_control_composer::{
        AgentIdentity, QueuedMessage, RunControlComposer, RunState, SteerNote, WorkMode,
    };
    let mut last = use_signal(String::new);
    let mut run_state = use_signal(|| RunState::Running);
    let mut work_mode = use_signal(|| WorkMode::Act);
    rsx! {
        Item { slug: "run-control-composer", name: "RunControlComposer",
            RunControlComposer {
                agent_identity: AgentIdentity { agent_id: "itinerary".into(), agent_name: "Itinerary agent".into() },
                request_text: Some("Plan a three-day trip to Lisbon with a focus on food.".to_string()),
                answer_text: Some("Day one: settle into Alfama, then lunch at a tasca by the river. Day two: the tram to Belém, a morning at the monastery and custard tarts by the water.".to_string()),
                run_state: run_state(),
                steer_notes: vec![SteerNote { at_char: 12, note_text: "Prefer primary sources".into() }],
                queued_messages: vec![QueuedMessage { queue_id: "q1".into(), message_text: "Then add a ferry ride on day three".into() }],
                work_mode: Some(work_mode()),
                on_work_mode_change: move |m: WorkMode| {
                    last.set(format!("mode {m:?}"));
                    work_mode.set(m);
                },
                context_share: Some(0.42),
                elapsed_secs: Some(75),
                input_hint: "Steer the run",
                on_submit: move |t: String| last.set(format!("submit {t}")),
                on_steer: move |t: String| last.set(format!("steer {t}")),
                on_queue: move |t: String| last.set(format!("queue {t}")),
                on_dequeue: move |id: String| last.set(format!("dequeue {id}")),
                on_stop: move |_| {
                    last.set("stop".into());
                    run_state.set(RunState::Stopped);
                },
                on_resume: move |_| {
                    last.set("resume".into());
                    run_state.set(RunState::Running);
                },
                on_retry: move |_| last.set("retry".into()),
                on_dismiss: move |_| last.set("dismiss".into()),
            }
            div { class: "gl-out", "data-out": "run-control-composer", "{last()}" }
        }
    }
}
