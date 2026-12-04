use dioxus::prelude::*;

use crate::kit::Item;

#[component]
pub fn FoldedColourBackdropDemo() -> Element {
    use rv2_kit::motion::folded_colour_backdrop::{
        DEFAULT_SPEED_SECONDS, FoldedColourBackdrop, FoldedPalette,
    };

    let mut hero_still = use_signal(|| false);
    let mut opened = use_signal(|| 0u32);
    let hero_speed = if hero_still() {
        0.0
    } else {
        DEFAULT_SPEED_SECONDS
    };
    let count = opened();

    let hero_palette = FoldedPalette::new(
        "var(--kit-surface)",
        "color-mix(in srgb, var(--kit-id-1) 18%, var(--kit-surface))",
        "color-mix(in srgb, var(--kit-id-1) 48%, var(--kit-surface))",
        "color-mix(in srgb, var(--kit-id-5) 85%, var(--kit-surface))",
        "color-mix(in srgb, var(--kit-id-4) 55%, var(--kit-surface))",
    );
    let hero_dark = FoldedPalette::new(
        "var(--kit-ground)",
        "color-mix(in srgb, var(--kit-id-2) 26%, var(--kit-ground))",
        "color-mix(in srgb, var(--kit-id-1) 18%, var(--kit-ground))",
        "color-mix(in srgb, var(--kit-id-5) 30%, var(--kit-ground))",
        "color-mix(in srgb, var(--kit-id-3) 55%, var(--kit-ground))",
    );

    rsx! {
        Item { slug: "folded-colour-backdrop", name: "FoldedColourBackdrop",
            div { style: "display: grid; gap: var(--kit-space-5); width: 100%;",
                FoldedColourBackdrop {
                    palette: hero_palette,
                    dark_palette: Some(hero_dark),
                    speed: hero_speed,
                    style: "min-height: 340px; border-radius: var(--kit-radius-card);",
                    div { style: "display: grid; justify-items: center; gap: var(--kit-space-3); padding: 14% var(--kit-space-5) var(--kit-space-5); text-align: center;",
                        h2 { style: "margin: 0; max-width: 22ch; color: var(--kit-ink); font-size: var(--kit-text-display); font-weight: 650; line-height: 1.1;",
                            "Plan the next release with fewer surprises."
                        }
                        p { style: "margin: 0; max-width: 48ch; color: var(--kit-ink-muted);",
                            "A short summary of what is changing and why it matters."
                        }
                        div { style: "display: flex; flex-wrap: wrap; justify-content: center; gap: var(--kit-space-2);",
                            button {
                                r#type: "button",
                                style: "padding: var(--kit-space-2) var(--kit-space-4); border: 0; border-radius: var(--kit-radius); background: var(--kit-primary); color: var(--kit-on-primary); font: inherit; cursor: pointer;",
                                onclick: move |_| opened += 1,
                                "See the plan"
                            }
                            button {
                                r#type: "button",
                                "aria-pressed": if hero_still() { "true" } else { "false" },
                                style: "padding: var(--kit-space-2) var(--kit-space-4); border: 1px solid var(--kit-rule); border-radius: var(--kit-radius); background: var(--kit-surface); color: var(--kit-ink); font: inherit; cursor: pointer;",
                                onclick: move |_| hero_still.toggle(),
                                if hero_still() { "Let it move" } else { "Hold still" }
                            }
                        }
                        p { role: "status", style: "margin: 0; color: var(--kit-ink-muted); font-size: var(--kit-text-sm);",
                            "The plan has been opened {count} times in this gallery."
                        }
                    }
                }
                figure { style: "margin: 0; display: grid; justify-items: center; gap: var(--kit-space-2);",
                    FoldedColourBackdrop {
                        fade: 0.1,
                        speed: DEFAULT_SPEED_SECONDS * 1.75,
                        style: "width: min(100%, 360px); height: 180px; border-radius: var(--kit-radius-card);",
                        {rsx! {}}
                    }
                    figcaption { style: "color: var(--kit-ink-muted); font-size: var(--kit-text-sm);",
                        "Slower field with colour reaching the top edge."
                    }
                }
            }
        }
    }
}
