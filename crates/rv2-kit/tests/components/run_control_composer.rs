use crate::common::{count, render};
use dioxus::prelude::*;
use rv2_kit::components::run_control_composer::{
    AgentIdentity, QueuedMessage, RunControlComposer, RunState, enter_action, split_at_char,
};

#[test]
fn run_control_marks_the_first_queued_message_as_next() {
    fn app() -> Element {
        rsx! {
            RunControlComposer {
                agent_identity: AgentIdentity { agent_id: "itinerary".into(), agent_name: "Itinerary agent".into() },
                request_text: Some("Plan a trip.".to_string()),
                answer_text: Some("Day one.".to_string()),
                run_state: RunState::Running,
                queued_messages: vec![QueuedMessage { queue_id: "q1".into(), message_text: "Add a ferry".into() }],
                context_share: Some(0.42),
            }
        }
    }
    let html = render(app);
    assert_eq!(count(&html, "class=\"kit-rcc__next\""), 1);
    assert!(html.contains("Queued 1"));
    assert!(html.contains("Stop</button>") || html.contains("kit-rcc__stop"));
    assert!(html.contains("42%"));
    assert!(html.contains("Itinerary agent"));
}

#[test]
fn enter_steers_when_running_and_queues_with_alt() {
    assert_eq!(enter_action(true, false), "steer");
    assert_eq!(enter_action(true, true), "queue");
    assert_eq!(enter_action(false, true), "submit");
    assert_eq!(split_at_char("héllo", 2), ("hé", "llo"));
    assert_eq!(split_at_char("ab", 9), ("ab", ""));
}

#[test]
fn run_composer_renders_stopped_controls() {
    fn app() -> Element {
        rsx! {
            rv2_kit::components::run_control_composer::RunControlComposer {
                agent_identity: AgentIdentity { agent_id: "a1".into(), agent_name: "Scout".into() },
                run_state: RunState::Stopped,
                request_text: "find leads",
            }
        }
    }
    let html = render(app);
    assert!(html.contains("Resume"));
    assert!(html.contains("Retry"));
    assert!(html.contains("Dismiss"));
}
