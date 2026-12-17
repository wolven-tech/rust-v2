use dioxus::prelude::*;
use rv2_kit::motion::tidal_wash_backdrop::{TidalWashBackdrop, TidePalette};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Theme {
    Light,
    Dark,
}

impl Theme {
    fn attr(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

fn theme_button_style(pressed: bool) -> &'static str {
    if pressed {
        "font: inherit; padding: var(--kit-space-2) var(--kit-space-4); border-radius: var(--kit-radius-sm); border: 1px solid var(--kit-accent); background: var(--kit-accent); color: var(--kit-on-ink); cursor: pointer;"
    } else {
        "font: inherit; padding: var(--kit-space-2) var(--kit-space-4); border-radius: var(--kit-radius-sm); border: 1px solid var(--kit-rule); background: var(--kit-surface); color: var(--kit-ink); cursor: pointer;"
    }
}

/// A warm five-colour set for the custom palette example. Host-supplied colours, so they are
/// literals rather than registers.
fn warm_palette() -> TidePalette {
    TidePalette {
        paper: "#fdf6ec".into(),
        light: "#ffd6a5".into(),
        mid: "#fb8b24".into(),
        deep: "#9a3412".into(),
        accent: "#e85d04".into(),
    }
}

#[component]
pub fn TidalWashBackdropDemo() -> Element {
    let mut theme = use_signal(|| Theme::Light);
    let current = theme();
    let theme_attr = current.attr();
    let light_pressed = (current == Theme::Light).to_string();
    let dark_pressed = (current == Theme::Dark).to_string();
    let light_style = theme_button_style(current == Theme::Light);
    let dark_style = theme_button_style(current == Theme::Dark);

    rsx! {
        div {
            "data-theme": "{theme_attr}",
            style: "display: grid; gap: var(--kit-space-4); padding: var(--kit-space-4); background: var(--kit-ground); color: var(--kit-ink); border-radius: var(--kit-radius-card);",

            div { "role": "group", "aria-label": "Theme", style: "display: flex; gap: var(--kit-space-2);",
                button {
                    r#type: "button",
                    "aria-pressed": "{light_pressed}",
                    style: "{light_style}",
                    onclick: move |_| theme.set(Theme::Light),
                    "Light"
                }
                button {
                    r#type: "button",
                    "aria-pressed": "{dark_pressed}",
                    style: "{dark_style}",
                    onclick: move |_| theme.set(Theme::Dark),
                    "Dark"
                }
            }

            TidalWashBackdrop {
                style: "min-height: clamp(260px, 48vw, 380px); border: 1px solid var(--kit-rule-soft);",
                div { style: "padding: var(--kit-space-6); max-width: 34rem;",
                    h2 { style: "margin: 0; font-size: var(--kit-text-display); line-height: 1.1; color: var(--kit-ink);",
                        "Ship the quiet release"
                    }
                    p { style: "margin: var(--kit-space-3) 0 0; color: var(--kit-ink-muted);",
                        "Every change lands behind a flag, so a Tuesday deploy stays boring."
                    }
                }
            }

            section {
                style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 260px), 1fr)); gap: var(--kit-space-4);",
                "aria-label": "Examples",

                figure { style: "margin: 0; display: grid; gap: var(--kit-space-2); min-width: 0;",
                    TidalWashBackdrop {
                        palette: Some(warm_palette()),
                        style: "height: 220px;",
                        div { style: "padding: var(--kit-space-4); font-weight: 600; color: var(--kit-ink);",
                            "Warm five-colour set"
                        }
                    }
                    figcaption { style: "font-size: var(--kit-text-sm); color: var(--kit-ink-muted);",
                        span { "Example: " }
                        span { "Custom palette" }
                    }
                }

                figure { style: "margin: 0; display: grid; gap: var(--kit-space-2); min-width: 0;",
                    TidalWashBackdrop {
                        cycle_seconds: 90.0,
                        fade: 0.0,
                        style: "height: 220px;",
                        div { style: "padding: var(--kit-space-4); font-weight: 600; color: var(--kit-ink);",
                            "Colour reaches the top edge"
                        }
                    }
                    figcaption { style: "font-size: var(--kit-text-sm); color: var(--kit-ink-muted);",
                        span { "Example: " }
                        span { "Slow loop" }
                    }
                }
            }
        }
    }
}
