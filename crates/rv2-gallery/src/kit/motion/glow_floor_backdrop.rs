use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn GlowFloorBackdropDemo() -> Element {
    use rv2_kit::motion::glow_floor_backdrop::{GlowAnchor, GlowFloorBackdrop, GlowIntensity};
    let mut intensity = use_signal(|| GlowIntensity::Standard);
    let mut paused = use_signal(|| false);
    rsx! {
        Item { slug: "glow-floor-backdrop", name: "GlowFloorBackdrop",
            div { class: "gl-row",
                button { r#type: "button", onclick: move |_| paused.toggle(), if paused() { "Resume" } else { "Pause" } }
                button { r#type: "button", onclick: move |_| intensity.set(GlowIntensity::Subtle), "Subtle" }
                button { r#type: "button", onclick: move |_| intensity.set(GlowIntensity::Standard), "Standard" }
                button { r#type: "button", onclick: move |_| intensity.set(GlowIntensity::Strong), "Strong" }
            }
            div { style: "width: min(100%, 560px); margin: 0 auto;",
                GlowFloorBackdrop { intensity: intensity(), anchor: GlowAnchor::Bottom, paused: paused(),
                    {rsx! {}}
                }
            }
        }
    }
}
