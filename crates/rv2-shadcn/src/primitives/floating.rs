//! Placement and dismissal for floating content (popovers, menus, tooltips).
//!
//! Placement is `rv2_affect::popover::{place, flip_side}`, re-measured from the
//! trigger's and the content's bounding boxes when the content mounts and on
//! every window scroll and resize while it is open. There is no
//! animation-frame loop. The listeners belong to [`Positioner`], which is
//! mounted only while the content is open, so they are removed when it
//! closes.

use dioxus::prelude::*;
pub use rv2_affect::popover::{Align, Placement, Side};
use rv2_affect::popover::{Rect, Size, place};

use crate::dom;

/// Where to anchor: an element, or a point (a context menu's pointer).
#[derive(Clone, Debug, PartialEq)]
pub enum Anchor {
    Element(String),
    Point { x: f64, y: f64 },
}

/// The placement of `content` next to `anchor`, or `None` with no browser.
pub fn measure(
    anchor: &Anchor,
    content: &str,
    side: Side,
    align: Align,
    offset: f64,
) -> Option<Placement> {
    let trigger = match anchor {
        Anchor::Element(id) => dom::rect(id)?,
        Anchor::Point { x, y } => Rect {
            left: *x,
            top: *y,
            width: 0.0,
            height: 0.0,
        },
    };
    let card = dom::rect(content)?;
    Some(place(
        trigger,
        Size {
            width: card.width,
            height: card.height,
        },
        dom::viewport(),
        side,
        align,
        offset,
        false,
    ))
}

/// Runs `focus` once each time the content is open and placed on screen.
/// Content stays `visibility: hidden` until measured (see [`style`]), and the
/// browser ignores `focus()` on a hidden element, so focusing on mount does
/// nothing.
pub fn use_focus_when_placed(
    open: impl Fn() -> bool + 'static,
    placement: Signal<Option<Placement>>,
    focus: impl Fn() + 'static,
) {
    let mut done = use_signal(|| false);
    use_effect(move || {
        let placed = open() && placement().is_some_and(|at| at.on_screen);
        if !placed {
            done.set(false);
        } else if !*done.peek() {
            done.set(true);
            focus();
        }
    });
}

/// The inline style for content at `placement`: hidden until measured.
pub fn style(placement: Option<Placement>) -> String {
    match placement {
        Some(at) if at.on_screen => {
            let max = at.max_height.map_or(String::new(), |max| {
                format!(" max-height: {max}px; overflow-y: auto;")
            });
            // `visibility` is written in both branches: an update that drops
            // a property from the style string leaves the old value on the
            // element, so the panel would stay hidden once placed.
            format!(
                "position: fixed; top: {}px; left: {}px; visibility: visible;{max}",
                at.top, at.left
            )
        }
        _ => "position: fixed; top: 0; left: 0; visibility: hidden;".to_string(),
    }
}

/// `side` as the `data-side` value Radix sets.
pub fn side_name(side: Side) -> &'static str {
    match side {
        Side::Top => "top",
        Side::Bottom => "bottom",
        Side::Left => "left",
        Side::Right => "right",
    }
}

/// `align` as the `data-align` value Radix sets.
pub fn align_name(align: Align) -> &'static str {
    match align {
        Align::Start => "start",
        Align::Center => "center",
        Align::End => "end",
    }
}

/// Keeps `placement` current while mounted; renders nothing. Also closes the
/// content on Escape and on a pointer press outside `inside` when `dismiss`
/// is set.
#[component]
pub fn Positioner(
    anchor: Anchor,
    content: String,
    side: Side,
    align: Align,
    offset: f64,
    placement: Signal<Option<Placement>>,
    #[props(default)] dismiss: Option<EventHandler<()>>,
    #[props(default)] inside: Vec<String>,
) -> Element {
    let mut placement = placement;
    let remeasure = {
        let anchor = anchor.clone();
        let content = content.clone();
        move || {
            let next = measure(&anchor, &content, side, align, offset);
            if *placement.peek() != next {
                placement.set(next);
            }
        }
    };
    let on_scroll = remeasure.clone();
    let on_resize = remeasure.clone();
    let on_mount = remeasure;
    dom::use_window_listener("scroll", move |_| (on_scroll.clone())());
    dom::use_window_listener("resize", move |_| (on_resize.clone())());
    // After mount: during the first render the content is not in the DOM yet,
    // so a measurement then finds no rect and the panel stays hidden until
    // the window scrolls.
    use_effect(on_mount);
    if let Some(handler) = dismiss {
        dom::use_window_listener("keydown", move |event| {
            if event.key == "Escape" {
                handler.call(());
            }
        });
        dom::use_outside_press(inside, move || handler.call(()));
    }
    rsx! {}
}
