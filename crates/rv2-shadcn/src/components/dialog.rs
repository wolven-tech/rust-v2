//! shadcn's `dialog` (Radix Dialog) on a native `<dialog>` opened with
//! `showModal()` ([`crate::primitives::modal`]).
//!
//! Port losses: `DialogPortal` renders in place (the top layer already lifts
//! the dialog above the page); the close animation does not play because the
//! content unmounts at once.

use dioxus::prelude::*;

use super::button::{Button, ButtonVariant};
use crate::class::merge;
use crate::icons::XIcon;
use crate::primitives::modal::{ModalButton, ModalContext, ModalFrame, use_modal};

/// A window over the page that holds focus until it is closed.
#[component]
pub fn Dialog(
    /// Controlled when `Some`.
    #[props(default)]
    open: ReadSignal<Option<bool>>,
    #[props(default)] default_open: bool,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    use_modal("dialog", open, default_open, on_open_change);
    rsx! { {children} }
}

/// The button that opens its dialog.
#[component]
pub fn DialogTrigger(
    /// Wraps the child (a `display: contents` span) instead of rendering a button.
    #[props(default)]
    as_child: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! { ModalButton { as_child, slot: "dialog-trigger", open: true, class, attributes, {children} } }
}

/// A button that closes its dialog.
#[component]
pub fn DialogClose(
    /// Wraps the child (a `display: contents` span) instead of rendering a button.
    #[props(default)]
    as_child: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! { ModalButton { as_child, slot: "dialog-close", open: false, class, attributes, {children} } }
}

/// Renders its children in place; the dialog's top layer does the portal's job.
#[component]
pub fn DialogPortal(children: Element) -> Element {
    rsx! { {children} }
}

/// The dimmed backdrop; [`DialogContent`] draws its own, so this exists for parity.
#[component]
pub fn DialogOverlay(#[props(default)] class: Option<String>) -> Element {
    rsx! { div { "data-slot": "dialog-overlay", class: merge("sh:fixed sh:inset-0 sh:z-50 sh:bg-overlay/50 sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0", &class) } }
}

/// The dialog's panel: centred, with a close button unless `show_close_button` is off.
#[component]
pub fn DialogContent(
    #[props(default = true)] show_close_button: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    rsx! {
        ModalFrame { slot: "dialog", overlay_class: "sh:fixed sh:inset-0 sh:z-50 sh:bg-overlay/50 sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0",
            div {
                "data-slot": "dialog-content",
                "data-state": "open",
                class: merge(
                    "sh:fixed sh:top-[50%] sh:left-[50%] sh:z-50 sh:grid sh:w-full sh:max-w-[calc(100%-2rem)] sh:translate-x-[-50%] sh:translate-y-[-50%] sh:gap-4 sh:rounded-lg sh:border sh:bg-background sh:p-6 sh:shadow-lg sh:duration-200 sh:outline-none sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=closed]:zoom-out-95 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0 sh:data-[state=open]:zoom-in-95 sh:sm:max-w-lg",
                    &class,
                ),
                ..attributes,
                {children}
                if show_close_button {
                    button {
                        r#type: "button",
                        "data-slot": "dialog-close",
                        "data-state": "open",
                        class: "sh:absolute sh:top-4 sh:right-4 sh:rounded-xs sh:opacity-70 sh:ring-offset-background sh:transition-opacity sh:hover:opacity-100 sh:focus:ring-2 sh:focus:ring-ring sh:focus:ring-offset-2 sh:focus:outline-hidden sh:disabled:pointer-events-none sh:data-[state=open]:bg-accent sh:data-[state=open]:text-muted-foreground sh:[&_svg]:pointer-events-none sh:[&_svg]:shrink-0 sh:[&_svg:not([class*='size-'])]:size-4",
                        onclick: move |_| modal.set_open(false),
                        XIcon {}
                        span { class: "sh:sr-only", "Close" }
                    }
                }
            }
        }
    }
}

/// The dialog's title and description.
#[component]
pub fn DialogHeader(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "dialog-header",
            class: merge("sh:flex sh:flex-col sh:gap-2 sh:text-center sh:sm:text-left", &class),
            ..attributes,
            {children}
        }
    }
}

/// The dialog's action row, with an outline Close button when asked.
#[component]
pub fn DialogFooter(
    #[props(default)] show_close_button: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    rsx! {
        div {
            "data-slot": "dialog-footer",
            class: merge("sh:flex sh:flex-col-reverse sh:gap-2 sh:sm:flex-row sh:sm:justify-end", &class),
            ..attributes,
            {children}
            if show_close_button {
                Button { variant: ButtonVariant::Outline, onclick: move |_| modal.set_open(false), "Close" }
            }
        }
    }
}

/// The dialog's heading, its accessible name.
#[component]
pub fn DialogTitle(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    let id = modal.ids.peek().title.clone();
    rsx! {
        h2 { id: "{id}", "data-slot": "dialog-title", class: merge("sh:text-lg sh:leading-none sh:font-semibold", &class), ..attributes, {children} }
    }
}

/// The dialog's supporting text, its accessible description.
#[component]
pub fn DialogDescription(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    let id = modal.ids.peek().description.clone();
    rsx! {
        p { id: "{id}", "data-slot": "dialog-description", class: merge("sh:text-sm sh:text-muted-foreground", &class), ..attributes, {children} }
    }
}
