//! shadcn's `tooltip` (Radix Tooltip): a `role="tooltip"` label shown on
//! hover after the provider's delay, and at once on keyboard focus.
//!
//! The delay is a `setTimeout` owned by the trigger ([`crate::dom::Timeout`]),
//! cleared when the pointer leaves, the tooltip closes or the trigger
//! unmounts (ADR 006, S7).
//!
//! Port losses: the provider's skip-delay window between neighbouring
//! tooltips is not ported.

use dioxus::prelude::*;

use crate::class::merge;
use crate::dom::{self, Slot, Timeout};
pub use crate::primitives::floating::{Align, Side};
use crate::primitives::floating::{Anchor, Placement, Positioner, align_name, side_name, style};
use crate::primitives::state::{Controllable, use_controllable};

#[derive(Clone, Copy, PartialEq)]
struct Delay(u32);

#[derive(Clone, Copy)]
struct TooltipContext {
    open: Controllable<bool>,
    trigger: Signal<String>,
    content: Signal<String>,
}

/// Sets the hover delay, in milliseconds, for the tooltips inside it.
#[component]
pub fn TooltipProvider(#[props(default)] delay_duration: u32, children: Element) -> Element {
    use_context_provider(|| Delay(delay_duration));
    rsx! { {children} }
}

/// A short label that appears beside a control on hover or focus.
#[component]
pub fn Tooltip(
    /// Controlled when `Some`.
    #[props(default)]
    open: ReadSignal<Option<bool>>,
    #[props(default)] default_open: bool,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    let state = use_controllable(open, move || default_open, on_open_change);
    let base = use_hook(|| dom::next_id("tooltip"));
    use_context_provider(|| TooltipContext {
        open: state,
        trigger: Signal::new(format!("{base}-trigger")),
        content: Signal::new(format!("{base}-content")),
    });
    rsx! { {children} }
}

/// The element the tooltip describes.
#[component]
pub fn TooltipTrigger(
    /// Wraps the child (a `display: contents` span) instead of rendering a button.
    #[props(default)]
    as_child: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let tooltip = use_context::<TooltipContext>();
    let delay = try_use_context::<Delay>().unwrap_or(Delay(0)).0;
    let timer: Slot<Timeout> = dom::use_slot();
    let open = tooltip.open.get();
    let enter = timer.clone();
    let leave = timer.clone();
    let blur = timer;
    if as_child {
        return rsx! {
        span {
            style: "display: contents;",
            id: "{tooltip.trigger}",
            "data-slot": "tooltip-trigger",
            "data-state": if open { "delayed-open" } else { "closed" },
            "aria-describedby": open.then(|| tooltip.content.peek().clone()),
            class: merge("", &class),
            onmouseenter: move |_| {
                if delay == 0 {
                    tooltip.open.set(true);
                } else {
                    *enter.borrow_mut() = Some(dom::timeout(delay, move || tooltip.open.set(true)));
                }
            },
            onmouseleave: move |_| {
                leave.borrow_mut().take();
                tooltip.open.set(false);
            },
            onfocus: move |_| tooltip.open.set(true),
            onblur: move |_| {
                blur.borrow_mut().take();
                tooltip.open.set(false);
            },
            ..attributes,
            {children}
        }
        };
    }
    rsx! {
        button {
            r#type: "button",
            id: "{tooltip.trigger}",
            "data-slot": "tooltip-trigger",
            "data-state": if open { "delayed-open" } else { "closed" },
            "aria-describedby": open.then(|| tooltip.content.peek().clone()),
            class: merge("", &class),
            onmouseenter: move |_| {
                if delay == 0 {
                    tooltip.open.set(true);
                } else {
                    *enter.borrow_mut() = Some(dom::timeout(delay, move || tooltip.open.set(true)));
                }
            },
            onmouseleave: move |_| {
                leave.borrow_mut().take();
                tooltip.open.set(false);
            },
            onfocus: move |_| tooltip.open.set(true),
            onblur: move |_| {
                blur.borrow_mut().take();
                tooltip.open.set(false);
            },
            ..attributes,
            {children}
        }
    }
}

/// The tooltip's floating label, with an arrow.
#[component]
pub fn TooltipContent(
    #[props(default = Side::Top)] side: Side,
    #[props(default = Align::Center)] align: Align,
    #[props(default)] side_offset: f64,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let tooltip = use_context::<TooltipContext>();
    let placement = use_signal(|| None::<Placement>);
    if !tooltip.open.get() {
        return rsx! {};
    }
    let shown = placement().map_or(side, |at| at.side);
    let trigger = tooltip.trigger.peek().clone();
    let content = tooltip.content.peek().clone();
    rsx! {
        Positioner {
            anchor: Anchor::Element(trigger),
            content: content.clone(),
            side,
            align,
            offset: side_offset + 6.0,
            placement,
            dismiss: move |_| tooltip.open.set(false),
        }
        div {
            id: "{content}",
            role: "tooltip",
            "data-slot": "tooltip-content",
            "data-state": "delayed-open",
            "data-side": side_name(shown),
            "data-align": align_name(align),
            style: style(placement()),
            class: merge(
                "sh:z-50 sh:w-fit sh:animate-in sh:rounded-md sh:bg-foreground sh:px-3 sh:py-1.5 sh:text-xs sh:text-balance sh:text-background sh:fade-in-0 sh:zoom-in-95 sh:data-[side=bottom]:slide-in-from-top-2 sh:data-[side=left]:slide-in-from-right-2 sh:data-[side=right]:slide-in-from-left-2 sh:data-[side=top]:slide-in-from-bottom-2 sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=closed]:zoom-out-95",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}
