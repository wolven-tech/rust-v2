use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn DictationDemo() -> Element {
    use rv2_kit::illustrations::dictation_capture_panel::{DictationCapturePanel, DictationState};
    let mut state = use_signal(|| DictationState::Listening);
    let mut out = use_signal(String::new);
    // Fixed levels, all inside the standard glow band, so the light rests at mid strength.
    let samples: Vec<f64> = (0..40)
        .map(|i| 0.2 + ((i * 37) % 41) as f64 / 41.0 * 0.4)
        .collect();
    rsx! {
        Item { slug: "dictation-capture-panel", name: "DictationCapturePanel",
            div { class: "gl-row",
                button { r#type: "button", "data-action": "listen", onclick: move |_| state.set(DictationState::Listening), "Listening" }
                button { r#type: "button", "data-action": "pause", onclick: move |_| state.set(DictationState::Paused), "Pause" }
                button { r#type: "button", "data-action": "idle", onclick: move |_| state.set(DictationState::Idle), "Idle" }
            }
            div { class: "gl-stack",
                DictationCapturePanel {
                    state: state(),
                    level_samples: samples,
                    elapsed_secs: 42,
                    finish_label: "Done",
                    on_finish: move |_| out.set("finished".to_string()),
                    on_cancel: move |_| out.set("cancelled".to_string()),
                }
            }
            div { class: "gl-out", "data-out": "dictation-capture-panel", {out()} }
        }
    }
}
