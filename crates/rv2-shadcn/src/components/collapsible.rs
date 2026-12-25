//! shadcn's `collapsible` (Radix Collapsible).
//!
//! Port losses: `CollapsibleTrigger`'s `asChild` is not ported; the trigger
//! is a plain button that takes the caller's classes.

use dioxus::prelude::*;

use crate::class::merge;
use crate::dom;
use crate::primitives::state::{Controllable, use_controllable};

#[derive(Clone, Copy)]
struct CollapsibleContext {
    open: Controllable<bool>,
    disabled: bool,
    content_id: Signal<String>,
}

/// A section whose content shows and hides under a trigger.
#[component]
pub fn Collapsible(
    /// Controlled when `Some`.
    #[props(default)]
    open: ReadSignal<Option<bool>>,
    #[props(default)] default_open: bool,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let state = use_controllable(open, move || default_open, on_open_change);
    let content_id = use_signal(|| dom::next_id("collapsible"));
    use_context_provider(|| CollapsibleContext {
        open: state,
        disabled,
        content_id,
    });
    let is_open = state.get();
    rsx! {
        div {
            "data-slot": "collapsible",
            "data-state": if is_open { "open" } else { "closed" },
            "data-disabled": disabled.then_some(""),
            class: merge("", &class),
            ..attributes,
            {children}
        }
    }
}

/// The button that opens and closes its collapsible.
#[component]
pub fn CollapsibleTrigger(
    /// Wraps the child (a `display: contents` span) instead of rendering a button.
    #[props(default)]
    as_child: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_context::<CollapsibleContext>();
    let is_open = context.open.get();
    if as_child {
        return rsx! {
        span {
            style: "display: contents;",
            "data-slot": "collapsible-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            "aria-expanded": is_open,
            "aria-controls": "{context.content_id}",
                        class: merge("", &class),
            onclick: move |_| context.open.set(!context.open.peek()),
            ..attributes,
            {children}
        }
        };
    }
    rsx! {
        button {
            r#type: "button",
            "data-slot": "collapsible-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            "aria-expanded": is_open,
            "aria-controls": "{context.content_id}",
            disabled: context.disabled,
            class: merge("", &class),
            onclick: move |_| context.open.set(!context.open.peek()),
            ..attributes,
            {children}
        }
    }
}

/// What a collapsible shows while open.
#[component]
pub fn CollapsibleContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_context::<CollapsibleContext>();
    let is_open = context.open.get();
    rsx! {
        div {
            id: "{context.content_id}",
            "data-slot": "collapsible-content",
            "data-state": if is_open { "open" } else { "closed" },
            hidden: !is_open,
            class: merge("", &class),
            ..attributes,
            {children}
        }
    }
}

/// Whether the nearest collapsible is open, for parts that restyle with it.
pub fn use_collapsible_open() -> Option<bool> {
    try_use_context::<CollapsibleContext>().map(|context| context.open.get())
}

/// Toggles the nearest collapsible, for a custom trigger.
pub fn toggle_collapsible() {
    if let Some(context) = try_consume_context::<CollapsibleContext>() {
        context.open.set(!context.open.peek());
    }
}
