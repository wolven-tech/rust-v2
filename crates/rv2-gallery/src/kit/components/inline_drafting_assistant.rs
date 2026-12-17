use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn InlineDraftingAssistantDemo() -> Element {
    use rv2_kit::components::inline_drafting_assistant::{
        InlineDraftingAssistant, ReplyResult, SpeechMode,
    };
    let mut reply = use_signal(|| None::<ReplyResult>);
    let mut last = use_signal(String::new);
    rsx! {
        Item { slug: "inline-drafting-assistant", name: "InlineDraftingAssistant",
            InlineDraftingAssistant {
                assistant_name: "Quill",
                assistant_tagline: "Drafts and edits in place",
                greeting_text: "What should we write?",
                prompt_chips: vec![
                    "Shorter".to_string(),
                    "More formal".to_string(),
                    "Translate to French".to_string(),
                    "Fix the grammar".to_string(),
                ],
                input_hint: "Describe the change",
                reply: reply(),
                speech_mode: SpeechMode::Simulate,
                sample_dictation: "Make the intro shorter",
                on_message: move |m: String| {
                    last.set(format!("sent {m}"));
                    reply.set(Some(ReplyResult::Ok(format!("Draft for: {m}"))));
                },
            }
            div { class: "gl-out", "data-out": "inline-drafting-assistant", "{last()}" }
        }
    }
}
