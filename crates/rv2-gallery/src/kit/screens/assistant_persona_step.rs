use crate::kit::Item;
use crate::kit::screens::{domains, frame};
use dioxus::prelude::*;
use rv2_kit::screens::assistant_persona_step::AssistantPersonaStep;

#[component]
pub fn PersonaDemo() -> Element {
    rsx! {
        Item { slug: "assistant-persona-step", name: "AssistantPersonaStep",
            {frame(760, rsx! {
                AssistantPersonaStep {
                    website_domain: "harbor-lane.com",
                    brand_name: "Harbor lane",
                    short_forms: domains(&["HL"]),
                    on_continue: move |_| {},
                    account_email: "ana@harbor-lane.com",
                }
            })}
        }
    }
}
