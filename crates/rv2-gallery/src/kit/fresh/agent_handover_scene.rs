use dioxus::prelude::*;

use crate::kit::Item;
use rv2_kit::illustrations::agent_handover_scene::AgentHandoverScene;

/// Hold buttons pin the scene for stills; "Follow pointer" returns it to live hover.
#[component]
pub fn AgentHandoverSceneDemo() -> Element {
    let mut hold = use_signal(|| None::<bool>);
    let mut wide = use_signal(|| false);
    let width = if wide() { Some(44u32) } else { None };
    rsx! {
        Item { slug: "agent-handover-scene", name: "AgentHandoverScene",
            div { class: "gl-row",
                button { r#type: "button", "data-action": "follow", onclick: move |_| hold.set(None), "Follow pointer" }
                button { r#type: "button", "data-action": "hold-on", onclick: move |_| hold.set(Some(true)), "Hold on" }
                button { r#type: "button", "data-action": "hold-off", onclick: move |_| hold.set(Some(false)), "Hold off" }
                button { r#type: "button", "data-action": "width", onclick: move |_| wide.set(!wide()), "Fit longest prompt" }
            }
            div { style: "width: min(100%, 560px); margin: 0 auto;",
                AgentHandoverScene {
                    active: hold(),
                    field_width_ch: width,
                    placeholder: "Ask the assistant anything about your data",
                    agent_placeholder: "Give the assistant a task to run in the background",
                    mode_label: "Agent",
                    agent_id: "agent",
                }
            }
            p { style: "margin: 8px 0 0; text-align: center;",
                "Hover the scene to hand the assistant a task. The buttons above pin either state."
            }
        }
        Item { slug: "agent-handover-scene-held", name: "AgentHandoverScene, held on",
            div { style: "width: min(100%, 560px); margin: 0 auto;",
                AgentHandoverScene {
                    active: true,
                    placeholder: "Ask the assistant anything about your data",
                    agent_placeholder: "Give the assistant a task to run in the background",
                    mode_label: "Agent",
                    agent_id: "agent",
                }
            }
            p { style: "margin: 8px 0 0; text-align: center;",
                "Held on for stills: the pill is on and the scene does not follow the pointer."
            }
        }
    }
}
