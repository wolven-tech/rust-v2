use dioxus::prelude::*;

use crate::kit::Item;
use rv2_kit::motion::folded_warm_backdrop::{
    DEFAULT_FADE, DEFAULT_INTENSITY, DEFAULT_SPEED_S, FoldedColors, FoldedWarmBackdrop,
};

fn harbour_colors() -> FoldedColors {
    FoldedColors {
        paper: None,
        light: Some("color-mix(in srgb, var(--kit-id-1) 26%, var(--kit-ground))".into()),
        mid: Some("color-mix(in srgb, var(--kit-id-1) 48%, var(--kit-ground))".into()),
        deep: Some("color-mix(in srgb, var(--kit-id-3) 55%, var(--kit-ground))".into()),
        accent: Some("color-mix(in srgb, var(--kit-id-2) 60%, var(--kit-ground))".into()),
    }
}

#[component]
pub fn FoldedWarmBackdropDemo() -> Element {
    let mut paused = use_signal(|| false);
    let mut fade = use_signal(|| DEFAULT_FADE);
    let mut intensity = use_signal(|| DEFAULT_INTENSITY);
    let mut harbour = use_signal(|| false);
    let colors = if harbour() {
        harbour_colors()
    } else {
        FoldedColors::default()
    };
    let speed = if paused() { 0.0 } else { DEFAULT_SPEED_S };
    rsx! {
        Item { slug: "folded-warm-backdrop", name: "FoldedWarmBackdrop",
            div { class: "gl-row",
                button { r#type: "button", onclick: move |_| paused.toggle(),
                    if paused() { "Resume" } else { "Pause" }
                }
                button { r#type: "button", onclick: move |_| intensity.set(0.3), "Soft" }
                button { r#type: "button", onclick: move |_| intensity.set(1.0), "Full" }
                button {
                    r#type: "button",
                    "aria-pressed": "{harbour()}",
                    onclick: move |_| harbour.toggle(),
                    "Harbour palette"
                }
                label {
                    span { "Fade " }
                    input {
                        r#type: "range",
                        min: "0",
                        max: "1",
                        step: "0.05",
                        value: "{fade()}",
                        oninput: move |event| {
                            fade.set(event.value().parse().unwrap_or(DEFAULT_FADE));
                        },
                    }
                }
            }
            FoldedWarmBackdrop {
                colors,
                speed,
                fade: fade(),
                intensity: intensity(),
                style: "height: 280px; border-radius: var(--kit-radius-card);",
                div { style: "position: relative; max-width: 520px; padding: var(--kit-space-6);",
                    p { style: "margin: 0; font-size: var(--kit-text-sm); color: var(--kit-ink-muted);",
                        "Weekly plan"
                    }
                    h2 { style: "margin: var(--kit-space-2) 0 var(--kit-space-3);",
                        "Plan the week before it plans you."
                    }
                    p { style: "margin: 0 0 var(--kit-space-4); color: var(--kit-ink);",
                        "Three commitments, one review on Friday, and room left for the work nobody scheduled."
                    }
                    button { r#type: "button", "Start a plan" }
                }
            }
        }
    }
}
