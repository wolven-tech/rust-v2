//! A little cloud with eyes on a coloured sky. Frosted white and a little see-through, the sky
//! shows through softly towards the bottom, and the eyes are cut out of it. It floats and
//! breathes, looks left and right, blinks now and then, follows the pointer with its eyes, and
//! gives a squishy bounce and a wink when clicked. Keeps still with reduced motion.
//!
//! Port losses: the animation loop (springs, blink, pointer) runs in one `document::eval`
//! script on requestAnimationFrame, and pauses off screen.

use dioxus::prelude::*;

use crate::dom::{class_list, next_id};

const CSS: Asset = asset!("/assets/frost-cloud.css");

/// Motion engine. `__ID__` is the root's DOM id and `__P__` the class prefix. Reads
/// `data-follow` from the root each event.
pub(crate) const SCRIPT: &str = r#"
const root = document.getElementById("__ID__");
if (!root) return;
const q = (name) => root.querySelector(".__P____" + name);
const floatEl = q("float");
const turnEl = q("turn");
const eyesEl = q("eyes");
const leftEl = q("left");
const rightEl = q("right");
const shineEl = q("shine");
const shadowEl = q("shadow");
const still = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
const CX = 120;
const CY = 120;
const BOTTOM = 180;
const EYES = { y: 106, w: 18, h: 31, left: 96.5, right: 127.5 };
const GLANCES = [
  { x: 0, y: 0 }, { x: -1, y: 0.05 }, { x: 1, y: -0.05 }, { x: 0, y: 0 }, { x: 0.65, y: -0.55 }, { x: -0.7, y: 0.35 },
];
const about = (x, y, t) => `translate(${x} ${y}) ${t} translate(${-x} ${-y})`;
const look = { x: 0, y: 0, vx: 0, vy: 0 };
const target = { x: 0, y: 0 };
const squish = { p: 0, v: 0 };
let pointer = false;
let nextGlance = 1.2;
let nextBlink = 1.8;
let blinkAt = -1;
let blinkTwice = false;
let winkAt = -1;
let frame = 0;
let last = 0;
let time = 0;
const blinkScale = (since, length = 0.16) => (since < 0 || since > length ? 1 : 1 - 0.9 * Math.sin((since / length) * Math.PI));

const draw = () => {
  const float = still ? 0 : Math.sin(time * 1.1) * 5;
  const breathe = still ? 0 : Math.sin(time * 1.1 + Math.PI / 2) * 0.012;
  const sy = 1 + breathe - squish.p * 0.12;
  const sx = 1 - breathe + squish.p * 0.1;
  floatEl.setAttribute("transform", `translate(0 ${float.toFixed(2)}) ${about(CX, BOTTOM, `scale(${sx.toFixed(4)} ${sy.toFixed(4)})`)}`);
  turnEl.setAttribute("transform", `translate(${(look.x * 4).toFixed(2)} ${(look.y * 2).toFixed(2)}) ${about(CX, CY, `rotate(${(look.x * 2.5).toFixed(2)}) scale(${(1 - Math.abs(look.x) * 0.025).toFixed(4)} 1)`)}`);
  eyesEl.setAttribute("transform", `translate(${(look.x * 12).toFixed(2)} ${(look.y * 7).toFixed(2)})`);
  shineEl.setAttribute("transform", `translate(${(-look.x * 7).toFixed(2)} ${(-look.y * 3).toFixed(2)})`);
  const both = blinkAt < 0 ? 1 : Math.min(blinkScale(time - blinkAt), blinkTwice ? blinkScale(time - blinkAt - 0.26) : 1);
  const wink = blinkScale(time - winkAt, 0.34);
  const eyeY = EYES.y + EYES.h / 2;
  leftEl.setAttribute("transform", about(EYES.left + EYES.w / 2, eyeY, `scale(1 ${both.toFixed(3)})`));
  rightEl.setAttribute("transform", about(EYES.right + EYES.w / 2, eyeY, `scale(1 ${Math.min(both, wink).toFixed(3)})`));
  const lift = (float + 5) / 10;
  shadowEl.setAttribute("transform", about(CX, 210, `scale(${(1 - lift * 0.12).toFixed(3)} 1)`));
  shadowEl.setAttribute("opacity", (0.34 - lift * 0.1).toFixed(3));
};

const tick = (now) => {
  if (!root.isConnected) { stop(); return; }
  const dt = Math.min(0.05, (now - (last || now)) / 1000);
  last = now;
  time += dt;
  if (!pointer && time > nextGlance) {
    const g = GLANCES[Math.floor(Math.random() * GLANCES.length)];
    target.x = g.x;
    target.y = g.y;
    nextGlance = time + 1.4 + Math.random() * 2.2;
  }
  if (time > nextBlink) {
    blinkAt = time;
    blinkTwice = Math.random() < 0.25;
    nextBlink = time + 2.4 + Math.random() * 3;
  }
  look.vx += ((target.x - look.x) * 70 - look.vx * 13) * dt;
  look.vy += ((target.y - look.y) * 70 - look.vy * 13) * dt;
  look.x += look.vx * dt;
  look.y += look.vy * dt;
  squish.v += (-squish.p * 220 - squish.v * 9) * dt;
  squish.p += squish.v * dt;
  draw();
  frame = requestAnimationFrame(tick);
};
const start = () => {
  if (frame || still) return;
  last = 0;
  frame = requestAnimationFrame(tick);
};
const stop = () => {
  cancelAnimationFrame(frame);
  frame = 0;
};

new IntersectionObserver(([e]) => (e.isIntersecting ? start() : stop())).observe(root);
root.addEventListener("pointermove", (e) => {
  if (root.dataset.follow !== "true") return;
  const r = root.getBoundingClientRect();
  pointer = true;
  target.x = Math.max(-1, Math.min(1, ((e.clientX - r.left) / r.width - 0.5) * 2.4));
  target.y = Math.max(-1, Math.min(1, ((e.clientY - r.top) / r.height - 0.5) * 2.4));
});
root.addEventListener("pointerleave", () => {
  pointer = false;
  target.x = 0;
  target.y = 0;
  nextGlance = time + 1.2;
});
root.addEventListener("pointerdown", () => {
  squish.p = 0.9;
  squish.v = 0;
  winkAt = time + 0.12;
});
draw();
"#;

const PUFFS: [(f64, f64, f64); 5] = [
    (115.0, 93.0, 43.0),
    (163.0, 111.0, 39.0),
    (156.0, 155.0, 31.0),
    (107.0, 155.0, 35.0),
    (72.0, 126.0, 34.0),
];

pub(crate) const EYE_Y: f64 = 106.0;
pub(crate) const EYE_W: f64 = 18.0;
pub(crate) const EYE_H: f64 = 31.0;
pub(crate) const EYE_LEFT: f64 = 96.5;
pub(crate) const EYE_RIGHT: f64 = 127.5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CloudColor {
    /// A blue-to-cyan sky.
    #[default]
    Blue,
    /// A red-to-orange sky.
    Orange,
}

impl CloudColor {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::Orange => "orange",
        }
    }
}

/// The five puffs and the core that the goo filter melts into one shape.
pub(crate) fn puffs() -> Element {
    rsx! {
        for (cx, cy, r) in PUFFS {
            circle { cx: "{cx}", cy: "{cy}", r: "{r}" }
        }
        rect { x: "80", y: "100", width: "80", height: "65" }
    }
}

/// One eye: a soft shade around the hole, the sky colour inside, and a darker inner edge at the top.
fn eye(id: &str, x: f64, side: &str, class: &str) -> Element {
    let clip = format!("{id}-clip-{side}");
    let clip_url = format!("url(#{clip})");
    let edge = format!("url(#{id}-edge)");
    let hole = format!("url(#{id}-hole)");
    let (drop_x, drop_y, drop_w, drop_h) = (x - 1.5, EYE_Y - 1.0, EYE_W + 3.0, EYE_H + 3.0);
    let (shade_y, rx) = (EYE_Y + 2.5, EYE_W / 2.0);
    let drop_rx = rx + 1.5;
    rsx! {
        g { class,
            rect { x: "{drop_x}", y: "{drop_y}", width: "{drop_w}", height: "{drop_h}", rx: "{drop_rx}", class: "ui-fc__eye-drop", filter: "{edge}" }
            rect { x: "{x}", y: "{EYE_Y}", width: "{EYE_W}", height: "{EYE_H}", rx: "{rx}", fill: "{hole}" }
            clipPath { id: "{clip}",
                rect { x: "{x}", y: "{EYE_Y}", width: "{EYE_W}", height: "{EYE_H}", rx: "{rx}" }
            }
            rect { x: "{x}", y: "{shade_y}", width: "{EYE_W}", height: "{EYE_H}", rx: "{rx}", class: "ui-fc__eye-shade", fill: "none", "stroke-width": "5", filter: "{edge}", "clip-path": "{clip_url}" }
        }
    }
}

#[component]
pub fn FrostCloud(
    #[props(default = true)] background: bool,
    #[props(default)] color: CloudColor,
    #[props(default = true)] follow_pointer: bool,
    #[props(default, into)] class: String,
    #[props(default = "A frosted white cloud with eyes that floats, looks around and blinks".to_string(), into)]
    label: String,
) -> Element {
    let root_id = use_hook(|| format!("ui-fc-{}", next_id()));
    let effect_id = root_id.clone();
    use_effect(move || {
        let script = SCRIPT
            .replace("__ID__", &effect_id)
            .replace("__P__", "ui-fc");
        document::eval(&script);
    });

    let class = class_list("ui-fc", &class);
    let follow = follow_pointer.then_some("true");
    let goo = format!("url(#{root_id}-goo)");
    let soft = format!("url(#{root_id}-soft)");
    let halo = format!("url(#{root_id}-halo)");
    let edge = format!("url(#{root_id}-edge)");
    let shade = format!("url(#{root_id}-shade)");
    let mask = format!("url(#{root_id}-mask)");
    let frost = format!("url(#{root_id}-frost)");
    let shape = format!("#{root_id}-shape");
    rsx! {
        document::Link { rel: "stylesheet", href: CSS }
        div {
            id: "{root_id}",
            class,
            "data-bg": background.then_some(""),
            "data-color": color.as_str(),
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
                        feGaussianBlur { "stdDeviation": "12" }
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
                        r#use {href: "{shape}", fill: "#fff" }
                    }
                    linearGradient { id: "{root_id}-frost", x1: "0", y1: "50", x2: "0", y2: "192", "gradientUnits": "userSpaceOnUse",
                        stop { offset: "0", style: "stop-color: var(--ui-fc-white)" }
                        stop { offset: "1", style: "stop-color: var(--ui-fc-frost); stop-opacity: 0.97" }
                    }
                    linearGradient { id: "{root_id}-hole", x1: "0", y1: "0", x2: "0", y2: "1",
                        stop { offset: "0", style: "stop-color: var(--ui-fc-hole-1)" }
                        stop { offset: "1", style: "stop-color: var(--ui-fc-hole-2)" }
                    }
                }

                ellipse { class: "ui-fc__shadow", cx: "120", cy: "210", rx: "54", ry: "7", filter: "{shade}" }

                g { class: "ui-fc__float",
                    g { class: "ui-fc__turn",
                        r#use {class: "ui-fc__halo", href: "{shape}", filter: "{halo}" }
                        r#use {class: "ui-fc__edge", href: "{shape}", filter: "{edge}" }
                        g { mask: "{mask}",
                            rect { width: "240", height: "240", fill: "{frost}" }
                            g { class: "ui-fc__tint", filter: "{soft}", transform: "translate(-6 18) translate(120 120) scale(0.84 0.78) translate(-120 -120)",
                                {puffs()}
                            }
                            ellipse { class: "ui-fc__shine", cx: "108", cy: "78", rx: "34", ry: "14", fill: "#fff", opacity: "0.75", filter: "{shade}" }
                        }
                        g { class: "ui-fc__eyes",
                            {eye(&root_id, EYE_LEFT, "l", "ui-fc__left")}
                            {eye(&root_id, EYE_RIGHT, "r", "ui-fc__right")}
                        }
                    }
                }
            }
        }
    }
}
