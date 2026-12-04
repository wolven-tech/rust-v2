//! Agent handover scene: a chat composer card on a soft gradient. A pointer travels onto the mode pill,
//! the pill turns on, and the placeholder changes from a question prompt to a task prompt. It is an
//! illustration, not a control: hidden from assistive technology, with no focus stop.
//!
//! Design choice: one boolean, `is_engaged(active, pointer_over)`, drives every moving part through
//! `data-state`; the motion itself is CSS, so no script runs and reduced motion needs no JS check.
//! Design choice: both prompts stay in the DOM and crossfade, so a host can change either without a
//! re-mount.
//! Design choice: the card is a fixed 28em and the scene font size follows the box width, so the parts
//! scale together and never rearrange; a box narrower than the card clips it.
//! Design choice: the agent mark is a pure function of `agent_id`: one of six shapes in one of six
//! identity hues. That is 36 combinations, so two ids can share a mark.
//! Design choice: `field_width_ch` is an addition to the spec's data: the field's width in `ch`, so a
//! long task prompt can be set to fit on one line.
//! Not implemented: touch-driven engagement. A touch-only host passes `active`, as the spec asks.
//! Browser checks: pointer enter runs pointer travel, then pill settle, then prompt crossfade, and leave
//! runs the reverse; a held scene does not move when the pointer enters it; the dark theme marker switches
//! card, pill, text and backdrop; reduced motion changes state with no travel; no sideways scroll at 390
//! or 320.

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list};

const CSS: Asset = asset!("/assets/agent-handover-scene.css");

/// Shapes a mark can take.
pub const MARK_SHAPES: usize = 6;
/// Identity hues a mark can take; index `n` is the token `--kit-id-{n + 1}`.
pub const MARK_HUES: usize = 6;

/// The deterministic mark drawn beside the pill.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AgentMark {
    pub shape: usize,
    pub hue: usize,
}

/// The mark for `agent_id`: the same id always gives the same shape and hue.
pub fn agent_mark(agent_id: &str) -> AgentMark {
    let hash = agent_id.bytes().fold(0u32, |hash, b| {
        hash.wrapping_mul(31).wrapping_add(u32::from(b))
    });
    AgentMark {
        shape: hash as usize % MARK_SHAPES,
        hue: (hash / MARK_SHAPES as u32) as usize % MARK_HUES,
    }
}

/// SVG path data and fill rule for a mark shape, on a 16 by 16 grid.
pub fn mark_path(shape: usize) -> (&'static str, &'static str) {
    match shape % MARK_SHAPES {
        0 => ("M8 3a5 5 0 1 0 0.01 0Z", "nonzero"),
        1 => ("M8 2.5 13.5 8 8 13.5 2.5 8Z", "nonzero"),
        2 => ("M8 2.5 13.5 13 2.5 13Z", "nonzero"),
        3 => ("M3 3h10v10H3Z", "nonzero"),
        4 => (
            "M8 2.2 13.3 5.1 13.3 10.9 8 13.8 2.7 10.9 2.7 5.1Z",
            "nonzero",
        ),
        _ => (
            "M8 3a5 5 0 1 0 0.01 0Z M8 5.5a2.5 2.5 0 1 1 0.01 0Z",
            "evenodd",
        ),
    }
}

/// Whether the scene shows its on state: the held value when `active` is set, otherwise the pointer.
pub fn is_engaged(active: Option<bool>, pointer_over: bool) -> bool {
    active.unwrap_or(pointer_over)
}

/// Inline width for the field line: `ch` units when a width is set, otherwise the card's full width.
pub fn field_width_style(width_ch: Option<u32>) -> String {
    width_ch
        .map(|ch| format!("width: {ch}ch;"))
        .unwrap_or_default()
}

#[component]
pub fn AgentHandoverScene(
    #[props(default = "Ask a question".to_string(), into)] placeholder: String,
    #[props(default = "Hand the agent a task".to_string(), into)] agent_placeholder: String,
    #[props(default = "Agent".to_string(), into)] mode_label: String,
    #[props(default = "agent".to_string(), into)] agent_id: String,
    #[props(default)] active: Option<bool>,
    #[props(default)] field_width_ch: Option<u32>,
    #[props(default)] class_name: String,
) -> Element {
    let mut pointer_over = use_signal(|| false);
    let engaged = is_engaged(active, pointer_over());
    let state = if engaged { "on" } else { "off" };
    let held = active.is_some();
    let mark = agent_mark(&agent_id);
    let (mark_d, mark_rule) = mark_path(mark.shape);
    let mark_style = format!("color: var(--kit-id-{});", mark.hue + 1);
    let line_style = field_width_style(field_width_ch);
    let class = class_list("kit-ahs", &class_name);
    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        div { class, "data-state": state, "data-held": held.then_some("true"),
            "aria-hidden": "true",
            onmouseenter: move |_| pointer_over.set(true),
            onmouseleave: move |_| pointer_over.set(false),
            span { class: "kit-ahs__backdrop" }
            div { class: "kit-ahs__scene",
                div { class: "kit-ahs__card",
                    div { class: "kit-ahs__line", style: "{line_style}",
                        span { class: "kit-ahs__text kit-ahs__text--question", "{placeholder}" }
                        span { class: "kit-ahs__text kit-ahs__text--task", "{agent_placeholder}" }
                    }
                    div { class: "kit-ahs__tools",
                        span { class: "kit-ahs__glyph kit-ahs__glyph--ring",
                            svg { view_box: "0 0 16 16", fill: "none", stroke: "currentColor",
                                "stroke-width": "1.3", "stroke-linecap": "round",
                                path { d: "M8 3.5v9M3.5 8h9" }
                            }
                        }
                        span { class: "kit-ahs__glyph",
                            svg { view_box: "0 0 16 16", fill: "none", stroke: "currentColor",
                                "stroke-width": "1.3", "stroke-linecap": "round",
                                path { d: "M10.5 6.5 7 10a1.6 1.6 0 0 1-2.3-2.3l4-4a2.5 2.5 0 0 1 3.6 3.6l-4.2 4.2" }
                            }
                        }
                        span { class: "kit-ahs__spacer" }
                        span { class: "kit-ahs__pill-wrap",
                            span { class: "kit-ahs__pill", "data-state": state,
                                span { class: "kit-ahs__mark", style: "{mark_style}",
                                    svg { class: "kit-ahs__mark-svg", view_box: "0 0 16 16", "aria-hidden": "true",
                                        path { d: mark_d, fill: "currentColor", "fill-rule": mark_rule }
                                    }
                                }
                                span { class: "kit-ahs__pill-label", "{mode_label}" }
                            }
                            span { class: "kit-ahs__pointer", "aria-hidden": "true",
                                svg { view_box: "0 0 12 12",
                                    path { d: "M1 1v9.5l2.6-2.4 1.8 3.9 1.6-.8-1.8-3.8h3.6Z" }
                                }
                            }
                        }
                        span { class: "kit-ahs__glyph",
                            svg { view_box: "0 0 16 16", fill: "none", stroke: "currentColor",
                                "stroke-width": "1.3", "stroke-linecap": "round",
                                rect { x: "6", y: "2.5", width: "4", height: "7", rx: "2" }
                                path { d: "M4 8a4 4 0 0 0 8 0M8 12v2" }
                            }
                        }
                    }
                }
            }
        }
    }
}
