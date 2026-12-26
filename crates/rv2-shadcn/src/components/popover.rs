//! shadcn's `popover` (Radix Popover).
//!
//! The content is placed beside its trigger by `rv2_affect::popover::place`
//! ([`crate::primitives::floating`]), re-measured on scroll and resize while
//! open, and closes on Escape or a press outside the trigger and content.
//!
//! Port losses: `PopoverAnchor` only renders its children; the content is
//! always placed against the trigger. Focus is not trapped in the content.

use dioxus::prelude::*;

use crate::class::merge;
use crate::dom;
pub use crate::primitives::floating::{Align, Side};
use crate::primitives::floating::{Anchor, Placement, Positioner, align_name, side_name, style};
use crate::primitives::state::{Controllable, use_controllable};

#[derive(Clone, Copy)]
struct PopoverContext {
    open: Controllable<bool>,
    trigger: Signal<String>,
    content: Signal<String>,
}

/// Floating content opened from a trigger, such as a small form or a picker.
#[component]
pub fn Popover(
    /// Controlled when `Some`.
    #[props(default)]
    open: ReadSignal<Option<bool>>,
    #[props(default)] default_open: bool,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    let state = use_controllable(open, move || default_open, on_open_change);
    let base = use_hook(|| dom::next_id("popover"));
    use_context_provider(|| PopoverContext {
        open: state,
        trigger: Signal::new(format!("{base}-trigger")),
        content: Signal::new(format!("{base}-content")),
    });
    rsx! { {children} }
}

/// The button that opens and closes its popover.
#[component]
pub fn PopoverTrigger(
    /// Wraps the child (a `display: contents` span) instead of rendering a button.
    #[props(default)]
    as_child: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let popover = use_context::<PopoverContext>();
    let open = popover.open.get();
    if as_child {
        return rsx! {
        span {
            style: "display: contents;",
            id: "{popover.trigger}",
            "data-slot": "popover-trigger",
            "data-state": if open { "open" } else { "closed" },
            "aria-haspopup": "dialog",
            "aria-expanded": open,
            "aria-controls": "{popover.content}",
            class: merge("", &class),
            onclick: move |_| popover.open.set(!popover.open.peek()),
            ..attributes,
            {children}
        }
        };
    }
    rsx! {
        button {
            r#type: "button",
            id: "{popover.trigger}",
            "data-slot": "popover-trigger",
            "data-state": if open { "open" } else { "closed" },
            "aria-haspopup": "dialog",
            "aria-expanded": open,
            "aria-controls": "{popover.content}",
            class: merge("", &class),
            onclick: move |_| popover.open.set(!popover.open.peek()),
            ..attributes,
            {children}
        }
    }
}

/// Renders its children; the content is always placed against the trigger.
#[component]
pub fn PopoverAnchor(children: Element) -> Element {
    rsx! { {children} }
}

/// The popover's floating panel.
#[component]
pub fn PopoverContent(
    #[props(default = Side::Bottom)] side: Side,
    #[props(default = Align::Center)] align: Align,
    #[props(default = 4.0)] side_offset: f64,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let popover = use_context::<PopoverContext>();
    let placement = use_signal(|| None::<Placement>);
    if !popover.open.get() {
        return rsx! {};
    }
    let shown = placement().map_or(side, |at| at.side);
    let trigger = popover.trigger.peek().clone();
    let content = popover.content.peek().clone();
    rsx! {
        Positioner {
            anchor: Anchor::Element(trigger.clone()),
            content: content.clone(),
            side,
            align,
            offset: side_offset,
            placement,
            dismiss: move |_| popover.open.set(false),
            inside: vec![trigger, content.clone()],
        }
        div {
            id: "{content}",
            role: "dialog",
            "data-slot": "popover-content",
            "data-state": "open",
            "data-side": side_name(shown),
            "data-align": align_name(align),
            style: style(placement()),
            class: merge(
                "sh:z-50 sh:w-72 sh:rounded-md sh:border sh:bg-popover sh:p-4 sh:text-popover-foreground sh:shadow-md sh:outline-hidden sh:data-[side=bottom]:slide-in-from-top-2 sh:data-[side=left]:slide-in-from-right-2 sh:data-[side=right]:slide-in-from-left-2 sh:data-[side=top]:slide-in-from-bottom-2 sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=closed]:zoom-out-95 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0 sh:data-[state=open]:zoom-in-95",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// The popover's title and description.
#[component]
pub fn PopoverHeader(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { "data-slot": "popover-header", class: merge("sh:flex sh:flex-col sh:gap-1 sh:text-sm", &class), ..attributes, {children} }
    }
}

/// The popover's heading.
#[component]
pub fn PopoverTitle(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { "data-slot": "popover-title", class: merge("sh:font-medium", &class), ..attributes, {children} }
    }
}

/// The popover's supporting text.
#[component]
pub fn PopoverDescription(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        p { "data-slot": "popover-description", class: merge("sh:text-muted-foreground", &class), ..attributes, {children} }
    }
}
