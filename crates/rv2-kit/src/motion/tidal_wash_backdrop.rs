//! Tidal wash backdrop: an animated colour field that fills its container and sits behind
//! content. Colour is spread across the surface and fades toward a paper-coloured top edge, so
//! text placed in the upper third keeps full contrast.
//!
//! Design choice: the field is a canvas painted at a quarter of its displayed size and softened
//! by a CSS blur sized in container-width units, so the look is proportionate at every width.
//! The canvas overhangs the root by 8% on each side, so the blur never shows an edge.
//! Design choice: `field_frame(phase)` is a pure function of the loop phase. Every orbit uses
//! whole-number harmonics and the regulator reads only the current frame, so the loop closes at
//! its wrap point with no history to carry.
//! Design choice: the regulator pulls the colour centroid to a fixed point in the lower half,
//! not to a measured average over the loop, for the same reason.
//! Design choice: the field reads `--kit-tide-*` custom properties on every painted frame, so a
//! theme switch recolours the field without restarting the loop. A host palette is written inline
//! over those properties, and an entry that fails `safe_color` leaves its slot on the theme default.
//! Design choice: a still frame is drawn at phase 0 and repainted only when the palette or config
//! changes, checked twice a second.
//! Design choice: the canvas, observers and frame callback go through web-sys, not
//! `document::eval`, so a strict CSP without `'unsafe-eval'` still runs the field (see
//! `internal.rs`). Off wasm there is no canvas, so only the paper and the children render.
//!
//! Not implemented: per-theme palette props. A host `palette` applies to both themes; a host that
//! needs different colours per theme sets the `--kit-tide-*` properties from its own class.
//! Not implemented: adaptive frame rate. The cap is a fixed 24 fps.
//!
//! Browser checks: successive frames differ and the loop closes with no seam; a zero cycle and
//! reduced motion both hold one frame; scrolling out stops drawing and scrolling back resumes; a
//! theme switch recolours without a reload; fade 1 paints the top edge paper and fade 0 lets
//! colour reach it; children take clicks and focus; phone width does not overflow.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, each_resize, next_id};

const CSS: Asset = asset!("/assets/tidal-wash-backdrop.css");

/// Loop length used when `cycle_seconds` is not given.
pub const LOOP_SECONDS: f64 = 36.0;

/// Minimum interval between painted frames: 24 frames per second.
pub const FRAME_INTERVAL_MS: f64 = 1000.0 / 24.0;

const TAU: f64 = std::f64::consts::TAU;

const WOBBLE_X: f64 = 0.16;
const WOBBLE_X_SECOND: f64 = 0.05;
const DRIFT_X: f64 = 0.05;
const WOBBLE_Y: f64 = 0.10;
const WOBBLE_Y_SECOND: f64 = 0.04;
const DRIFT_Y: f64 = 0.03;

/// The colour centroid is pulled toward this point, in stage fractions, by `REGULATE_GAIN`.
const REGULATE_TARGET: (f64, f64) = (0.5, 0.6);
const REGULATE_GAIN: f64 = 0.5;

/// One soft colour spot in the loop's template. `slot` indexes the palette: 1 light, 2 mid,
/// 3 deep, 4 accent. Slot 0 is the paper.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blob {
    pub slot: usize,
    pub cx: f64,
    pub cy: f64,
    pub radius: f64,
    /// Offset into the loop, in cycles.
    pub phase: f64,
}

/// The four spots, placed through the lower half so colour sits there at rest.
pub const BLOBS: [Blob; 4] = [
    Blob {
        slot: 1,
        cx: 0.22,
        cy: 0.72,
        radius: 0.62,
        phase: 0.0,
    },
    Blob {
        slot: 2,
        cx: 0.74,
        cy: 0.70,
        radius: 0.58,
        phase: 0.25,
    },
    Blob {
        slot: 3,
        cx: 0.48,
        cy: 0.92,
        radius: 0.70,
        phase: 0.5,
    },
    Blob {
        slot: 4,
        cx: 0.36,
        cy: 0.58,
        radius: 0.48,
        phase: 0.75,
    },
];

/// A spot's position for one frame, in stage fractions (`x` and `y` from the top left).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub slot: usize,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
}

/// Positions of every spot at `phase`, after the regulator. Periodic in `phase` with period 1.
pub fn field_frame(phase: f64) -> [Spot; 4] {
    let drift_x = DRIFT_X * (TAU * phase).sin();
    let drift_y = DRIFT_Y * (TAU * phase).cos();
    let mut spots = BLOBS.map(|blob| {
        let t = TAU * (phase + blob.phase);
        Spot {
            slot: blob.slot,
            x: blob.cx + WOBBLE_X * t.cos() + WOBBLE_X_SECOND * (2.0 * t + 1.3).sin() + drift_x,
            y: blob.cy + WOBBLE_Y * t.sin() + WOBBLE_Y_SECOND * (2.0 * t).cos() + drift_y,
            radius: blob.radius,
        }
    });
    regulate(&mut spots);
    spots
}

/// Moves every spot by the same offset that carries the centroid part of the way to
/// `REGULATE_TARGET`. Colour never gathers in one corner for long.
pub fn regulate(spots: &mut [Spot]) {
    if spots.is_empty() {
        return;
    }
    let n = spots.len() as f64;
    let mean_x = spots.iter().map(|s| s.x).sum::<f64>() / n;
    let mean_y = spots.iter().map(|s| s.y).sum::<f64>() / n;
    let (target_x, target_y) = REGULATE_TARGET;
    let dx = (target_x - mean_x) * REGULATE_GAIN;
    let dy = (target_y - mean_y) * REGULATE_GAIN;
    for spot in spots {
        spot.x += dx;
        spot.y += dy;
    }
}

/// Clamps to `0..=1`; NaN reads as 0.
pub fn unit(value: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

/// The loop length in seconds. Zero, negative and non-finite values give 0, which is a still frame.
pub fn loop_seconds(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

/// The fade band as `(solid, reach)` in fractions of the height. Paper is opaque down to `solid`
/// and gone by `reach`. Its strength at the top edge is `unit(fade)`, so `fade` 0 has no paper.
pub fn fade_stops(fade: f64) -> (f64, f64) {
    let fade = unit(fade);
    (0.3 * fade, 0.3 + 0.5 * fade)
}

/// Palette in the order the field reads it: paper, light, mid, deep, accent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TidePalette {
    pub paper: String,
    pub light: String,
    pub mid: String,
    pub deep: String,
    pub accent: String,
}

/// Loop and draw settings of one field. `cycle` is in seconds, 0 for a still field; `fade` and
/// `strength` are in `0..=1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TideConfig {
    pub cycle: f64,
    pub fade: f64,
    pub strength: f64,
}

/// A colour value that is safe to place in a style attribute: plain colour syntax only, no
/// quotes, braces, semicolons or `url`.
pub fn safe_color(value: &str) -> Option<String> {
    let value = value.trim();
    let plain = !value.is_empty()
        && value.len() <= 96
        && value.chars().all(|c| {
            c.is_ascii_alphanumeric()
                || matches!(c, '#' | '(' | ')' | ',' | '.' | '%' | '-' | '+' | '/' | ' ')
        })
        && !value.to_ascii_lowercase().contains("url");
    plain.then(|| value.to_string())
}

/// Inline `--kit-tide-*` overrides for a host palette. Invalid entries are left out.
pub fn palette_style(palette: Option<&TidePalette>) -> String {
    let Some(palette) = palette else {
        return String::new();
    };
    [
        ("paper", &palette.paper),
        ("light", &palette.light),
        ("mid", &palette.mid),
        ("deep", &palette.deep),
        ("accent", &palette.accent),
    ]
    .into_iter()
    .filter_map(|(slot, value)| {
        safe_color(value).map(|color| format!("--kit-tide-{slot}: {color};"))
    })
    .collect::<Vec<_>>()
    .join(" ")
}

fn join_style(base: &str, extra: &str) -> String {
    [base.trim(), extra.trim()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(target_arch = "wasm32")]
mod web {
    use std::cell::{Cell, RefCell};
    use std::rc::{Rc, Weak};

    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;
    use wasm_bindgen::closure::Closure;
    use web_sys::{
        CanvasRenderingContext2d, HtmlCanvasElement, HtmlElement, IntersectionObserver,
        IntersectionObserverEntry, MediaQueryList,
    };

    use super::{FRAME_INTERVAL_MS, TideConfig, fade_stops, field_frame};

    const REDUCED_MOTION: &str = "(prefers-reduced-motion: reduce)";
    /// Interval of the still-field check for palette and config changes.
    const HEARTBEAT_MS: i32 = 500;
    /// Longest step counted as visible time, so a stalled tab does not jump the field.
    const MAX_STEP_MS: f64 = 250.0;
    /// Custom properties read in order: paper, light, mid, deep, accent.
    const TOKENS: [&str; 5] = [
        "--kit-tide-paper",
        "--kit-tide-light",
        "--kit-tide-mid",
        "--kit-tide-deep",
        "--kit-tide-accent",
    ];

    type Rgb = [f64; 3];
    type Colours = [Rgb; 5];

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Mode {
        Paused,
        Still,
        Playing,
    }

    impl Mode {
        fn name(self) -> &'static str {
            match self {
                Self::Paused => "paused",
                Self::Still => "still",
                Self::Playing => "playing",
            }
        }
    }

    pub(in crate::motion::tidal_wash_backdrop) struct Backdrop {
        inner: Rc<Inner>,
    }

    struct Inner {
        root: HtmlElement,
        canvas: HtmlCanvasElement,
        ctx: CanvasRenderingContext2d,
        probe: CanvasRenderingContext2d,
        query: MediaQueryList,
        config: Cell<TideConfig>,
        reduced: Cell<bool>,
        visible: Cell<bool>,
        mode: Cell<Option<Mode>>,
        phase: Cell<f64>,
        last_ts: Cell<Option<f64>>,
        drawn: Cell<Option<(TideConfig, Colours)>>,
        frame_id: Cell<Option<i32>>,
        timer_id: Cell<Option<i32>>,
        frame: Closure<dyn FnMut(f64)>,
        on_beat: Closure<dyn FnMut()>,
        on_motion: Closure<dyn FnMut()>,
        visibility: RefCell<Option<(IntersectionObserver, Closure<dyn FnMut(js_sys::Array)>)>>,
    }

    impl Backdrop {
        pub(in crate::motion::tidal_wash_backdrop) fn mount(
            root_id: &str,
            config: TideConfig,
        ) -> Option<Self> {
            let window = web_sys::window()?;
            let root = window
                .document()?
                .get_element_by_id(root_id)?
                .dyn_into::<HtmlElement>()
                .ok()?;
            let canvas = root
                .query_selector("canvas")
                .ok()??
                .dyn_into::<HtmlCanvasElement>()
                .ok()?;
            let ctx = canvas
                .get_context("2d")
                .ok()
                .flatten()
                .and_then(|context| context.dyn_into::<CanvasRenderingContext2d>().ok());
            let probe = probe_context();
            let (Some(ctx), Some(probe)) = (ctx, probe) else {
                let _ = root.set_attribute("data-state", "unsupported");
                return None;
            };
            let query = window.match_media(REDUCED_MOTION).ok()??;
            let reduced = query.matches();
            let inner = Rc::new_cyclic(|weak: &Weak<Inner>| {
                let (frame, on_beat, on_motion) = callbacks(weak);
                Inner {
                    root,
                    canvas,
                    ctx,
                    probe,
                    query,
                    config: Cell::new(config),
                    reduced: Cell::new(reduced),
                    visible: Cell::new(true),
                    mode: Cell::new(None),
                    phase: Cell::new(0.0),
                    last_ts: Cell::new(None),
                    drawn: Cell::new(None),
                    frame_id: Cell::new(None),
                    timer_id: Cell::new(None),
                    frame,
                    on_beat,
                    on_motion,
                    visibility: RefCell::new(None),
                }
            });
            let backdrop = Backdrop { inner };
            let listener: &js_sys::Function = backdrop.inner.on_motion.as_ref().unchecked_ref();
            let _ = backdrop
                .inner
                .query
                .add_event_listener_with_callback("change", listener);
            watch(&backdrop.inner);
            resize(&backdrop.inner);
            apply(&backdrop.inner);
            Some(backdrop)
        }

        pub(in crate::motion::tidal_wash_backdrop) fn configure(&self, config: TideConfig) {
            self.inner.config.set(config);
            apply(&self.inner);
        }

        /// Repaints a still field at its new size; a playing field resizes on its next frame.
        pub(in crate::motion::tidal_wash_backdrop) fn refresh(&self) {
            if self.inner.mode.get() == Some(Mode::Still) {
                paint(&self.inner, 0.0);
            }
        }
    }

    impl Drop for Inner {
        fn drop(&mut self) {
            if let Some(window) = web_sys::window() {
                if let Some(id) = self.frame_id.take() {
                    let _ = window.cancel_animation_frame(id);
                }
                if let Some(id) = self.timer_id.take() {
                    window.clear_interval_with_handle(id);
                }
            }
            let listener: &js_sys::Function = self.on_motion.as_ref().unchecked_ref();
            let _ = self
                .query
                .remove_event_listener_with_callback("change", listener);
            if let Some((observer, _callback)) = self.visibility.get_mut().take() {
                observer.disconnect();
            }
        }
    }

    /// A 1x1 canvas that turns any CSS colour into RGB by pixel readback.
    fn probe_context() -> Option<CanvasRenderingContext2d> {
        let probe = web_sys::window()?
            .document()?
            .create_element("canvas")
            .ok()?
            .dyn_into::<HtmlCanvasElement>()
            .ok()?;
        probe.set_width(1);
        probe.set_height(1);
        let options: JsValue = js_sys::Object::new().into();
        js_sys::Reflect::set(
            &options,
            &JsValue::from_str("willReadFrequently"),
            &JsValue::TRUE,
        )
        .ok()?;
        probe
            .get_context_with_context_options("2d", &options)
            .ok()
            .flatten()?
            .dyn_into::<CanvasRenderingContext2d>()
            .ok()
    }

    fn callbacks(
        weak: &Weak<Inner>,
    ) -> (
        Closure<dyn FnMut(f64)>,
        Closure<dyn FnMut()>,
        Closure<dyn FnMut()>,
    ) {
        let frame_owner = weak.clone();
        let frame = Closure::<dyn FnMut(f64)>::new(move |ts: f64| {
            if let Some(inner) = frame_owner.upgrade() {
                tick(&inner, ts);
            }
        });
        let beat_owner = weak.clone();
        let on_beat = Closure::<dyn FnMut()>::new(move || {
            if let Some(inner) = beat_owner.upgrade() {
                beat(&inner);
            }
        });
        let motion_owner = weak.clone();
        let on_motion = Closure::<dyn FnMut()>::new(move || {
            if let Some(inner) = motion_owner.upgrade() {
                inner.reduced.set(inner.query.matches());
                apply(&inner);
            }
        });
        (frame, on_beat, on_motion)
    }

    fn watch(inner: &Rc<Inner>) {
        let owner = Rc::downgrade(inner);
        let callback = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            let Some(inner) = owner.upgrade() else {
                return;
            };
            let last = entries.length().saturating_sub(1);
            let Ok(entry) = entries.get(last).dyn_into::<IntersectionObserverEntry>() else {
                return;
            };
            inner.visible.set(entry.is_intersecting());
            apply(&inner);
        });
        let callback_fn: &js_sys::Function = callback.as_ref().unchecked_ref();
        let Ok(observer) = IntersectionObserver::new(callback_fn) else {
            return;
        };
        observer.observe(&inner.root);
        *inner.visibility.borrow_mut() = Some((observer, callback));
    }

    fn apply(inner: &Inner) {
        let config = inner.config.get();
        let next = if !inner.visible.get() {
            Mode::Paused
        } else if inner.reduced.get() || config.cycle <= 0.0 {
            Mode::Still
        } else {
            Mode::Playing
        };
        if inner.mode.get() == Some(next) {
            if next == Mode::Still {
                paint(inner, 0.0);
            }
            if next != Mode::Playing || inner.frame_id.get().is_some() {
                return;
            }
        }
        stop(inner);
        inner.mode.set(Some(next));
        let _ = inner.root.set_attribute("data-state", next.name());
        match next {
            Mode::Still => {
                paint(inner, 0.0);
                start_beat(inner);
            }
            Mode::Playing => {
                inner.last_ts.set(None);
                request(inner);
            }
            Mode::Paused => {}
        }
    }

    fn stop(inner: &Inner) {
        let Some(window) = web_sys::window() else {
            return;
        };
        if let Some(id) = inner.frame_id.take() {
            let _ = window.cancel_animation_frame(id);
        }
        if let Some(id) = inner.timer_id.take() {
            window.clear_interval_with_handle(id);
        }
    }

    fn request(inner: &Inner) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let callback: &js_sys::Function = inner.frame.as_ref().unchecked_ref();
        if let Ok(id) = window.request_animation_frame(callback) {
            inner.frame_id.set(Some(id));
        }
    }

    fn start_beat(inner: &Inner) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let callback: &js_sys::Function = inner.on_beat.as_ref().unchecked_ref();
        if let Ok(id) =
            window.set_interval_with_callback_and_timeout_and_arguments_0(callback, HEARTBEAT_MS)
        {
            inner.timer_id.set(Some(id));
        }
    }

    fn tick(inner: &Inner, ts: f64) {
        inner.frame_id.set(None);
        let last = inner.last_ts.get();
        if let Some(prev) = last {
            if ts - prev < FRAME_INTERVAL_MS {
                request(inner);
                return;
            }
        }
        let dt = last.map_or(0.0, |prev| (ts - prev).min(MAX_STEP_MS));
        inner.last_ts.set(Some(ts));
        let config = inner.config.get();
        if config.cycle > 0.0 {
            let phase = (inner.phase.get() + dt / (config.cycle * 1000.0)) % 1.0;
            inner.phase.set(phase);
        }
        paint(inner, inner.phase.get());
        request(inner);
    }

    /// Still fields repaint when the palette or the config changes under them.
    fn beat(inner: &Inner) {
        let config = inner.config.get();
        let colours = read_colours(&inner.root, &inner.probe);
        if inner.drawn.get() != Some((config, colours)) {
            paint(inner, 0.0);
        }
    }

    fn paint(inner: &Inner, phase: f64) {
        let config = inner.config.get();
        let colours = read_colours(&inner.root, &inner.probe);
        inner.drawn.set(Some((config, colours)));
        resize(inner);
        draw(inner, phase, config, &colours);
    }

    /// Sizes the canvas to a quarter of the root's box, at least 1 pixel a side.
    fn resize(inner: &Inner) {
        let side = |px: i32| (f64::from(px) / 4.0).round().max(1.0) as u32;
        let width = side(inner.root.client_width());
        let height = side(inner.root.client_height());
        if inner.canvas.width() != width {
            inner.canvas.set_width(width);
        }
        if inner.canvas.height() != height {
            inner.canvas.set_height(height);
        }
    }

    fn read_colours(root: &HtmlElement, probe: &CanvasRenderingContext2d) -> Colours {
        let style =
            web_sys::window().and_then(|window| window.get_computed_style(root).ok().flatten());
        TOKENS.map(|token| {
            probe.set_fill_style_str("#000");
            let value = style
                .as_ref()
                .and_then(|style| style.get_property_value(token).ok())
                .unwrap_or_default();
            let value = value.trim();
            probe.set_fill_style_str(if value.is_empty() { "#000" } else { value });
            probe.fill_rect(0.0, 0.0, 1.0, 1.0);
            match probe.get_image_data(0.0, 0.0, 1.0, 1.0) {
                Ok(image) => match image.data().0.get(..3) {
                    Some(&[r, g, b]) => [f64::from(r), f64::from(g), f64::from(b)],
                    _ => [0.0; 3],
                },
                Err(_) => [0.0; 3],
            }
        })
    }

    fn rgba(colour: Rgb, alpha: f64) -> String {
        format!("rgba({}, {}, {}, {alpha})", colour[0], colour[1], colour[2])
    }

    fn draw(inner: &Inner, phase: f64, config: TideConfig, colours: &Colours) {
        let ctx = &inner.ctx;
        let w = f64::from(inner.canvas.width());
        let h = f64::from(inner.canvas.height());
        let paper = colours[0];
        let _ = ctx.set_global_composite_operation("source-over");
        ctx.set_global_alpha(1.0);
        ctx.set_fill_style_str(&rgba(paper, 1.0));
        ctx.fill_rect(0.0, 0.0, w, h);
        for spot in field_frame(phase) {
            let colour = colours[spot.slot];
            let (x, y, r) = (spot.x * w, spot.y * h, spot.radius * w);
            let Ok(gradient) = ctx.create_radial_gradient(x, y, 0.0, x, y, r) else {
                continue;
            };
            let _ = gradient.add_color_stop(0.0, &rgba(colour, config.strength));
            let _ = gradient.add_color_stop(1.0, &rgba(colour, 0.0));
            ctx.set_fill_style_canvas_gradient(&gradient);
            ctx.fill_rect(0.0, 0.0, w, h);
        }
        let (solid, reach) = fade_stops(config.fade);
        let band = ctx.create_linear_gradient(0.0, 0.0, 0.0, h);
        let _ = band.add_color_stop(0.0, &rgba(paper, config.fade));
        let _ = band.add_color_stop(solid as f32, &rgba(paper, config.fade));
        let _ = band.add_color_stop(reach as f32, &rgba(paper, 0.0));
        let _ = band.add_color_stop(1.0, &rgba(paper, 0.0));
        ctx.set_fill_style_canvas_gradient(&band);
        ctx.fill_rect(0.0, 0.0, w, h);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
mod web {
    use super::TideConfig;

    /// No browser means no canvas, so the field is never mounted and the paper colour and the
    /// children are all that render.
    pub(in crate::motion::tidal_wash_backdrop) struct Backdrop;

    impl Backdrop {
        pub(in crate::motion::tidal_wash_backdrop) fn mount(
            _root_id: &str,
            _config: TideConfig,
        ) -> Option<Self> {
            None
        }

        pub(in crate::motion::tidal_wash_backdrop) fn configure(&self, _config: TideConfig) {}

        pub(in crate::motion::tidal_wash_backdrop) fn refresh(&self) {}
    }
}

type Slot = Rc<RefCell<Option<web::Backdrop>>>;

#[component]
pub fn TidalWashBackdrop(
    children: Element,
    #[props(default)] palette: Option<TidePalette>,
    #[props(default = LOOP_SECONDS)] cycle_seconds: f64,
    #[props(default = 1.0)] fade: f64,
    #[props(default = 0.75)] strength: f64,
    #[props(default, into)] class: String,
    #[props(default, into)] style: String,
) -> Element {
    let id = use_hook(|| format!("kit-tide-{}", next_id()));
    let slot: Slot = use_hook(|| Rc::new(RefCell::new(None)));
    let cycle = loop_seconds(cycle_seconds);
    let fade = unit(fade);
    let strength = unit(strength);
    let config = TideConfig {
        cycle,
        fade,
        strength,
    };
    let style = join_style(&palette_style(palette.as_ref()), &style);
    let class = class_list("kit-tide", &class);

    let effect_slot = slot.clone();
    use_effect(use_reactive(
        (&cycle, &fade, &strength),
        move |(cycle, fade, strength)| {
            if let Some(backdrop) = effect_slot.borrow().as_ref() {
                backdrop.configure(TideConfig {
                    cycle,
                    fade,
                    strength,
                });
            }
        },
    ));

    let mount_slot = slot.clone();
    let drop_slot = slot.clone();
    let mount_id = id.clone();
    use_drop(move || {
        drop_slot.borrow_mut().take();
    });

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        div { id: "{id}", class, style: "{style}",
            "data-cycle": "{cycle}",
            "data-fade": "{fade}",
            "data-strength": "{strength}",
            onmounted: move |_| {
                if let Some(backdrop) = web::Backdrop::mount(&mount_id, config) {
                    *mount_slot.borrow_mut() = Some(backdrop);
                }
                let resize_slot = mount_slot.clone();
                let resize_id = mount_id.clone();
                spawn(async move {
                    each_resize(&resize_id, move || {
                        if let Some(backdrop) = resize_slot.borrow().as_ref() {
                            backdrop.refresh();
                        }
                    })
                    .await;
                });
            },
            div { class: "kit-tide__backdrop", "aria-hidden": "true",
                canvas { class: "kit-tide__canvas", "aria-hidden": "true" }
            }
            div { class: "kit-tide__content", {children} }
        }
    }
}
