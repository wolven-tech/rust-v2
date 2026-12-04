//! Folded colour backdrop: a full-bleed, slowly living colour field behind a block of content.
//! Soft bands are drawn on a small canvas and scaled up, so the softness follows the width of the
//! root. Content sits above the field and is read normally; the field is hidden from assistive
//! technology.
//!
//! Design choice: the field is drawn on a 2D canvas with a fixed 48-column grid, through web-sys
//! rather than `document::eval`, so it runs under a strict content security policy. The grid is
//! the reason the bands look the same at every width.
//! Design choice: the five roles are CSS colour expressions written to `--kit-fold-day-*` and
//! `--kit-fold-night-*` on the root. The loop reads the resolved colours every frame, so a theme
//! switch recolours without restarting the loop.
//! Design choice: `intensity` is the opacity of the art layer over the paper; `fade` is a paper
//! overlay over the top three quarters of the root.
//! Design choice: the regulator keeps two correction tables over the loop phase (left/right balance
//! and total coverage). The centre and band size stay a function of the phase, so each loop closes
//! exactly where it began.
//! Design choice: without a 2D context the CSS gradient of the same roles stays on screen; the
//! field sets `data-live` once the canvas draws.
//!
//! Browser checks: colour spreads across both halves over a loop; the loop closes without a jump;
//! scrolling the root out of view stops the drawing and scrolling back resumes it; reduced motion
//! and a zero speed hold one frame; a theme switch recolours without a restart; a resize keeps the
//! phase; unmount stops the loop; phone width fills the block with no sideways scroll; the content
//! takes clicks and focus above the field.
//!
//! Not implemented: a dark variant derived from a literal `palette` when `dark_palette` is omitted
//! (the rv2 dark registers are used instead); a check for empty corners beyond left/right balance.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, next_id};

const CSS: Asset = asset!("/assets/folded-colour-backdrop.css");

/// Seconds for one loop when `speed` is not given.
pub const DEFAULT_SPEED_SECONDS: f64 = 40.0;

/// Five colour roles, in order: paper, light, mid, deep, accent. Each value is a CSS colour
/// expression. A value that could break the style attribute is replaced by the rv2 default for
/// that role.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldedPalette {
    pub paper: String,
    pub light: String,
    pub mid: String,
    pub deep: String,
    pub accent: String,
}

impl FoldedPalette {
    pub fn new(
        paper: impl Into<String>,
        light: impl Into<String>,
        mid: impl Into<String>,
        deep: impl Into<String>,
        accent: impl Into<String>,
    ) -> Self {
        Self {
            paper: paper.into(),
            light: light.into(),
            mid: mid.into(),
            deep: deep.into(),
            accent: accent.into(),
        }
    }

    /// The rv2 light registers: the surface, three tints of identity 1 and 5, and identity 4.
    pub fn rv2_light() -> Self {
        Self::new(
            "var(--kit-surface)",
            "color-mix(in srgb, var(--kit-id-1) 22%, var(--kit-surface))",
            "color-mix(in srgb, var(--kit-id-1) 55%, var(--kit-surface))",
            "var(--kit-id-5)",
            "color-mix(in srgb, var(--kit-id-4) 55%, var(--kit-surface))",
        )
    }

    /// The rv2 dark registers: the ground with darker mixes of the same identities.
    pub fn rv2_dark() -> Self {
        Self::new(
            "var(--kit-ground)",
            "color-mix(in srgb, var(--kit-id-2) 30%, var(--kit-ground))",
            "color-mix(in srgb, var(--kit-id-1) 22%, var(--kit-ground))",
            "color-mix(in srgb, var(--kit-id-5) 18%, var(--kit-ground))",
            "color-mix(in srgb, var(--kit-id-3) 60%, var(--kit-ground))",
        )
    }
}

impl Default for FoldedPalette {
    fn default() -> Self {
        Self::rv2_light()
    }
}

/// `value` when it is a plain CSS colour expression, `fallback` otherwise. Rejects anything that
/// could end a declaration or open a rule, so caller input cannot break the style attribute.
pub fn css_colour(value: &str, fallback: &str) -> String {
    let value = value.trim();
    let breaks_out = value.chars().any(|c| {
        matches!(
            c,
            ';' | '{' | '}' | '<' | '>' | '"' | '\'' | '\\' | '\n' | '\r'
        )
    });
    if value.is_empty() || breaks_out || value.contains("/*") {
        fallback.to_string()
    } else {
        value.to_string()
    }
}

/// `--kit-fold-{theme}-{role}` declarations for one palette; a role that fails `css_colour`
/// takes the same role from `fallback`.
pub fn palette_declarations(
    theme: &str,
    palette: &FoldedPalette,
    fallback: &FoldedPalette,
) -> String {
    let roles = [
        ("paper", &palette.paper, &fallback.paper),
        ("light", &palette.light, &fallback.light),
        ("mid", &palette.mid, &fallback.mid),
        ("deep", &palette.deep, &fallback.deep),
        ("accent", &palette.accent, &fallback.accent),
    ];
    roles
        .iter()
        .map(|(role, value, fallback)| {
            format!(
                "--kit-fold-{theme}-{role}: {};",
                css_colour(value, fallback)
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// `value` limited to `0..=1`; NaN takes `default`.
pub fn unit_interval(value: f64, default: f64) -> f64 {
    if value.is_nan() {
        default
    } else {
        value.clamp(0.0, 1.0)
    }
}

/// Seconds for one loop, or `None` for a still field: zero, negative or not a number.
pub fn loop_seconds(speed: f64) -> Option<f64> {
    (speed.is_finite() && speed > 0.0).then_some(speed)
}

/// The `data-loop` value the loop reads each frame: seconds, or `0` for a still field.
pub fn loop_attribute(speed: f64) -> String {
    match loop_seconds(speed) {
        Some(seconds) => seconds.to_string(),
        None => "0".to_string(),
    }
}

/// Whether the field moves. Reduced motion is read from the media query each frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoldedMotion {
    Live,
    Still,
}

impl FoldedMotion {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Still => "still",
        }
    }
}

/// `Still` when the loop has no length.
pub fn motion_for(speed: f64) -> FoldedMotion {
    match loop_seconds(speed) {
        Some(_) => FoldedMotion::Live,
        None => FoldedMotion::Still,
    }
}

/// The root's inline style: fade, intensity and both theme palettes, then the caller's style.
/// Without `dark` the dark theme uses the rv2 dark registers.
pub fn root_style(
    palette: &FoldedPalette,
    dark: Option<&FoldedPalette>,
    fade: f64,
    intensity: f64,
    extra: &str,
) -> String {
    let night = dark.cloned().unwrap_or_else(FoldedPalette::rv2_dark);
    let mut style = format!(
        "--kit-fold-fade: {}; --kit-fold-intensity: {}; {} {}",
        unit_interval(fade, 1.0),
        unit_interval(intensity, 0.75),
        palette_declarations("day", palette, &FoldedPalette::rv2_light()),
        palette_declarations("night", &night, &FoldedPalette::rv2_dark()),
    );
    let extra = extra.trim();
    if !extra.is_empty() {
        style.push(' ');
        style.push_str(extra);
    }
    style
}

#[cfg(target_arch = "wasm32")]
use self::web::Field;

/// A mounted field. Dropping it stops the loop and disconnects its observers.
#[cfg(not(target_arch = "wasm32"))]
type Field = ();

#[cfg(target_arch = "wasm32")]
fn mount_field(root_id: &str) -> Option<Field> {
    Field::mount(root_id)
}

/// No browser means no canvas, so only the paper colour and the children render.
#[cfg(not(target_arch = "wasm32"))]
fn mount_field(_root_id: &str) -> Option<Field> {
    None
}

#[cfg(target_arch = "wasm32")]
mod web {
    use std::cell::RefCell;
    use std::rc::Rc;

    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::{
        CanvasRenderingContext2d, HtmlCanvasElement, HtmlElement, IntersectionObserver,
        IntersectionObserverEntry, MediaQueryList, ResizeObserver,
    };

    const REDUCED_MOTION: &str = "(prefers-reduced-motion: reduce)";
    const ROLES: [&str; 5] = ["paper", "light", "mid", "deep", "accent"];
    const COLS: u32 = 48;
    const TABLE: usize = 32;
    const TAU: f64 = std::f64::consts::TAU;
    const TARGET_COVER: f64 = 0.55;
    const GAIN: f64 = 0.02;
    const SHIFT_LIMIT: f64 = 0.12;
    const GROW_LIMIT: f64 = 0.35;
    const ACCENT_PHASE: f64 = 3.3;
    const ACCENT_REACH: f64 = 0.16;

    struct Band {
        role: usize,
        phase: f64,
        rx: f64,
        ry: f64,
        spin: f64,
    }

    const BANDS: [Band; 4] = [
        Band {
            role: 3,
            phase: 0.0,
            rx: 0.6,
            ry: 0.26,
            spin: 0.0,
        },
        Band {
            role: 2,
            phase: 2.2,
            rx: 0.5,
            ry: 0.22,
            spin: 1.1,
        },
        Band {
            role: 1,
            phase: 4.4,
            rx: 0.66,
            ry: 0.2,
            spin: 2.3,
        },
        Band {
            role: 2,
            phase: 5.6,
            rx: 0.36,
            ry: 0.16,
            spin: 3.4,
        },
    ];

    /// RGBA with the alpha channel unscaled, as `parse_colour` returns it.
    type Colour = [f64; 4];

    #[derive(Default)]
    struct State {
        phase: f64,
        cols: u32,
        rows: u32,
        key: Option<Vec<Colour>>,
        dirty: bool,
        /// Frame timestamp in ms; `0` means no frame has run yet.
        last: f64,
        raf: Option<i32>,
        visible: bool,
    }

    #[derive(Default)]
    struct Watches {
        intersection: Option<(IntersectionObserver, Closure<dyn FnMut(js_sys::Array)>)>,
        resize: Option<(ResizeObserver, Closure<dyn FnMut(js_sys::Array)>)>,
        motion: Option<Closure<dyn FnMut()>>,
    }

    struct Inner {
        root: HtmlElement,
        canvas: HtmlCanvasElement,
        probe: HtmlElement,
        ctx: CanvasRenderingContext2d,
        reduced: MediaQueryList,
        shift: RefCell<[f64; TABLE]>,
        grow: RefCell<[f64; TABLE]>,
        state: RefCell<State>,
        watches: RefCell<Watches>,
        frame: RefCell<Option<Closure<dyn FnMut(f64)>>>,
    }

    pub(super) struct Field {
        inner: Rc<Inner>,
    }

    impl Field {
        pub(super) fn mount(root_id: &str) -> Option<Self> {
            let window = web_sys::window()?;
            let root = window
                .document()?
                .get_element_by_id(root_id)?
                .dyn_into::<HtmlElement>()
                .ok()?;
            let canvas = root
                .query_selector(".kit-fold__field")
                .ok()??
                .dyn_into::<HtmlCanvasElement>()
                .ok()?;
            let probe = root
                .query_selector(".kit-fold__probe")
                .ok()??
                .dyn_into::<HtmlElement>()
                .ok()?;
            let options: JsValue = js_sys::Object::new().into();
            js_sys::Reflect::set(
                &options,
                &JsValue::from_str("willReadFrequently"),
                &JsValue::TRUE,
            )
            .ok()?;
            let ctx = canvas
                .get_context_with_context_options("2d", &options)
                .ok()??
                .dyn_into::<CanvasRenderingContext2d>()
                .ok()?;
            let reduced = window.match_media(REDUCED_MOTION).ok()??;
            let inner = Rc::new(Inner {
                root,
                canvas,
                probe,
                ctx,
                reduced,
                shift: RefCell::new([0.0; TABLE]),
                grow: RefCell::new([0.0; TABLE]),
                state: RefCell::new(State {
                    dirty: true,
                    ..State::default()
                }),
                watches: RefCell::new(Watches::default()),
                frame: RefCell::new(None),
            });
            let owner = Rc::downgrade(&inner);
            *inner.frame.borrow_mut() = Some(Closure::<dyn FnMut(f64)>::new(move |now: f64| {
                if let Some(inner) = owner.upgrade() {
                    frame(&inner, now);
                }
            }));
            listen_motion(&inner);
            listen_resize(&inner);
            let watching = has_intersection_observer() && watch_visibility(&inner);
            if !watching {
                inner.state.borrow_mut().visible = true;
                request(&inner);
            }
            Some(Self { inner })
        }
    }

    impl Drop for Field {
        fn drop(&mut self) {
            teardown(&self.inner);
            self.inner.frame.borrow_mut().take();
        }
    }

    fn has_intersection_observer() -> bool {
        let global = JsValue::from(js_sys::global());
        js_sys::Reflect::get(&global, &JsValue::from_str("IntersectionObserver"))
            .is_ok_and(|value| !value.is_undefined())
    }

    fn listen_motion(inner: &Rc<Inner>) {
        let owner = Rc::downgrade(inner);
        let callback = Closure::<dyn FnMut()>::new(move || {
            if let Some(inner) = owner.upgrade() {
                inner.state.borrow_mut().dirty = true;
            }
        });
        let _ = inner
            .reduced
            .add_event_listener_with_callback("change", callback.as_ref().unchecked_ref());
        inner.watches.borrow_mut().motion = Some(callback);
    }

    fn listen_resize(inner: &Rc<Inner>) {
        let owner = Rc::downgrade(inner);
        let callback = Closure::<dyn FnMut(js_sys::Array)>::new(move |_entries: js_sys::Array| {
            if let Some(inner) = owner.upgrade() {
                inner.state.borrow_mut().dirty = true;
            }
        });
        let Ok(observer) = ResizeObserver::new(callback.as_ref().unchecked_ref()) else {
            return;
        };
        observer.observe(&inner.root);
        inner.watches.borrow_mut().resize = Some((observer, callback));
    }

    /// `false` when no observer could be created; the caller then draws without one.
    fn watch_visibility(inner: &Rc<Inner>) -> bool {
        let owner = Rc::downgrade(inner);
        let callback = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            let Some(inner) = owner.upgrade() else {
                return;
            };
            if !is_connected(&inner.root) {
                teardown(&inner);
                return;
            }
            let Some(entry) = entries.get(0).dyn_into::<IntersectionObserverEntry>().ok() else {
                return;
            };
            let visible = entry.is_intersecting();
            let idle = {
                let mut state = inner.state.borrow_mut();
                state.visible = visible;
                state.raf.is_none()
            };
            if visible && idle {
                request(&inner);
            }
        });
        let Ok(observer) = IntersectionObserver::new(callback.as_ref().unchecked_ref()) else {
            return false;
        };
        observer.observe(&inner.root);
        inner.watches.borrow_mut().intersection = Some((observer, callback));
        true
    }

    /// Stops the loop and disconnects the observers. Closures stay owned by `Watches`: this can
    /// run inside one of them, so dropping it here would free a closure while it executes.
    fn teardown(inner: &Inner) {
        let raf = {
            let mut state = inner.state.borrow_mut();
            state.visible = false;
            state.raf.take()
        };
        if let (Some(id), Some(window)) = (raf, web_sys::window()) {
            let _ = window.cancel_animation_frame(id);
        }
        let watches = inner.watches.borrow();
        if let Some((observer, _)) = &watches.intersection {
            observer.disconnect();
        }
        if let Some((observer, _)) = &watches.resize {
            observer.disconnect();
        }
        if let Some(callback) = &watches.motion {
            let _ = inner
                .reduced
                .remove_event_listener_with_callback("change", callback.as_ref().unchecked_ref());
        }
    }

    fn is_connected(root: &HtmlElement) -> bool {
        let target: &JsValue = root.as_ref();
        js_sys::Reflect::get(target, &JsValue::from_str("isConnected"))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
    }

    fn request(inner: &Inner) {
        let frame = inner.frame.borrow();
        let (Some(callback), Some(window)) = (frame.as_ref(), web_sys::window()) else {
            return;
        };
        let id = window
            .request_animation_frame(callback.as_ref().unchecked_ref())
            .ok();
        inner.state.borrow_mut().raf = id;
    }

    fn frame(inner: &Inner, now: f64) {
        inner.state.borrow_mut().raf = None;
        if !is_connected(&inner.root) {
            teardown(inner);
            return;
        }
        if !inner.state.borrow().visible {
            return;
        }
        let period = if inner.reduced.matches() {
            0.0
        } else {
            seconds(&inner.root)
        };
        let _ = inner
            .root
            .set_attribute("data-motion", if period > 0.0 { "live" } else { "still" });
        let gap = (if period > 0.0 {
            1000.0 / 30.0
        } else {
            1000.0 / 4.0
        }) * 0.9;
        let last = inner.state.borrow().last;
        if last != 0.0 && now - last < gap {
            request(inner);
            return;
        }
        let dt = if last != 0.0 {
            ((now - last) / 1000.0).min(0.25)
        } else {
            0.0
        };
        inner.state.borrow_mut().last = now;
        if !resize(inner) {
            request(inner);
            return;
        }
        let colours = read_colours(inner);
        let phase = {
            let mut state = inner.state.borrow_mut();
            if period > 0.0 {
                state.phase = wrap(state.phase + dt / period);
            }
            state.phase
        };
        let (dirty, changed) = {
            let state = inner.state.borrow();
            (state.dirty, state.key.as_ref() != Some(&colours))
        };
        if period > 0.0 || dirty || changed {
            draw(inner, phase, &colours);
            {
                let mut state = inner.state.borrow_mut();
                state.key = Some(colours);
                state.dirty = false;
            }
            if period > 0.0
                && let Some((skew, cover)) = measure(inner)
            {
                learn(inner, phase, skew, cover);
            }
        }
        let _ = inner.root.set_attribute("data-live", "true");
        request(inner);
    }

    /// Sizes the canvas grid to the root's box. `false` while the root has no size.
    fn resize(inner: &Inner) -> bool {
        let width = f64::from(inner.root.client_width());
        let height = f64::from(inner.root.client_height());
        if width == 0.0 || height == 0.0 {
            return false;
        }
        let rows = (f64::from(COLS) * height / width).round().clamp(8.0, 160.0) as u32;
        let mut state = inner.state.borrow_mut();
        if COLS != state.cols || rows != state.rows {
            inner.canvas.set_width(COLS);
            inner.canvas.set_height(rows);
            state.cols = COLS;
            state.rows = rows;
            state.dirty = true;
        }
        true
    }

    fn seconds(root: &HtmlElement) -> f64 {
        root.get_attribute("data-loop")
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value > 0.0)
            .unwrap_or(0.0)
    }

    fn read_colours(inner: &Inner) -> Vec<Colour> {
        ROLES
            .iter()
            .map(|role| {
                let _ = inner
                    .probe
                    .style()
                    .set_property("color", &format!("var(--kit-fold-{role})"));
                computed_colour(&inner.probe)
            })
            .collect()
    }

    fn computed_colour(probe: &HtmlElement) -> Colour {
        let text = web_sys::window()
            .and_then(|window| window.get_computed_style(probe).ok().flatten())
            .and_then(|style| style.get_property_value("color").ok())
            .unwrap_or_default();
        parse_colour(&text)
    }

    /// The first four numbers of a computed colour. `color(...)` carries 0..1 channels, which
    /// scale to 0..255 here; the alpha channel never scales.
    fn parse_colour(text: &str) -> Colour {
        let found = numbers(text);
        let scale = if text.starts_with("color(") {
            255.0
        } else {
            1.0
        };
        let at = |i: usize| found.get(i).copied().unwrap_or(0.0);
        [
            at(0) * scale,
            at(1) * scale,
            at(2) * scale,
            found.get(3).copied().unwrap_or(1.0),
        ]
    }

    /// The matches of `[-+]?\d*\.?\d+` in `text`, in order.
    fn numbers(text: &str) -> Vec<f64> {
        let bytes = text.as_bytes();
        let digits_from = |mut i: usize| {
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            i
        };
        let mut found = Vec::new();
        let mut i = 0;
        while i < bytes.len() {
            let start = i;
            let sign_end = if matches!(bytes[i], b'+' | b'-') {
                i + 1
            } else {
                i
            };
            let int_end = digits_from(sign_end);
            let mut end = int_end;
            let mut has_digit = int_end > sign_end;
            if int_end < bytes.len() && bytes[int_end] == b'.' {
                let frac_end = digits_from(int_end + 1);
                if frac_end > int_end + 1 {
                    end = frac_end;
                    has_digit = true;
                }
            }
            if has_digit {
                found.push(text[start..end].parse::<f64>().unwrap_or(0.0));
                i = end;
            } else {
                i = start + 1;
            }
        }
        found
    }

    fn wrap(p: f64) -> f64 {
        ((p % 1.0) + 1.0) % 1.0
    }

    fn sample(table: &[f64; TABLE], p: f64) -> f64 {
        let at = wrap(p) * TABLE as f64;
        let floor = at.floor();
        let i = floor as usize % TABLE;
        let f = at - floor;
        table[i] * (1.0 - f) + table[(i + 1) % TABLE] * f
    }

    fn bin_of(p: f64) -> usize {
        (wrap(p) * TABLE as f64).floor() as usize % TABLE
    }

    fn draw(inner: &Inner, phase: f64, colours: &[Colour]) {
        let (cols, rows) = {
            let state = inner.state.borrow();
            (f64::from(state.cols), f64::from(state.rows))
        };
        let offset = sample(&inner.shift.borrow(), phase);
        let scale = 1.0 + sample(&inner.grow.borrow(), phase);
        let turn = TAU * phase;
        let ctx = &inner.ctx;
        let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        ctx.clear_rect(0.0, 0.0, cols, rows);
        for band in &BANDS {
            let a = turn + band.phase;
            let at = (
                (0.5 + offset + 0.2 * a.cos()) * cols,
                (0.5 + 0.16 * a.sin()) * rows,
            );
            let radii = (band.rx * cols * scale, band.ry * cols * scale);
            paint(ctx, colours[band.role], at, radii, turn + band.spin, 0.9);
        }
        let b = turn + ACCENT_PHASE;
        let reach = ACCENT_REACH * cols * scale;
        let at = (
            (0.5 + offset + 0.12 * b.cos()) * cols,
            (0.5 + 0.1 * b.sin()) * rows,
        );
        paint(ctx, colours[4], at, (reach, reach), turn * 2.0, 0.85);
    }

    fn paint(
        ctx: &CanvasRenderingContext2d,
        colour: Colour,
        at: (f64, f64),
        radii: (f64, f64),
        angle: f64,
        alpha: f64,
    ) {
        let [r, g, b, _] = colour;
        let Ok(fill) = ctx.create_radial_gradient(0.0, 0.0, 0.0, 0.0, 0.0, 1.0) else {
            return;
        };
        let _ = fill.add_color_stop(0.0, &format!("rgba({r},{g},{b},{alpha})"));
        let _ = fill.add_color_stop(0.5, &format!("rgba({r},{g},{b},{})", alpha * 0.55));
        let _ = fill.add_color_stop(1.0, &format!("rgba({r},{g},{b},0)"));
        ctx.save();
        let _ = ctx.translate(at.0, at.1);
        let _ = ctx.rotate(angle);
        let _ = ctx.scale(radii.0, radii.1);
        ctx.set_fill_style_canvas_gradient(&fill);
        ctx.fill_rect(-1.5, -1.5, 3.0, 3.0);
        ctx.restore();
    }

    /// Left/right skew and mean alpha coverage of the drawn frame, `None` when the pixels cannot
    /// be read.
    fn measure(inner: &Inner) -> Option<(f64, f64)> {
        let (cols, rows) = {
            let state = inner.state.borrow();
            (state.cols as usize, state.rows as usize)
        };
        let image = inner
            .ctx
            .get_image_data(0.0, 0.0, cols as f64, rows as f64)
            .ok()?;
        let data = image.data().0;
        let (mut left, mut right, mut total) = (0.0, 0.0, 0.0);
        for y in 0..rows {
            for x in 0..cols {
                let alpha = f64::from(data[(y * cols + x) * 4 + 3]);
                total += alpha;
                if x * 2 < cols {
                    left += alpha;
                } else {
                    right += alpha;
                }
            }
        }
        let balance = left + right;
        let skew = (left - right) / if balance == 0.0 { 1.0 } else { balance };
        let cover = total / (cols * rows * 255) as f64;
        Some((skew, cover))
    }

    fn learn(inner: &Inner, phase: f64, skew: f64, cover: f64) {
        let i = bin_of(phase);
        let mut shift = inner.shift.borrow_mut();
        shift[i] = (shift[i] + GAIN * skew).clamp(-SHIFT_LIMIT, SHIFT_LIMIT);
        let mut grow = inner.grow.borrow_mut();
        grow[i] = (grow[i] + GAIN * (TARGET_COVER - cover)).clamp(-GROW_LIMIT, GROW_LIMIT);
    }
}

/// Draws the field and keeps it alive. The loop is driven by the browser's frame callback and
/// stops while the root is out of view or has left the document.
#[component]
pub fn FoldedColourBackdrop(
    children: Element,
    #[props(default)] palette: FoldedPalette,
    #[props(default)] dark_palette: Option<FoldedPalette>,
    #[props(default = DEFAULT_SPEED_SECONDS)] speed: f64,
    #[props(default = 1.0)] fade: f64,
    #[props(default = 0.75)] intensity: f64,
    #[props(default)] class_name: String,
    #[props(default)] style: String,
) -> Element {
    let id = use_hook(|| format!("kit-fold-{}", next_id()));
    let field = use_hook(|| Rc::new(RefCell::new(None::<Field>)));

    let mounted = field.clone();
    let effect_id = id.clone();
    use_effect(move || {
        *mounted.borrow_mut() = mount_field(&effect_id);
    });
    use_drop(move || {
        field.borrow_mut().take();
    });

    let mode = motion_for(speed);
    let loop_attr = loop_attribute(speed);
    let style_attr = root_style(&palette, dark_palette.as_ref(), fade, intensity, &style);
    let class = class_list("kit-fold", &class_name);
    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        div { id: "{id}", class, style: "{style_attr}",
            "data-motion": mode.as_str(),
            "data-loop": "{loop_attr}",
            div { class: "kit-fold__art", "aria-hidden": "true",
                div { class: "kit-fold__still" }
                canvas { class: "kit-fold__field" }
            }
            div { class: "kit-fold__fade", "aria-hidden": "true" }
            span { class: "kit-fold__probe", "aria-hidden": "true" }
            div { class: "kit-fold__content", {children} }
        }
    }
}
