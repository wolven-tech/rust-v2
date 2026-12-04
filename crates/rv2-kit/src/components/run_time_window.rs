//! Run time window: a draggable block on a time ruler that says when an agent may run,
//! with a live marker for the present moment.
//!
//! Design choice: the host owns the window. Every move is clamped to the ruler and to two
//! steps of minimum length, previewed locally while the pointer or a grip is down, and
//! reported through `on_change` once on release or on each key press.
//! Design choice: the component never reads the clock; `now` comes from the host.
//! Design choice: the grips are siblings of the block, not children, so each is its own
//! slider and Tab runs window, start grip, end grip, action button.
//! Design choice: the narrow layout is a container query on the card, so a card in a grid
//! responds to its own width rather than the viewport.
//! Design choice: the joined edge label is decided from the track's measured width; with no
//! renderer (SSR, tests) the two edge labels render.
//! Not implemented: pointer capture. A drag that leaves the card stops at the last position
//! the card saw, and no release commits it unless the pointer leaves the card.
//! Browser checks: pointer drag of the block and each grip with snapping; arrow and Shift
//! arrow steps; grips refused past the other end; glide on a host change without a glide
//! while dragging; now line, the stronger part behind it and the sweep while running; joined
//! label on a short window; agent name hidden in a narrow card; reduced motion; both themes.

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, next_id, use_element_width};

const CSS: Asset = asset!("/assets/run-time-window.css");

/// Minimum window length, in steps.
const MIN_STEPS: f64 = 2.0;
/// Below this block width in px the two edge times join into one label.
const JOIN_BELOW_PX: f64 = 96.0;
/// A ruler label within this share of the span of a window edge steps aside.
const NEAR_LABEL_SHARE: f64 = 0.06;
/// A label within this share of the span from either end leans inward.
const EDGE_LEAN_SHARE: f64 = 0.06;
/// Upper bound on ruler ticks, so a pathological range cannot allocate without limit.
const MAX_TICKS: f64 = 200.0;
/// Shift-held key moves, in minutes.
const SHIFT_MINUTES: f64 = 30.0;

fn finite(value: f64) -> f64 {
    if value.is_finite() { value } else { 0.0 }
}

/// A usable grid: at least one minute.
fn grid(step: f64) -> f64 {
    if step.is_finite() && step >= 1.0 {
        step
    } else {
        1.0
    }
}

/// Ordered ruler bounds with a non-empty span.
fn bounds(range: [f64; 2]) -> (f64, f64) {
    let lo = finite(range[0]);
    let hi = finite(range[1]);
    (lo, hi.max(lo + 1.0))
}

/// The shortest window the component allows, capped by the ruler span.
fn min_length(range: [f64; 2], step: f64) -> f64 {
    let (lo, hi) = bounds(range);
    (MIN_STEPS * grid(step)).min(hi - lo)
}

/// Snaps a minute value to the nearest multiple of `step`.
pub fn snap(minutes: f64, step: f64) -> f64 {
    let step = grid(step);
    (finite(minutes) / step).round() * step
}

/// Clock time of a minute count, wrapped to the day: `1560` reads `02:00`.
pub fn clock_label(minutes: f64) -> String {
    let total = (finite(minutes).round() as i64).rem_euclid(1440);
    format!("{:02}:{:02}", total / 60, total % 60)
}

/// A length as words: `45 min`, `1 h`, `1 h 30 min`.
pub fn length_label(minutes: f64) -> String {
    let total = finite(minutes).max(0.0).round() as i64;
    match (total / 60, total % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

/// The two edge times joined into one label, en dash between: `23:50–00:00`.
pub fn joined_edge_label(start: f64, end: f64) -> String {
    format!("{}–{}", clock_label(start), clock_label(end))
}

/// Whether a block this many px wide is too narrow to hold both edge times apart.
pub fn joins_edge_times(block_px: f64) -> bool {
    block_px < JOIN_BELOW_PX
}

/// Clamps a window into the ruler and to the minimum length, keeping its length
/// when it fits.
pub fn fit_window(start: f64, end: f64, range: [f64; 2], step: f64) -> (f64, f64) {
    let (lo, hi) = bounds(range);
    let min = min_length(range, step);
    let len = (finite(end) - finite(start)).max(min).min(hi - lo);
    let start = finite(start).clamp(lo, hi - len);
    (start, start + len)
}

/// Moves the whole window by `delta` minutes, snapped to `step`, keeping its length.
pub fn move_window(start: f64, end: f64, delta: f64, range: [f64; 2], step: f64) -> (f64, f64) {
    let (lo, hi) = bounds(range);
    let (start, end) = fit_window(start, end, range, step);
    let len = end - start;
    let moved = (start + snap(delta, step)).clamp(lo, hi - len);
    (moved, moved + len)
}

/// Moves only the start grip to `to`, stopping two steps short of the end.
pub fn drag_start(start: f64, end: f64, to: f64, range: [f64; 2], step: f64) -> (f64, f64) {
    let (lo, _) = bounds(range);
    let (_, end) = fit_window(start, end, range, step);
    let min = min_length(range, step);
    let new_start = snap(to, step).clamp(lo, end - min);
    (new_start, end)
}

/// Moves only the end grip to `to`, stopping two steps past the start.
pub fn drag_end(start: f64, end: f64, to: f64, range: [f64; 2], step: f64) -> (f64, f64) {
    let (_, hi) = bounds(range);
    let (start, _) = fit_window(start, end, range, step);
    let min = min_length(range, step);
    let new_end = snap(to, step).clamp(start + min, hi);
    (start, new_end)
}

/// Minutes one key press moves: one step, or thirty with Shift.
pub fn nudge_minutes(step: f64, shift: bool) -> f64 {
    if shift { SHIFT_MINUTES } else { grid(step) }
}

/// Where the present moment falls relative to the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowPhase {
    Before,
    Running,
    Done,
}

impl WindowPhase {
    fn as_str(self) -> &'static str {
        match self {
            Self::Before => "before",
            Self::Running => "running",
            Self::Done => "done",
        }
    }
}

/// The phase for `now`; `None` when the host supplied no `now`.
pub fn phase(now: Option<f64>, start: f64, end: f64) -> Option<WindowPhase> {
    let now = finite(now?);
    Some(if now < start {
        WindowPhase::Before
    } else if now > end {
        WindowPhase::Done
    } else {
        WindowPhase::Running
    })
}

/// The status phrase: when a window that has not begun starts, the time left while it
/// runs, or `Done`. `None` without a `now`.
pub fn phase_phrase(now: Option<f64>, start: f64, end: f64) -> Option<String> {
    Some(match phase(now, start, end)? {
        WindowPhase::Before => format!("Starts at {}", clock_label(start)),
        WindowPhase::Running => format!("{} left", length_label(end - finite(now?))),
        WindowPhase::Done => "Done".to_string(),
    })
}

/// Share of the window behind the now line, 0 to 100.
pub fn progress_percent(now: Option<f64>, start: f64, end: f64) -> f64 {
    let len = end - start;
    match now {
        Some(now) if len > 0.0 => ((finite(now) - start) / len * 100.0).clamp(0.0, 100.0),
        _ => 0.0,
    }
}

/// Share of the ruler span at `value`, 0 to 100.
pub fn percent_of(value: f64, range: [f64; 2]) -> f64 {
    let (lo, hi) = bounds(range);
    ((finite(value) - lo) / (hi - lo) * 100.0).clamp(0.0, 100.0)
}

/// Tick spacing and label spacing in minutes for a span: every fifteen minutes on a short
/// span, hourly on a medium one, every three hours on a long one.
pub fn ruler_spacing(span: f64) -> (f64, f64) {
    if span <= 300.0 {
        (15.0, 60.0)
    } else if span <= 960.0 {
        (60.0, 60.0)
    } else {
        (180.0, 180.0)
    }
}

/// One ruler mark. The range ends are always marks, and always labelled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RulerMark {
    pub minutes: f64,
    pub labelled: bool,
    pub edge: bool,
}

/// Ticks across the ruler: both range ends, then interior ticks on the span's tick spacing.
/// Interior ticks are labelled when they fall on the label spacing from midnight.
pub fn ruler_marks(range: [f64; 2]) -> Vec<RulerMark> {
    let (lo, hi) = bounds(range);
    let (tick, label) = ruler_spacing(hi - lo);
    let mut marks = vec![RulerMark {
        minutes: lo,
        labelled: true,
        edge: true,
    }];
    let first = (lo / tick).floor() + 1.0;
    let last = (hi / tick).ceil().min(first + MAX_TICKS);
    let mut k = first;
    while k < last {
        let minutes = k * tick;
        if minutes > lo && minutes < hi {
            marks.push(RulerMark {
                minutes,
                labelled: minutes.rem_euclid(label) == 0.0,
                edge: false,
            });
        }
        k += 1.0;
    }
    marks.push(RulerMark {
        minutes: hi,
        labelled: true,
        edge: true,
    });
    marks
}

/// Whether an interior ruler label at `label_at` collides with a window edge.
pub fn label_steps_aside(label_at: f64, start: f64, end: f64, range: [f64; 2]) -> bool {
    let (lo, hi) = bounds(range);
    let near = (hi - lo) * NEAR_LABEL_SHARE;
    (label_at - start).abs() < near || (label_at - end).abs() < near
}

/// Text alignment of a label at `share` percent across the ruler: a label near either end
/// leans inward so it stays inside the frame.
pub fn label_anchor(share: f64) -> &'static str {
    if share < EDGE_LEAN_SHARE * 100.0 {
        "start"
    } else if share > (1.0 - EDGE_LEAN_SHARE) * 100.0 {
        "end"
    } else {
        "middle"
    }
}

/// Identity colour index, 1 to 6, picked from the agent id so the same agent keeps its mark.
pub fn identity_index(id: &str) -> usize {
    let hash = id.bytes().fold(0usize, |h, b| {
        h.wrapping_mul(31).wrapping_add(usize::from(b))
    });
    hash % 6 + 1
}

/// The agent that runs inside the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowAgent {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Grab {
    Block,
    Start,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Drag {
    grab: Grab,
    origin_x: f64,
    track_px: f64,
    from: (f64, f64),
}

/// Ends the drag and reports the preview window when it differs from where the drag began.
fn settle_drag(
    mut drag: Signal<Option<Drag>>,
    mut preview: Signal<Option<(f64, f64)>>,
    on_change: Option<EventHandler<(f64, f64)>>,
) {
    let Some(active) = *drag.peek() else {
        return;
    };
    let next = *preview.peek();
    drag.set(None);
    preview.set(None);
    if let (Some(next), Some(handler)) = (next, on_change) {
        if next != active.from {
            handler.call(next);
        }
    }
}

/// A window on a time ruler with a live now line. The block moves whole, each grip moves
/// one end, and the host receives every new window through `on_change`.
#[component]
pub fn RunTimeWindow(
    #[props(default = [0.0, 1440.0])] range: [f64; 2],
    start: f64,
    end: f64,
    #[props(default)] now: Option<f64>,
    #[props(default)] on_change: Option<EventHandler<(f64, f64)>>,
    #[props(default = 5.0)] step: f64,
    #[props(default)] agent: Option<WindowAgent>,
    #[props(default = "Run".to_string(), into)] label: String,
    #[props(default = "Run Window".to_string(), into)] title: String,
    #[props(default)] icon: Option<Element>,
    #[props(default = "Open".to_string(), into)] action_label: String,
    #[props(default)] on_action: Option<EventHandler<()>>,
    #[props(default, into)] root_class: String,
) -> Element {
    let base = use_hook(|| format!("kit-run-window-{}", next_id()));
    let title_id = format!("{base}-title");
    let track_id = format!("{base}-track");
    let measured = use_element_width(track_id.clone()).filter(|w| *w > 0.0);
    let track_px = measured.unwrap_or(0.0);
    let mut drag = use_signal(|| None::<Drag>);
    let mut preview = use_signal(|| None::<(f64, f64)>);

    let movable = on_change.is_some();
    let (lo, hi) = bounds(range);
    let span = hi - lo;
    let (fit_start, fit_end) = fit_window(start, end, range, step);
    let (shown_start, shown_end) = preview().unwrap_or((fit_start, fit_end));
    let len = shown_end - shown_start;
    let dragging = drag().is_some();

    let phase_now = phase(now, shown_start, shown_end);
    let phase_attr = phase_now.map(|p| p.as_str());
    let phrase = phase_phrase(now, shown_start, shown_end);
    let fill = progress_percent(now, shown_start, shown_end);
    let running = phase_now == Some(WindowPhase::Running);

    let joined = measured.is_some_and(|w| joins_edge_times(w * len / span));
    let start_label = clock_label(shown_start);
    let end_label = clock_label(shown_end);
    let edge_text = if joined {
        joined_edge_label(shown_start, shown_end)
    } else {
        String::new()
    };
    let window_words = format!("{start_label} to {end_label}");
    let status_text = format!("{label}: {} from {start_label}", length_label(len));

    let left = percent_of(shown_start, range);
    let right = percent_of(shown_end, range);
    let block_style = format!("left: {left:.3}%; width: {:.3}%;", (right - left).max(0.0));
    let fill_style = format!("width: {fill:.3}%;");
    let start_grip_style = format!("left: {left:.3}%;");
    let end_grip_style = format!("left: {right:.3}%;");
    let now_style = now.map(|n| format!("left: {:.3}%;", percent_of(n, range)));

    let start_max = shown_end - min_length(range, step);
    let end_min = shown_start + min_length(range, step);
    let window_min = lo;
    let window_max = hi - len;

    let ruler: Vec<(String, String, bool, bool, &'static str)> = ruler_marks(range)
        .into_iter()
        .filter(|m| {
            !(m.labelled && !m.edge && label_steps_aside(m.minutes, shown_start, shown_end, range))
        })
        .map(|m| {
            let share = percent_of(m.minutes, range);
            (
                format!("{}", m.minutes),
                format!("left: {share:.3}%;"),
                m.labelled,
                m.edge,
                label_anchor(share),
            )
        })
        .collect();
    let ticks: Vec<(String, String)> = ruler
        .iter()
        .map(|(key, style, _, _, _)| (key.clone(), style.clone()))
        .collect();
    let labels: Vec<(String, String, bool, &'static str, String)> = ruler
        .iter()
        .filter(|(_, _, labelled, _, _)| *labelled)
        .map(|(key, style, _, edge, anchor)| {
            let minutes: f64 = key.parse().unwrap_or(0.0);
            (
                key.clone(),
                style.clone(),
                *edge,
                *anchor,
                clock_label(minutes),
            )
        })
        .collect();

    let identity = agent.as_ref().map(|a| identity_index(&a.id).to_string());
    let agent_initial = agent
        .as_ref()
        .and_then(|a| a.name.chars().next())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default();
    let agent_name = agent.as_ref().map(|a| a.name.clone()).unwrap_or_default();
    let root_cls = class_list("kit-run-window", &root_class);

    let movable_attr = movable.then_some("true");
    let tab_attr = movable.then_some("0");
    let drag_attr = dragging.then_some("true");
    let block_label = format!("{label} window");
    let block_value = window_words.clone();

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class: root_cls,
            "aria-labelledby": "{title_id}",
            "data-movable": movable_attr,
            "data-dragging": drag_attr,
            onpointermove: move |e: PointerEvent| {
                if let Some(d) = drag() {
                    let delta = (e.client_coordinates().x - d.origin_x) / d.track_px * span;
                    let next = match d.grab {
                        Grab::Block => move_window(d.from.0, d.from.1, delta, range, step),
                        Grab::Start => drag_start(d.from.0, d.from.1, d.from.0 + delta, range, step),
                        Grab::End => drag_end(d.from.0, d.from.1, d.from.1 + delta, range, step),
                    };
                    preview.set(Some(next));
                }
            },
            onpointerup: move |_| settle_drag(drag, preview, on_change),
            onpointercancel: move |_| settle_drag(drag, preview, on_change),
            onpointerleave: move |_| settle_drag(drag, preview, on_change),
            header { class: "kit-run-window__head",
                div { class: "kit-run-window__heading",
                    span { class: "kit-run-window__icon", "aria-hidden": "true",
                        if let Some(icon) = icon {
                            {icon}
                        } else {
                            svg {
                                "viewBox": "0 0 16 16",
                                width: "14",
                                height: "14",
                                fill: "none",
                                stroke: "currentColor",
                                "stroke-width": "1.5",
                                "stroke-linecap": "round",
                                path { d: "M2.5 4h11v9.5h-11z M2.5 6.75h11 M5.5 2.5v3 M10.5 2.5v3" }
                            }
                        }
                    }
                    h2 { class: "kit-run-window__title", id: "{title_id}", "{title}" }
                }
                if on_action.is_some() {
                    button {
                        r#type: "button",
                        class: "kit-run-window__action",
                        onclick: move |_| {
                            if let Some(handler) = on_action {
                                handler.call(());
                            }
                        },
                        "{action_label}"
                    }
                }
            }
            div { class: "kit-run-window__frame", "aria-hidden": "true",
                div { class: "kit-run-window__ruler",
                    for (key, style) in ticks.iter().cloned() {
                        span { key: "{key}", class: "kit-run-window__tick", style: "{style}" }
                    }
                    for (key, style, edge, anchor, text) in labels.iter().cloned() {
                        span {
                            key: "{key}",
                            class: "kit-run-window__time",
                            style: "{style}",
                            "data-edge": edge.then_some("true"),
                            "data-anchor": "{anchor}",
                            "{text}"
                        }
                    }
                }
                div { id: "{track_id}", class: "kit-run-window__track",
                    div {
                        class: "kit-run-window__block",
                        role: if movable { "slider" } else { "img" },
                        tabindex: tab_attr,
                        "aria-label": if movable { block_label.clone() } else { format!("{block_label}, {block_value}") },
                        "aria-valuetext": if movable { Some(block_value.clone()) } else { None },
                        "aria-valuemin": if movable { Some(format!("{window_min}")) } else { None },
                        "aria-valuemax": if movable { Some(format!("{window_max}")) } else { None },
                        "aria-valuenow": if movable { Some(format!("{shown_start}")) } else { None },
                        "data-phase": phase_attr,
                        "data-movable": movable_attr,
                        style: "{block_style}",
                        onpointerdown: move |e: PointerEvent| {
                            if movable && track_px > 0.0 {
                                drag.set(Some(Drag {
                                    grab: Grab::Block,
                                    origin_x: e.client_coordinates().x,
                                    track_px,
                                    from: (fit_start, fit_end),
                                }));
                                preview.set(Some((fit_start, fit_end)));
                            }
                        },
                        onkeydown: move |e: KeyboardEvent| {
                            let Some(handler) = on_change else {
                                return;
                            };
                            let dir = match e.key() {
                                Key::ArrowLeft => -1.0,
                                Key::ArrowRight => 1.0,
                                _ => return,
                            };
                            e.prevent_default();
                            let amount = nudge_minutes(step, e.modifiers().shift()) * dir;
                            let next = move_window(fit_start, fit_end, amount, range, step);
                            if next != (fit_start, fit_end) {
                                handler.call(next);
                            }
                        },
                        span { class: "kit-run-window__block-fill", "aria-hidden": "true", style: "{fill_style}",
                            if running {
                                span { class: "kit-run-window__sweep" }
                            }
                        }
                        if agent.is_some() {
                            span { class: "kit-run-window__agent", "aria-hidden": "true",
                                span {
                                    class: "kit-run-window__mark",
                                    "data-identity": identity.clone().unwrap_or_default(),
                                    "{agent_initial}"
                                }
                                span { class: "kit-run-window__agent-name", "{agent_name}" }
                            }
                        }
                        if joined {
                            span { class: "kit-run-window__edges kit-run-window__edges--joined", "aria-hidden": "true", "{edge_text}" }
                        } else {
                            span { class: "kit-run-window__edge", "data-edge": "start", "aria-hidden": "true", "{start_label}" }
                            span { class: "kit-run-window__edge", "data-edge": "end", "aria-hidden": "true", "{end_label}" }
                        }
                    }
                    if movable {
                        span {
                            class: "kit-run-window__grip",
                            role: "slider",
                            tabindex: "0",
                            "data-edge": "start",
                            "aria-label": "Window start",
                            "aria-valuetext": "{start_label}",
                            "aria-valuemin": "{window_min}",
                            "aria-valuemax": "{start_max}",
                            "aria-valuenow": "{shown_start}",
                            style: "{start_grip_style}",
                            onpointerdown: move |e: PointerEvent| {
                                if track_px > 0.0 {
                                    drag.set(Some(Drag {
                                        grab: Grab::Start,
                                        origin_x: e.client_coordinates().x,
                                        track_px,
                                        from: (fit_start, fit_end),
                                    }));
                                    preview.set(Some((fit_start, fit_end)));
                                }
                            },
                            onkeydown: move |e: KeyboardEvent| {
                                let Some(handler) = on_change else {
                                    return;
                                };
                                let dir = match e.key() {
                                    Key::ArrowLeft => -1.0,
                                    Key::ArrowRight => 1.0,
                                    _ => return,
                                };
                                e.prevent_default();
                                let amount = nudge_minutes(step, e.modifiers().shift()) * dir;
                                let next = drag_start(fit_start, fit_end, fit_start + amount, range, step);
                                if next != (fit_start, fit_end) {
                                    handler.call(next);
                                }
                            },
                        }
                        span {
                            class: "kit-run-window__grip",
                            role: "slider",
                            tabindex: "0",
                            "data-edge": "end",
                            "aria-label": "Window end",
                            "aria-valuetext": "{end_label}",
                            "aria-valuemin": "{end_min}",
                            "aria-valuemax": "{window_max}",
                            "aria-valuenow": "{shown_end}",
                            style: "{end_grip_style}",
                            onpointerdown: move |e: PointerEvent| {
                                if track_px > 0.0 {
                                    drag.set(Some(Drag {
                                        grab: Grab::End,
                                        origin_x: e.client_coordinates().x,
                                        track_px,
                                        from: (fit_start, fit_end),
                                    }));
                                    preview.set(Some((fit_start, fit_end)));
                                }
                            },
                            onkeydown: move |e: KeyboardEvent| {
                                let Some(handler) = on_change else {
                                    return;
                                };
                                let dir = match e.key() {
                                    Key::ArrowLeft => -1.0,
                                    Key::ArrowRight => 1.0,
                                    _ => return,
                                };
                                e.prevent_default();
                                let amount = nudge_minutes(step, e.modifiers().shift()) * dir;
                                let next = drag_end(fit_start, fit_end, fit_end + amount, range, step);
                                if next != (fit_start, fit_end) {
                                    handler.call(next);
                                }
                            },
                        }
                    }
                    if let Some(style) = now_style.clone() {
                        span { class: "kit-run-window__now", "aria-hidden": "true", style: "{style}" }
                    }
                }
            }
            p { class: "kit-run-window__status",
                span { class: "kit-run-window__window", "{status_text}" }
                if let Some(text) = phrase.clone() {
                    span { class: "kit-run-window__phase", "data-phase": phase_attr, "{text}" }
                }
            }
        }
    }
}
