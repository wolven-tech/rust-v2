//! A little cloud with eyes on a coloured sky. A bright coloured body sits under a white glow
//! that reaches further in at the top and stays subtle at the bottom. It floats and breathes,
//! looks left and right, blinks now and then, follows the pointer with its eyes, and gives a
//! squishy bounce and a wink when clicked. Keeps still with reduced motion.
//!
//! Port losses: the animation loop (springs, blink, pointer) runs in one `document::eval`
//! script on requestAnimationFrame, and pauses off screen.

use dioxus::prelude::*;

use crate::dom::{class_list, next_id};
use crate::illustrations::frost_cloud::{
    CloudColor, EYE_H, EYE_LEFT, EYE_RIGHT, EYE_W, EYE_Y, SCRIPT, puffs,
};

const CSS: Asset = asset!("/assets/glow-cloud.css");

/// One eye: the eye gradient inside the hole, and a light shade on its inner edge, deeper at the top.
fn eye(id: &str, x: f64, side: &str, class: &str) -> Element {
    let clip = format!("{id}-clip-{side}");
    let clip_url = format!("url(#{clip})");
    let edge = format!("url(#{id}-edge)");
    let fill = format!("url(#{id}-eye)");
    let (shade_y, rx) = (EYE_Y + 2.5, EYE_W / 2.0);
    rsx! {
        g { class,
            rect { x: "{x}", y: "{EYE_Y}", width: "{EYE_W}", height: "{EYE_H}", rx: "{rx}", fill: "{fill}" }
            clipPath { id: "{clip}",
                rect { x: "{x}", y: "{EYE_Y}", width: "{EYE_W}", height: "{EYE_H}", rx: "{rx}" }
            }
            rect { x: "{x}", y: "{shade_y}", width: "{EYE_W}", height: "{EYE_H}", rx: "{rx}", class: "ui-glw__eye-shade", fill: "none", "stroke-width": "5", filter: "{edge}", "clip-path": "{clip_url}" }
        }
    }
}

#[component]
pub fn GlowCloud(
    #[props(default = true)] background: bool,
    #[props(default = CloudColor::Orange)] color: CloudColor,
    #[props(default = true)] follow_pointer: bool,
    #[props(default, into)] class: String,
    #[props(default = "A glowing cloud with eyes that floats, looks around and blinks".to_string(), into)]
    label: String,
) -> Element {
    let root_id = use_hook(|| format!("ui-glw-{}", next_id()));
    let effect_id = root_id.clone();
    use_effect(move || {
        let script = SCRIPT
            .replace("__ID__", &effect_id)
            .replace("__P__", "ui-glw");
        document::eval(&script);
    });

    let class = class_list("ui-glw", &class);
    let follow = follow_pointer.then_some("true");
    let goo = format!("url(#{root_id}-goo)");
    let soft = format!("url(#{root_id}-soft)");
    let halo = format!("url(#{root_id}-halo)");
    let edge = format!("url(#{root_id}-edge)");
    let shade = format!("url(#{root_id}-shade)");
    let mask = format!("url(#{root_id}-mask)");
    let rim = format!("url(#{root_id}-rim)");
    let body = format!("url(#{root_id}-body)");
    let shape = format!("#{root_id}-shape");
    let color_attr = color.as_str();
    rsx! {
        document::Link { rel: "stylesheet", href: CSS }
        div {
            id: "{root_id}",
            class,
            "data-bg": background.then_some(""),
            "data-color": color_attr,
            "data-follow": follow,
            role: "img",
            "aria-label": "{label}",
            svg { "viewBox": "0 0 240 240", "aria-hidden": "true",
                defs {
                    filter { id: "{root_id}-goo", x: "0", y: "0", width: "240", height: "240", "filterUnits": "userSpaceOnUse",
                        feGaussianBlur { "stdDeviation": "3.5" }
                        feColorMatrix { values: "1 0 0 0 0  0 1 0 0 0  0 0 1 0 0  0 0 0 28 -12" }
                    }
                    filter { id: "{root_id}-soft", x: "0", y: "0", width: "240", height: "240", "filterUnits": "userSpaceOnUse",
                        feGaussianBlur { "stdDeviation": "7" }
                    }
                    filter { id: "{root_id}-halo", x: "0", y: "0", width: "240", height: "240", "filterUnits": "userSpaceOnUse",
                        feGaussianBlur { "stdDeviation": "9" }
                    }
                    filter { id: "{root_id}-edge", x: "0", y: "0", width: "240", height: "240", "filterUnits": "userSpaceOnUse",
                        feGaussianBlur { "stdDeviation": "1.6" }
                    }
                    filter { id: "{root_id}-shade", x: "0", y: "0", width: "240", height: "240", "filterUnits": "userSpaceOnUse",
                        feGaussianBlur { "stdDeviation": "5" }
                    }
                    g { id: "{root_id}-shape", filter: "{goo}", {puffs()} }
                    mask { id: "{root_id}-mask", "maskUnits": "userSpaceOnUse", x: "0", y: "0", width: "240", height: "240",
                        r#use { href: "{shape}", fill: "#fff" }
                    }
                    linearGradient { id: "{root_id}-rim", x1: "0", y1: "56", x2: "0", y2: "182", "gradientUnits": "userSpaceOnUse",
                        stop { offset: "0", style: "stop-color: var(--ui-glw-rim)" }
                        stop { offset: "1", style: "stop-color: var(--ui-glw-white)" }
                    }
                    radialGradient { id: "{root_id}-body", cx: "120", cy: "108", r: "78", "gradientUnits": "userSpaceOnUse",
                        stop { offset: "0", style: "stop-color: var(--ui-glw-body-1)" }
                        stop { offset: "0.6", style: "stop-color: var(--ui-glw-body-2)" }
                        stop { offset: "1", style: "stop-color: var(--ui-glw-body-3)" }
                    }
                    linearGradient { id: "{root_id}-eye", x1: "0", y1: "0", x2: "0", y2: "1",
                        stop { offset: "0", style: "stop-color: var(--ui-glw-white)" }
                        stop { offset: "1", style: "stop-color: var(--ui-glw-eye)" }
                    }
                }

                ellipse { class: "ui-glw__shadow", cx: "120", cy: "210", rx: "54", ry: "7", filter: "{shade}" }

                g { class: "ui-glw__float",
                    g { class: "ui-glw__turn",
                        r#use { class: "ui-glw__halo", href: "{shape}", filter: "{halo}" }
                        r#use { class: "ui-glw__edge", href: "{shape}", filter: "{edge}" }
                        g { mask: "{mask}",
                            rect { width: "240", height: "240", fill: "{rim}" }
                            g { filter: "{soft}", fill: "{body}", transform: "translate(0 2) translate(120 120) scale(0.9 0.87) translate(-120 -120)",
                                {puffs()}
                            }
                            ellipse { class: "ui-glw__shine", cx: "104", cy: "80", rx: "30", ry: "12", fill: "#fff", opacity: "0.32", filter: "{shade}" }
                        }
                        g { class: "ui-glw__eyes",
                            {eye(&root_id, EYE_LEFT, "l", "ui-glw__left")}
                            {eye(&root_id, EYE_RIGHT, "r", "ui-glw__right")}
                        }
                    }
                }
            }
        }
    }
}
