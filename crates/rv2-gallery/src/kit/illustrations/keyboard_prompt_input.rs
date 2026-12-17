use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn PromptDemo() -> Element {
    use rv2_kit::illustrations::keyboard_prompt_input::KeyboardPromptInput;
    let mut out = use_signal(String::new);
    // Starts paused so the gallery's first paint is the resting frame; Play runs the rotation.
    let mut paused = use_signal(|| true);
    rsx! {
        Item { slug: "keyboard-prompt-input", name: "KeyboardPromptInput",
            div { class: "gl-row",
                button { r#type: "button", onclick: move |_| paused.toggle(), if paused() { "Play" } else { "Pause" } }
            }
            KeyboardPromptInput {
                sample_prompts: vec![
                    "Summarize last week's support tickets".to_string(),
                    "Draft a reply to the open invoice".to_string(),
                    "Compare two plans for a team of ten".to_string(),
                ],
                paused: paused(),
            }
        }
        Item { slug: "keyboard-prompt-input-interactive", name: "KeyboardPromptInput (interactive)",
            KeyboardPromptInput {
                value: "Compare the two pricing tiers",
                on_submit: move |text: String| out.set(text),
            }
            div { class: "gl-out", "data-out": "keyboard-prompt-input", {out()} }
        }
    }
}
