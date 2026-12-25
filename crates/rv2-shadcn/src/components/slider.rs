//! shadcn's `slider` (Radix Slider), WAI-ARIA slider pattern: one
//! `role="slider"` thumb per value, moved by arrows, Page Up/Down, Home, End
//! and by dragging on the track (pointer capture, no global listener).

use dioxus::prelude::*;

pub use super::orientation::Orientation;
use crate::class::merge;
use crate::dom;
use crate::primitives::range;
use crate::primitives::state::use_controllable;

/// A track with one or more thumbs for choosing a value or a range.
#[component]
pub fn Slider(
    /// The thumb values; controlled when `Some`.
    #[props(default)]
    value: ReadSignal<Option<Vec<f64>>>,
    #[props(default)] default_value: Option<Vec<f64>>,
    #[props(default)] on_value_change: Option<EventHandler<Vec<f64>>>,
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = 1.0)] step: f64,
    #[props(default)] orientation: Orientation,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let state = use_controllable(
        value,
        move || default_value.unwrap_or_else(|| vec![min, max]),
        on_value_change,
    );
    let root = use_hook(|| dom::next_id("slider"));
    let mut dragging = use_signal(|| None::<usize>);
    let values = state.get();
    let vertical = orientation == Orientation::Vertical;
    let low = values.iter().copied().fold(f64::INFINITY, f64::min);
    let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let (start, end) = if values.len() > 1 {
        (
            range::percent(low, min, max),
            range::percent(high, min, max),
        )
    } else {
        (
            0.0,
            values.first().map_or(0.0, |&v| range::percent(v, min, max)),
        )
    };
    let range_style = if vertical {
        format!("bottom: {start}%; top: {}%;", 100.0 - end)
    } else {
        format!("left: {start}%; right: {}%;", 100.0 - end)
    };
    let orientation_name = orientation.as_str();
    let value_at = {
        let root = root.clone();
        move |x: f64, y: f64| -> Option<f64> {
            let rect = dom::rect(&root)?;
            let fraction = if vertical {
                1.0 - (y - rect.top) / rect.height.max(1.0)
            } else {
                (x - rect.left) / rect.width.max(1.0)
            };
            Some(range::at_fraction(fraction, min, max, step))
        }
    };
    let set_thumb = move |index: usize, next: f64| {
        let mut values = state.peek();
        if let Some(slot) = values.get_mut(index) {
            *slot = next;
        }
        values.sort_by(f64::total_cmp);
        state.set(values);
    };
    let press_at = value_at.clone();
    let move_at = value_at;
    let capture_id = root.clone();
    let release_id = root.clone();
    rsx! {
        span {
            id: "{root}",
            "data-slot": "slider",
            "data-orientation": orientation_name,
            "data-disabled": disabled.then_some(""),
            "aria-disabled": disabled,
            class: merge(
                "sh:relative sh:flex sh:w-full sh:touch-none sh:items-center sh:select-none sh:data-[disabled]:opacity-50 sh:data-[orientation=vertical]:h-full sh:data-[orientation=vertical]:min-h-44 sh:data-[orientation=vertical]:w-auto sh:data-[orientation=vertical]:flex-col",
                &class,
            ),
            onpointerdown: move |event: PointerEvent| {
                if disabled {
                    return;
                }
                let point = event.client_coordinates();
                if let Some(next) = press_at(point.x, point.y) {
                    let index = range::nearest_thumb(&state.peek(), next);
                    dragging.set(Some(index));
                    dom::set_pointer_capture(&capture_id, event.pointer_id());
                    set_thumb(index, next);
                }
            },
            onpointermove: move |event: PointerEvent| {
                if let Some(index) = dragging() {
                    let point = event.client_coordinates();
                    if let Some(next) = move_at(point.x, point.y) {
                        set_thumb(index, next);
                    }
                }
            },
            onpointerup: move |event: PointerEvent| {
                dragging.set(None);
                dom::release_pointer_capture(&release_id, event.pointer_id());
            },
            ..attributes,
            span {
                "data-slot": "slider-track",
                "data-orientation": orientation_name,
                class: "sh:relative sh:grow sh:overflow-hidden sh:rounded-full sh:bg-muted sh:data-[orientation=horizontal]:h-1.5 sh:data-[orientation=horizontal]:w-full sh:data-[orientation=vertical]:h-full sh:data-[orientation=vertical]:w-1.5",
                span {
                    "data-slot": "slider-range",
                    "data-orientation": orientation_name,
                    class: "sh:absolute sh:bg-primary sh:data-[orientation=horizontal]:h-full sh:data-[orientation=vertical]:w-full",
                    style: "{range_style}",
                }
            }
            for (index , thumb) in values.iter().copied().enumerate() {
                span {
                    key: "{index}",
                    role: "slider",
                    tabindex: if disabled { "-1" } else { "0" },
                    "aria-valuemin": "{min}",
                    "aria-valuemax": "{max}",
                    "aria-valuenow": "{thumb}",
                    "aria-orientation": orientation_name,
                    "data-slot": "slider-thumb",
                    "data-orientation": orientation_name,
                    "data-disabled": disabled.then_some(""),
                    class: "sh:absolute sh:block sh:size-4 sh:shrink-0 sh:rounded-full sh:border sh:border-primary sh:bg-background sh:shadow-sm sh:ring-ring/50 sh:transition-[color,box-shadow] sh:hover:ring-4 sh:focus-visible:ring-4 sh:focus-visible:outline-hidden sh:disabled:pointer-events-none sh:disabled:opacity-50",
                    style: if vertical {
                        format!("bottom: calc({}% - 8px);", range::percent(thumb, min, max))
                    } else {
                        format!("left: calc({}% - 8px);", range::percent(thumb, min, max))
                    },
                    onkeydown: move |event: KeyboardEvent| {
                        if disabled {
                            return;
                        }
                        let key = event.key().to_string();
                        let shift = event.modifiers().shift();
                        if let Some(next) = range::key_step(thumb, min, max, step, &key, shift, false) {
                            event.prevent_default();
                            set_thumb(index, next);
                        }
                    },
                }
            }
        }
    }
}
