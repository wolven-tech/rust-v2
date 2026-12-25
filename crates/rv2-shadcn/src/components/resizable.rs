//! shadcn's `resizable` (`react-resizable-panels`).
//!
//! Panels hold sizes in percent of the group; a handle between two panels
//! moves their shared edge by pointer drag (pointer capture on the handle)
//! or by keyboard, as the WAI-ARIA window splitter: arrows by
//! `keyboard_step`, Home and End to the panel's limits.
//!
//! Port losses: collapsible panels, layout persistence and nested-group
//! cursor handling are not ported.

use dioxus::prelude::*;

pub use super::orientation::Orientation;
use crate::class::merge;
use crate::dom;
use crate::icons::GripVerticalIcon;
use crate::primitives::resize;

#[derive(Clone, Debug, PartialEq)]
struct PanelSpec {
    id: String,
    min: f64,
    max: f64,
}

#[derive(Clone, Copy)]
struct GroupContext {
    id: Signal<String>,
    orientation: Orientation,
    keyboard_step: f64,
    panels: Signal<Vec<PanelSpec>>,
    sizes: Signal<Vec<f64>>,
    handles: Signal<Vec<String>>,
}

impl GroupContext {
    fn move_handle(mut self, handle: usize, delta: f64) {
        let panels = self.panels.peek().clone();
        let mins: Vec<f64> = panels.iter().map(|panel| panel.min).collect();
        let maxs: Vec<f64> = panels.iter().map(|panel| panel.max).collect();
        let next = resize::move_handle(&self.sizes.peek(), &mins, &maxs, handle, delta);
        self.sizes.set(next);
    }
}

/// Panels side by side (or stacked) whose shared edges can be dragged.
#[component]
pub fn ResizablePanelGroup(
    #[props(default)] orientation: Orientation,
    /// Percent moved per arrow key.
    #[props(default = 10.0)]
    keyboard_step: f64,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let id = use_signal(|| dom::next_id("resizable"));
    let context = use_context_provider(|| GroupContext {
        id,
        orientation,
        keyboard_step,
        panels: Signal::new(Vec::new()),
        sizes: Signal::new(Vec::new()),
        handles: Signal::new(Vec::new()),
    });
    rsx! {
        div {
            id: "{context.id}",
            "data-slot": "resizable-panel-group",
            "aria-orientation": orientation.as_str(),
            "data-panel-group-direction": orientation.as_str(),
            style: if orientation == Orientation::Vertical {
                "display: flex; flex-direction: column; overflow: hidden;"
            } else {
                "display: flex; flex-direction: row; overflow: hidden;"
            },
            class: merge("sh:flex sh:h-full sh:w-full sh:aria-[orientation=vertical]:flex-col", &class),
            ..attributes,
            {children}
        }
    }
}

/// One panel of a resizable group, starting at `default_size` percent.
#[component]
pub fn ResizablePanel(
    #[props(default)] default_size: Option<f64>,
    #[props(default = 0.0)] min_size: f64,
    #[props(default = 100.0)] max_size: f64,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut group = use_context::<GroupContext>();
    let id = use_hook(|| dom::next_id("resizable-panel"));
    let registered = id.clone();
    use_hook(move || {
        group.panels.write().push(PanelSpec {
            id: registered,
            min: min_size,
            max: max_size,
        });
        let count = group.panels.peek().len();
        let mut sizes = group.sizes.write();
        sizes.push(default_size.unwrap_or(100.0 / count as f64));
    });
    let dropped = id.clone();
    use_drop(move || {
        if let (Ok(mut panels), Ok(mut sizes)) = (group.panels.try_write(), group.sizes.try_write())
            && let Some(at) = panels.iter().position(|panel| panel.id == dropped)
        {
            panels.remove(at);
            if at < sizes.len() {
                sizes.remove(at);
            }
        }
    });
    let at = group.panels.read().iter().position(|panel| panel.id == id);
    let size = at
        .and_then(|at| group.sizes.read().get(at).copied())
        .unwrap_or(0.0);
    rsx! {
        div {
            id: "{id}",
            "data-slot": "resizable-panel",
            "data-panel-size": "{size}",
            style: "flex: {size} 1 0px; overflow: hidden;",
            class: merge("", &class),
            ..attributes,
            {children}
        }
    }
}

/// The draggable edge between two panels.
#[component]
pub fn ResizableHandle(
    /// Draws a grip on the handle.
    #[props(default)]
    with_handle: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let mut group = use_context::<GroupContext>();
    let id = use_hook(|| dom::next_id("resizable-handle"));
    let registered = id.clone();
    use_hook(move || group.handles.write().push(registered));
    let dropped = id.clone();
    use_drop(move || {
        if let Ok(mut handles) = group.handles.try_write() {
            handles.retain(|handle| handle != &dropped);
        }
    });
    let mut drag = use_signal(|| None::<(f64, f64)>);
    let index = group
        .handles
        .read()
        .iter()
        .position(|handle| handle == &id)
        .unwrap_or(0);
    let before = group.sizes.read().get(index).copied().unwrap_or(0.0);
    let spec = group.panels.read().get(index).cloned();
    let (min, max) = spec.map_or((0.0, 100.0), |spec| (spec.min, spec.max));
    let vertical = group.orientation == Orientation::Vertical;
    // The separator's own orientation is the opposite of the group's.
    let aria_orientation = if vertical { "horizontal" } else { "vertical" };
    let capture = id.clone();
    let release = id.clone();
    rsx! {
        div {
            id: "{id}",
            role: "separator",
            tabindex: "0",
            "aria-orientation": aria_orientation,
            "aria-valuenow": "{before}",
            "aria-valuemin": "{min}",
            "aria-valuemax": "{max}",
            "data-slot": "resizable-handle",
            "data-dragging": drag().is_some(),
            style: if vertical { "cursor: row-resize;" } else { "cursor: col-resize;" },
            class: merge(
                "sh:relative sh:flex sh:w-px sh:items-center sh:justify-center sh:bg-border sh:after:absolute sh:after:inset-y-0 sh:after:left-1/2 sh:after:w-1 sh:after:-translate-x-1/2 sh:focus-visible:ring-1 sh:focus-visible:ring-ring sh:focus-visible:ring-offset-1 sh:focus-visible:outline-hidden sh:aria-[orientation=horizontal]:h-px sh:aria-[orientation=horizontal]:w-full sh:aria-[orientation=horizontal]:after:left-0 sh:aria-[orientation=horizontal]:after:h-1 sh:aria-[orientation=horizontal]:after:w-full sh:aria-[orientation=horizontal]:after:translate-x-0 sh:aria-[orientation=horizontal]:after:-translate-y-1/2 sh:[&[aria-orientation=horizontal]>div]:rotate-90",
                &class,
            ),
            onkeydown: move |event: KeyboardEvent| {
                let key = event.key().to_string();
                if let Some(delta) = resize::key_delta(&key, vertical, group.keyboard_step, before, min, max) {
                    event.prevent_default();
                    group.move_handle(index, delta);
                }
            },
            onpointerdown: move |event: PointerEvent| {
                let point = event.client_coordinates();
                drag.set(Some((point.x, point.y)));
                dom::set_pointer_capture(&capture, event.pointer_id());
            },
            onpointermove: move |event: PointerEvent| {
                let Some((x, y)) = drag() else {
                    return;
                };
                let Some(rect) = dom::rect(&group.id.peek()) else {
                    return;
                };
                let point = event.client_coordinates();
                let (moved, extent) = if vertical {
                    (point.y - y, rect.height)
                } else {
                    (point.x - x, rect.width)
                };
                if extent > 0.0 {
                    group.move_handle(index, moved / extent * 100.0);
                    drag.set(Some((point.x, point.y)));
                }
            },
            onpointerup: move |event: PointerEvent| {
                drag.set(None);
                dom::release_pointer_capture(&release, event.pointer_id());
            },
            ..attributes,
            if with_handle {
                div { class: "sh:z-10 sh:flex sh:h-4 sh:w-3 sh:items-center sh:justify-center sh:rounded-xs sh:border sh:bg-border",
                    GripVerticalIcon { class: "sh:size-2.5" }
                }
            }
        }
    }
}
