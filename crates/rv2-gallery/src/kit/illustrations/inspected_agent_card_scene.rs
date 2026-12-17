use crate::kit::Item;
use dioxus::prelude::*;

fn sample_card() -> rv2_kit::illustrations::inspected_agent_card_scene::AgentCard {
    use rv2_kit::illustrations::inspected_agent_card_scene::{AgentCard, CardFooter};
    AgentCard {
        title: "Patch writer".to_string(),
        model_label: "Large model".to_string(),
        status_label: "Running".to_string(),
        task_line: "Fix the broken link in the setup guide".to_string(),
        footer: CardFooter {
            cost_label: "$0.42".to_string(),
            time_label: "9 min".to_string(),
        },
    }
}

#[component]
pub fn CardDemo() -> Element {
    use rv2_kit::illustrations::inspected_agent_card_scene::{
        CardFooter, GhostCard, InspectStep, InspectedAgentCardScene,
    };
    let steps = vec![
        InspectStep {
            row_index: 0,
            note: "Header: name, model and status".to_string(),
        },
        InspectStep {
            row_index: 1,
            note: "Task: one sentence".to_string(),
        },
        InspectStep {
            row_index: 2,
            note: "Footer: cost and elapsed time".to_string(),
        },
    ];
    let ghost = GhostCard {
        title: "Link checker".to_string(),
        model_label: "Small model".to_string(),
        status_label: "Done".to_string(),
        task_line: "Check every link on the docs site".to_string(),
        footer: CardFooter {
            cost_label: "$0.18".to_string(),
            time_label: "3 min".to_string(),
        },
    };
    rsx! {
        Item { slug: "inspected-agent-card-scene", name: "InspectedAgentCardScene",
            InspectedAgentCardScene {
                card: sample_card(),
                ghost: Some(ghost),
                inspect_steps: steps,
                interactive: true,
            }
        }
    }
}
