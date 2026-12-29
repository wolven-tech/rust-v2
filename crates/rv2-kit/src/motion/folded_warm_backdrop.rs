//! Folded warm backdrop: a low-contrast field of soft, folded colour bands behind a headline,
//! quote or call to action. It drifts on a closed loop, never settles into a pattern, and carries
//! no information.
//!
//! Design choice: the bands are drawn live into a 56-column canvas, and CSS scales and blurs that
//! grid. The cost follows the grid, not the container's pixel size, and the blur is in container
//! units, so wider containers show proportionally larger, softer bands.
//! Design choice: `phase` is a fraction of one loop and only advances while the field is on screen
//! and animated. Pausing, scrolling away and scrolling back hold the frame, and a change of `speed`
//! changes the pace without moving the field.
//! Design choice: the regulator measures mean coverage and the left/right balance over one loop and
//! corrects at the loop boundary. Each loop therefore repeats exactly, and colour stays spread.
//! Design choice: intensity is the canvas opacity and fade is a registered custom property, so both
//! ease in CSS with no per-frame work.
//! Design choice: a canvas cannot read `var()`, so each role is resolved to RGB through the browser.
//! Defaults use rv2 registers only; the warm hue is `--kit-warn` at low mix. Hosts pass their own
//! roles per theme.
//! Design choice: the canvas, observers and frame callback go through web-sys, not `document::eval`,
//! so a strict CSP without `'unsafe-eval'` still runs the field (see `internal.rs`).
//!
//! Not implemented: a runtime change of the reduced-motion preference is seen on the next frame
//! while visible; there is no `MediaQueryList` listener. A theme that changes a role's custom
//! property is picked up within `RESOLVE_EVERY_DRAWS` frames, not at once. The field draws only
//! where the browser accepts modern colour syntax in canvas `fillStyle`.
//!
//! Browser checks: the field animates and holds its frame when paused, off screen and under reduced
//! motion; scrolling back resumes without a jump; intensity 0 shows only paper and 1 shows full
//! colour; a colour change recolours without restarting the loop; a zero-height container shows
//! nothing; no horizontal overflow at phone width; the field takes no focus.

use std::cell::RefCell;
use std::f64::consts::{PI, TAU};
use std::rc::Rc;

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, each_resize, next_id};

const CSS: Asset = asset!("/assets/folded-warm-backdrop.css");

/// Loop length, in seconds, when `speed` is not set.
pub const DEFAULT_SPEED_S: f64 = 48.0;
/// `fade` when not set.
pub const DEFAULT_FADE: f64 = 0.35;
/// `intensity` when not set.
pub const DEFAULT_INTENSITY: f64 = 0.8;

/// Built-in CSS colour per role, in order: paper, light, mid, deep, accent.
pub const DEFAULT_ROLES: [&str; 5] = [
    "var(--kit-ground)",
    "color-mix(in srgb, var(--kit-warn) 28%, var(--kit-ground))",
    "color-mix(in srgb, var(--kit-warn) 52%, var(--kit-ground))",
    "color-mix(in srgb, var(--kit-id-4) 40%, var(--kit-ground))",
    "color-mix(in srgb, var(--kit-warn) 70%, var(--kit-accent))",
];

/// Drawn columns; rows follow the container's aspect ratio.
pub const COLUMNS: usize = 56;
pub const MIN_ROWS: f64 = 10.0;
pub const MAX_ROWS: f64 = 80.0;
/// Shortest interval between drawn frames: at most 20 a second.
pub const FRAME_MS: f64 = 50.0;
/// Longest step counted as visible time, so a stalled tab does not jump the field.
pub const MAX_STEP_MS: f64 = 100.0;
/// Time constant for colour roles easing to a new value.
pub const PALETTE_EASE_MS: f64 = 320.0;
/// Frames between re-reads of the colour roles, so a theme switch reaches the bands.
pub const RESOLVE_EVERY_DRAWS: u32 = 40;
/// Mean coverage the regulator steers toward.
pub const COVERAGE_TARGET: f64 = 0.42;
const SHIFT_LIMIT: f64 = 0.35;
const TILT_LIMIT: f64 = 0.3;
const FORBIDDEN_IN_CSS: &[char] = &[';', '{', '}', '<', '>', '"', '\'', '\\'];

/// An sRGB colour with channels in `0..=255`.
pub type Rgb = [f64; 3];

/// Colour roles of the field. A role that is unset, empty or not a plain CSS colour takes its
/// built-in value from [`DEFAULT_ROLES`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FoldedColors {
    pub paper: Option<String>,
    pub light: Option<String>,
    pub mid: Option<String>,
    pub deep: Option<String>,
    pub accent: Option<String>,
}

impl FoldedColors {
    /// CSS colour for each role, in order: paper, light, mid, deep, accent.
    pub fn roles_css(&self) -> Vec<String> {
        [
            &self.paper,
            &self.light,
            &self.mid,
            &self.deep,
            &self.accent,
        ]
        .into_iter()
        .zip(DEFAULT_ROLES)
        .map(|(given, default)| role_css(given.as_deref(), default))
        .collect()
    }
}

/// `given` when it is a plain CSS colour, otherwise `default`. A value that could close the inline
/// style it is written into is rejected.
pub fn role_css(given: Option<&str>, default: &str) -> String {
    match given.map(str::trim) {
        Some(css) if !css.is_empty() && !css.contains(FORBIDDEN_IN_CSS) => css.to_string(),
        _ => default.to_string(),
    }
}

/// Clamps to `0..=1`; NaN reads as 0.
pub fn clamp_unit(value: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

/// Stop of the fade gradient, in percent of the root height: 8 at `fade` 0, 80 at `fade` 1.
pub fn fade_stop_percent(fade: f64) -> f64 {
    8.0 + 72.0 * clamp_unit(fade)
}

/// True when the field must not move: `speed` is zero, negative or not a number.
pub fn is_still(speed_s: f64) -> bool {
    speed_s.is_nan() || speed_s <= 0.0
}

/// Phase after `dt_ms` of visible time, as a fraction of one loop in `0..1`, and the number of
/// loop boundaries crossed. A still field keeps its phase.
pub fn advance_phase(phase: f64, dt_ms: f64, speed_s: f64) -> (f64, u32) {
    if is_still(speed_s) || dt_ms.is_nan() || dt_ms <= 0.0 {
        return (phase, 0);
    }
    let raw = phase + dt_ms / (speed_s * 1000.0);
    let wraps = raw.floor();
    (raw - wraps, wraps as u32)
}

/// Grid of drawn columns and rows for a container, or `None` when it has no area.
pub fn grid_size(width: f64, height: f64) -> Option<(usize, usize)> {
    if !(width > 0.0 && height > 0.0) {
        return None;
    }
    let rows = (COLUMNS as f64 * height / width)
        .round()
        .clamp(MIN_ROWS, MAX_ROWS);
    Some((COLUMNS, rows as usize))
}

/// Offsets the regulator applies to the field's fold and its left/right balance.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Regulator {
    pub shift: f64,
    pub tilt: f64,
}

/// Coverage of one frame: `cover` is the mean over the grid, `balance` is right half minus left.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    pub cover: f64,
    pub balance: f64,
}

/// Coverage in `0..=1` and the colour position in `0..=3` across the four band colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub cover: f64,
    pub role: f64,
}

/// The field at a point `(u, v)` of the unit square, `v` growing downward, for `phase` in `0..1`.
/// Every term is periodic in `phase`, so phase 1 gives the frame of phase 0.
pub fn sample(u: f64, v: f64, phase: f64, reg: Regulator) -> Sample {
    let theta = TAU * phase;
    let centre = (0.5 + 0.12 * theta.cos(), 0.5 + 0.08 * theta.sin());
    let halo = (-((u - centre.0).powi(2) + (v - centre.1).powi(2)) * 5.0).exp();
    let wave = 0.9 * (TAU * 1.1 * u + theta).sin()
        + 0.6 * (TAU * 0.8 * v - theta + 1.3 * (theta + PI * u).cos()).sin()
        + 0.35 * (TAU * (1.7 * u + 0.6 * v) + 2.0 * theta).sin()
        + 0.25 * (TAU * (2.3 * v - 0.9 * u) - 3.0 * theta).sin();
    let folded_input = 0.5 + 0.8 * wave / 2.1 + reg.shift + reg.tilt * (u - 0.5);
    let fold = 1.0 - (2.0 * folded_input.rem_euclid(1.0) - 1.0).abs();
    let lift = 0.2 + 0.8 * v;
    Sample {
        cover: smoothstep(0.45, 0.85, fold) * lift * (0.7 + 0.3 * halo),
        role: 3.0 * smoothstep(0.45, 1.0, fold),
    }
}

fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    std::array::from_fn(|channel| a[channel] + (b[channel] - a[channel]) * t)
}

fn band_colour(bands: &[Rgb; 4], role: f64) -> Rgb {
    let role = role.clamp(0.0, 3.0);
    let index = (role.floor() as usize).min(2);
    mix(bands[index], bands[index + 1], role - index as f64)
}

fn to_byte(value: f64) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

/// RGBA bytes for one frame, top row first, and the frame's coverage statistics.
pub fn render(
    bands: &[Rgb; 4],
    phase: f64,
    reg: Regulator,
    cols: usize,
    rows: usize,
) -> (Vec<u8>, Stats) {
    let half = cols / 2;
    let mut pixels = Vec::with_capacity(cols * rows * 4);
    let (mut total, mut left, mut right) = (0.0, 0.0, 0.0);
    for row in 0..rows {
        let v = (row as f64 + 0.5) / rows as f64;
        for col in 0..cols {
            let u = (col as f64 + 0.5) / cols as f64;
            let s = sample(u, v, phase, reg);
            let cover = s.cover.clamp(0.0, 1.0);
            total += cover;
            if col < half {
                left += cover;
            } else {
                right += cover;
            }
            let [r, g, b] = band_colour(bands, s.role);
            pixels.extend_from_slice(&[to_byte(r), to_byte(g), to_byte(b), to_byte(cover * 255.0)]);
        }
    }
    let cells = (cols * rows).max(1) as f64;
    let left_cells = (half * rows).max(1) as f64;
    let right_cells = ((cols - half) * rows).max(1) as f64;
    let stats = Stats {
        cover: total / cells,
        balance: right / right_cells - left / left_cells,
    };
    (pixels, stats)
}

/// One correction step, from the statistics of the loop that just ended.
pub fn regulate(reg: Regulator, stats: Stats) -> Regulator {
    Regulator {
        shift: (reg.shift + 0.5 * (COVERAGE_TARGET - stats.cover)).clamp(-SHIFT_LIMIT, SHIFT_LIMIT),
        tilt: (reg.tilt - 0.4 * stats.balance).clamp(-TILT_LIMIT, TILT_LIMIT),
    }
}

/// Running sums of frame statistics over one loop.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Accumulator {
    cover: f64,
    balance: f64,
    frames: u32,
}

impl Accumulator {
    pub fn push(&mut self, stats: Stats) {
        self.cover += stats.cover;
        self.balance += stats.balance;
        self.frames += 1;
    }

    /// Mean over the frames pushed so far, or `None` when there are none.
    pub fn mean(&self) -> Option<Stats> {
        (self.frames > 0).then(|| {
            let n = f64::from(self.frames);
            Stats {
                cover: self.cover / n,
                balance: self.balance / n,
            }
        })
    }
}

/// Moves each colour role toward its target over `dt_ms`.
pub fn ease_palette(shown: [Rgb; 5], target: [Rgb; 5], dt_ms: f64) -> [Rgb; 5] {
    let k = 1.0 - (-dt_ms.max(0.0) / PALETTE_EASE_MS).exp();
    std::array::from_fn(|role| mix(shown[role], target[role], k))
}

/// Reads a colour as a canvas serialises it: `#rrggbb`, or `rgb(...)` / `rgba(...)`.
pub fn parse_serialised(text: &str) -> Option<Rgb> {
    let text = text.trim();
    if let Some(hex) = text.strip_prefix('#') {
        if hex.len() != 6 || !hex.is_ascii() {
            return None;
        }
        let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok().map(f64::from);
        return Some([channel(0)?, channel(2)?, channel(4)?]);
    }
    let body = text
        .strip_prefix("rgba(")
        .or_else(|| text.strip_prefix("rgb("))?
        .strip_suffix(')')?;
    let mut channels = body
        .split(',')
        .take(3)
        .map(|part| part.trim().parse::<f64>().ok());
    Some([channels.next()??, channels.next()??, channels.next()??])
}

/// The field's state between frames: where it is in its loop, the regulator, the palette on
/// screen, and the statistics gathered over the current loop.
#[derive(Clone, Debug)]
pub struct Sim {
    pub phase: f64,
    pub reg: Regulator,
    pub shown: [Rgb; 5],
    pub acc: Accumulator,
}

impl Sim {
    pub fn new(palette: [Rgb; 5]) -> Self {
        Self {
            phase: 0.0,
            reg: Regulator::default(),
            shown: palette,
            acc: Accumulator::default(),
        }
    }

    /// Moves the field by `dt_ms` of visible time and eases the palette toward `target`. A loop
    /// boundary applies the regulator once, from the loop that just ended.
    pub fn advance(&mut self, dt_ms: f64, speed_s: f64, target: &[Rgb; 5]) {
        let (phase, wraps) = advance_phase(self.phase, dt_ms, speed_s);
        self.phase = phase;
        if wraps > 0 {
            if let Some(mean) = self.acc.mean() {
                self.reg = regulate(self.reg, mean);
            }
            self.acc = Accumulator::default();
        }
        self.shown = ease_palette(self.shown, *target, dt_ms);
    }

    /// RGBA bytes for the current frame. Only `moving` frames count toward the loop's statistics.
    pub fn paint(&mut self, cols: usize, rows: usize, moving: bool) -> Vec<u8> {
        let bands: [Rgb; 4] = std::array::from_fn(|index| self.shown[index + 1]);
        let (pixels, stats) = render(&bands, self.phase, self.reg, cols, rows);
        if moving {
            self.acc.push(stats);
        }
        pixels
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use std::cell::{Cell, RefCell};
    use std::rc::{Rc, Weak};

    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::{Clamped, JsCast};
    use web_sys::{
        CanvasRenderingContext2d, HtmlCanvasElement, HtmlElement, ImageData, IntersectionObserver,
        IntersectionObserverEntry, MediaQueryList,
    };

    use super::{
        FRAME_MS, MAX_STEP_MS, RESOLVE_EVERY_DRAWS, Rgb, Sim, grid_size, is_still, parse_serialised,
    };

    const REDUCED_MOTION: &str = "(prefers-reduced-motion: reduce)";
    const SENTINEL: &str = "rgba(1, 2, 3, 0.5)";

    pub(in crate::motion::folded_warm_backdrop) struct Backdrop {
        inner: Rc<Inner>,
    }

    struct Inner {
        root: HtmlElement,
        canvas: HtmlCanvasElement,
        ctx: CanvasRenderingContext2d,
        reduced: Option<MediaQueryList>,
        sim: RefCell<Sim>,
        roles: RefCell<Vec<String>>,
        target: RefCell<[Rgb; 5]>,
        ready: Cell<bool>,
        speed: Cell<f64>,
        visible: Cell<bool>,
        alive: Cell<bool>,
        running: Cell<bool>,
        dirty: Cell<bool>,
        draws: Cell<u32>,
        last_ts: Cell<Option<f64>>,
        pending_ms: Cell<f64>,
        frame_id: Cell<Option<i32>>,
        frame: RefCell<Option<Closure<dyn FnMut(f64)>>>,
        watch: RefCell<Option<(IntersectionObserver, Closure<dyn FnMut(js_sys::Array)>)>>,
    }

    impl Backdrop {
        pub(in crate::motion::folded_warm_backdrop) fn mount(
            root_id: &str,
            roles: &[String],
            speed: f64,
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
                .ok()??
                .dyn_into::<CanvasRenderingContext2d>()
                .ok()?;
            let reduced = window.match_media(REDUCED_MOTION).ok()?;
            let inner = Rc::new_cyclic(|weak: &Weak<Inner>| {
                let frame_owner = weak.clone();
                Inner {
                    root,
                    canvas,
                    ctx,
                    reduced,
                    sim: RefCell::new(Sim::new([[0.0; 3]; 5])),
                    roles: RefCell::new(roles.to_vec()),
                    target: RefCell::new([[0.0; 3]; 5]),
                    ready: Cell::new(false),
                    speed: Cell::new(speed),
                    visible: Cell::new(true),
                    alive: Cell::new(true),
                    running: Cell::new(false),
                    dirty: Cell::new(true),
                    draws: Cell::new(0),
                    last_ts: Cell::new(None),
                    pending_ms: Cell::new(0.0),
                    frame_id: Cell::new(None),
                    frame: RefCell::new(Some(Closure::<dyn FnMut(f64)>::new(move |ts: f64| {
                        if let Some(inner) = frame_owner.upgrade() {
                            tick(&inner, ts);
                        }
                    }))),
                    watch: RefCell::new(None),
                }
            });
            let backdrop = Backdrop { inner };
            backdrop.inner.resolve();
            watch(&backdrop.inner);
            start(&backdrop.inner);
            Some(backdrop)
        }

        pub(in crate::motion::folded_warm_backdrop) fn configure(
            &self,
            roles: &[String],
            speed: f64,
        ) {
            *self.inner.roles.borrow_mut() = roles.to_vec();
            self.inner.speed.set(speed);
            self.inner.dirty.set(true);
            self.inner.resolve();
            start(&self.inner);
        }

        /// Sizes the canvas grid to the root's box; called when the root changes size.
        pub(in crate::motion::folded_warm_backdrop) fn fit(&self) {
            let width = f64::from(self.inner.root.client_width());
            let height = f64::from(self.inner.root.client_height());
            let (cols, rows) = grid_size(width, height).unwrap_or((0, 0));
            self.inner.canvas.set_width(cols as u32);
            self.inner.canvas.set_height(rows as u32);
            self.inner.dirty.set(true);
            start(&self.inner);
        }
    }

    impl Inner {
        fn resolve(&self) {
            let roles = self.roles.borrow().clone();
            let resolved: Option<Vec<Rgb>> = roles
                .iter()
                .map(|css| resolve_rgb(&self.canvas, &self.ctx, css))
                .collect();
            let Some(palette) = resolved.and_then(|v| <[Rgb; 5]>::try_from(v).ok()) else {
                return;
            };
            if !self.ready.replace(true) {
                self.sim.borrow_mut().shown = palette;
            }
            *self.target.borrow_mut() = palette;
            self.dirty.set(true);
        }
    }

    impl Drop for Inner {
        fn drop(&mut self) {
            self.alive.set(false);
            if let (Some(window), Some(id)) = (web_sys::window(), self.frame_id.take()) {
                let _ = window.cancel_animation_frame(id);
            }
            let _ = self.frame.get_mut().take();
            if let Some((observer, _callback)) = self.watch.get_mut().take() {
                observer.disconnect();
            }
            self.canvas.set_width(0);
            self.canvas.set_height(0);
        }
    }

    /// Computed RGB of a CSS colour, read through the canvas's own parser. `None` when the
    /// browser rejects the string or cannot serialise it.
    fn resolve_rgb(
        canvas: &HtmlCanvasElement,
        ctx: &CanvasRenderingContext2d,
        css: &str,
    ) -> Option<Rgb> {
        let style = canvas.style();
        style.set_property("color", css).ok()?;
        let accepted = style
            .get_property_value("color")
            .ok()
            .filter(|v| !v.is_empty());
        let computed = accepted.and_then(|_| {
            web_sys::window()?
                .get_computed_style(canvas.as_ref())
                .ok()??
                .get_property_value("color")
                .ok()
        });
        let _ = style.remove_property("color");
        let computed = computed.filter(|value| !value.is_empty())?;
        ctx.set_fill_style_str(SENTINEL);
        ctx.set_fill_style_str(&computed);
        let serialised = ctx.fill_style().as_string()?;
        if serialised == SENTINEL {
            return None;
        }
        parse_serialised(&serialised)
    }

    fn watch(inner: &Rc<Inner>) {
        let owner = Rc::downgrade(inner);
        let callback = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            let Some(inner) = owner.upgrade() else {
                return;
            };
            let Some(entry) = entries.get(0).dyn_into::<IntersectionObserverEntry>().ok() else {
                return;
            };
            inner.visible.set(entry.is_intersecting());
            start(&inner);
        });
        let Ok(observer) = IntersectionObserver::new(callback.as_ref().unchecked_ref()) else {
            return;
        };
        observer.observe(&inner.root);
        *inner.watch.borrow_mut() = Some((observer, callback));
    }

    fn start(inner: &Rc<Inner>) {
        if !inner.alive.get() || inner.running.get() {
            return;
        }
        inner.running.set(true);
        inner.last_ts.set(None);
        request(inner);
    }

    fn stop(inner: &Inner) {
        inner.running.set(false);
        inner.last_ts.set(None);
    }

    fn request(inner: &Inner) {
        let frame = inner.frame.borrow();
        let (Some(window), Some(callback)) = (web_sys::window(), frame.as_ref()) else {
            return;
        };
        if let Ok(id) = window.request_animation_frame(callback.as_ref().unchecked_ref()) {
            inner.frame_id.set(Some(id));
        }
    }

    fn tick(inner: &Rc<Inner>, ts: f64) {
        if !inner.alive.get() {
            return;
        }
        let dt = inner
            .last_ts
            .replace(Some(ts))
            .map_or(0.0, |prev| (ts - prev).clamp(0.0, MAX_STEP_MS));
        if !inner.visible.get() {
            stop(inner);
            return;
        }
        let speed = inner.speed.get();
        if is_still(speed) {
            stop(inner);
            if inner.dirty.get() {
                draw(inner, false);
            }
            return;
        }
        if inner.reduced.as_ref().is_some_and(MediaQueryList::matches) {
            inner.pending_ms.set(0.0);
            if inner.dirty.get() {
                draw(inner, false);
            }
            request(inner);
            return;
        }
        let pending = inner.pending_ms.get() + dt;
        if pending < FRAME_MS {
            inner.pending_ms.set(pending);
            request(inner);
            return;
        }
        inner.pending_ms.set(0.0);
        let target = *inner.target.borrow();
        inner.sim.borrow_mut().advance(pending, speed, &target);
        draw(inner, true);
        let draws = inner.draws.get() + 1;
        inner.draws.set(draws);
        if draws.is_multiple_of(RESOLVE_EVERY_DRAWS) {
            inner.resolve();
        }
        request(inner);
    }

    fn draw(inner: &Inner, moving: bool) {
        inner.dirty.set(false);
        if !inner.ready.get() {
            return;
        }
        let cols = inner.canvas.width() as usize;
        let rows = inner.canvas.height() as usize;
        if cols == 0 || rows == 0 {
            return;
        }
        let pixels = inner.sim.borrow_mut().paint(cols, rows, moving);
        let Ok(image) = ImageData::new_with_u8_clamped_array_and_sh(
            Clamped(pixels.as_slice()),
            cols as u32,
            rows as u32,
        ) else {
            return;
        };
        let _ = inner.ctx.put_image_data(&image, 0.0, 0.0);
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod web {
    /// No browser means no canvas, so the field is never mounted and the paper colour and the
    /// children are all that render.
    pub(in crate::motion::folded_warm_backdrop) struct Backdrop;

    impl Backdrop {
        pub(in crate::motion::folded_warm_backdrop) fn mount(
            _root_id: &str,
            _roles: &[String],
            _speed: f64,
        ) -> Option<Self> {
            None
        }

        pub(in crate::motion::folded_warm_backdrop) fn configure(
            &self,
            _roles: &[String],
            _speed: f64,
        ) {
        }

        pub(in crate::motion::folded_warm_backdrop) fn fit(&self) {}
    }
}

type Slot = Rc<RefCell<Option<web::Backdrop>>>;

#[component]
pub fn FoldedWarmBackdrop(
    #[props(default = rsx! {})] children: Element,
    #[props(default)] colors: FoldedColors,
    #[props(default = DEFAULT_SPEED_S)] speed: f64,
    #[props(default = DEFAULT_FADE)] fade: f64,
    #[props(default = DEFAULT_INTENSITY)] intensity: f64,
    #[props(default)] class: String,
    #[props(default)] style: String,
) -> Element {
    let id = use_hook(|| format!("kit-folded-{}", next_id()));
    let slot: Slot = use_hook(|| Rc::new(RefCell::new(None)));
    let roles = colors.roles_css();
    let root_style = format!(
        "--kit-folded-paper: {}; --kit-folded-fade-stop: {}%; --kit-folded-intensity: {}; {}",
        roles[0],
        fade_stop_percent(fade),
        clamp_unit(intensity),
        style,
    );
    let motion = if is_still(speed) { "still" } else { "animated" };
    let class = class_list("kit-folded", &class);

    let effect_slot = slot.clone();
    use_effect(use_reactive((&roles, &speed), move |(roles, speed)| {
        if let Some(backdrop) = effect_slot.borrow().as_ref() {
            backdrop.configure(&roles, speed);
        }
    }));

    let mount_slot = slot.clone();
    let drop_slot = slot.clone();
    let mount_id = id.clone();
    let mount_roles = roles.clone();
    use_drop(move || {
        drop_slot.borrow_mut().take();
    });

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        div { id: "{id}", class: "{class}", style: "{root_style}", "data-motion": motion,
            onmounted: move |_| {
                if let Some(backdrop) = web::Backdrop::mount(&mount_id, &mount_roles, speed) {
                    *mount_slot.borrow_mut() = Some(backdrop);
                }
                let resize_slot = mount_slot.clone();
                let resize_id = mount_id.clone();
                spawn(async move {
                    each_resize(&resize_id, move || {
                        if let Some(backdrop) = resize_slot.borrow().as_ref() {
                            backdrop.fit();
                        }
                    })
                    .await;
                });
            },
            div { class: "kit-folded__field", "aria-hidden": "true", "inert": "true",
                canvas { class: "kit-folded__canvas", "width": "1", "height": "1" }
            }
            div { class: "kit-folded__fade", "aria-hidden": "true" }
            div { class: "kit-folded__content", {children} }
        }
    }
}
