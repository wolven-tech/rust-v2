use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn FlowingGradientTextDemo() -> Element {
    use rv2_kit::motion::flowing_gradient_text::{FlowingGradientText, last_words_range};
    let text = "Every figure traces back to its source.";
    rsx! {
        Item { slug: "flowing-gradient-text", name: "FlowingGradientText",
            FlowingGradientText {
                text,
                emphasis_range: Some(last_words_range(text, 2)),
                replay_enabled: true,
                gradient_token: "accent",
                class: "kit-gradient-text--display",
            }
        }
    }
}
