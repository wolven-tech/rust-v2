use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn OrbDemo() -> Element {
    use rv2_kit::illustrations::voice_assistant_orb::{OrbState, VoiceAssistantOrb, state_label};
    let mut state = use_signal(|| OrbState::Listening);
    rsx! {
        Item { slug: "voice-assistant-orb", name: "VoiceAssistantOrb",
            div { style: "width: min(100%, 560px); margin: 0 auto;",
                VoiceAssistantOrb {
                    state: state(),
                    level: 0.5,
                    on_demo_state: move |next: OrbState| state.set(next),
                }
            }
            div { class: "gl-out", "data-out": "voice-assistant-orb", {state_label(state())} }
        }
    }
}
