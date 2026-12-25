//! The modal shared by Dialog, AlertDialog, Sheet and Drawer: a `<dialog>`
//! opened with `showModal()` through web-sys (ADR 006, behaviour). The
//! browser traps focus, makes the page inert, closes on Escape (the `cancel`
//! event, routed back into the open state) and returns focus to the element
//! focused before the open.
//!
//! The `<dialog>` is a transparent full-window frame; the overlay and the
//! styled content are ordinary children inside it, so shadcn's classes apply
//! to them unchanged.

use dioxus::prelude::*;

use super::state::{Controllable, use_controllable};
use crate::class::merge;
use crate::dom;

/// The open state and ids of one modal.
#[derive(Clone, Copy)]
pub struct ModalContext {
    pub open: Controllable<bool>,
    pub ids: Signal<ModalIds>,
}

/// The DOM ids a modal's parts point at each other with.
#[derive(Clone, Debug, PartialEq)]
pub struct ModalIds {
    pub dialog: String,
    pub title: String,
    pub description: String,
}

impl ModalContext {
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    pub fn set_open(&self, open: bool) {
        self.open.set(open);
    }
}

/// Provides a modal's context; `stem` names its ids.
pub fn use_modal(
    stem: &'static str,
    open: ReadSignal<Option<bool>>,
    default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
) -> ModalContext {
    let state = use_controllable(open, move || default_open, on_open_change);
    let ids = use_signal(|| {
        let base = dom::next_id(stem);
        ModalIds {
            dialog: format!("{base}-content"),
            title: format!("{base}-title"),
            description: format!("{base}-description"),
        }
    });
    use_context_provider(|| ModalContext { open: state, ids })
}

/// The `data-state` value for `open`.
pub fn state_name(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

/// The frame style: the `<dialog>` covers the window and draws nothing itself.
pub const FRAME_STYLE: &str = "position: fixed; inset: 0; width: 100%; height: 100%; max-width: none; max-height: none; margin: 0; padding: 0; border: 0; background: transparent; overflow: visible; color: inherit;";

/// The `<dialog>` element of a modal, kept in step with the open state.
#[component]
pub fn ModalFrame(
    slot: &'static str,
    /// `alertdialog` for an AlertDialog, else `dialog`.
    #[props(default = "dialog")]
    role: &'static str,
    /// Closing on a click on the overlay (not for an AlertDialog).
    #[props(default = true)]
    dismiss_on_overlay: bool,
    overlay_class: String,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    let ids = modal.ids.peek().clone();
    let open = modal.is_open();
    let dialog_id = ids.dialog.clone();
    use_effect(move || {
        if modal.open.get() {
            dom::show_modal(&dialog_id);
        } else {
            dom::close_dialog(&dialog_id);
        }
    });
    rsx! {
        dialog {
            id: "{ids.dialog}",
            role,
            "aria-modal": "true",
            "aria-labelledby": "{ids.title}",
            "aria-describedby": "{ids.description}",
            "data-slot": slot,
            "data-state": state_name(open),
            style: FRAME_STYLE,
            oncancel: move |event| {
                event.prevent_default();
                modal.set_open(false);
            },
            if open {
                div {
                    "data-slot": "{slot}-overlay",
                    "data-state": "open",
                    class: overlay_class,
                    onclick: move |_| {
                        if dismiss_on_overlay {
                            modal.set_open(false);
                        }
                    },
                }
                {children}
            }
        }
    }
}

/// A button that opens or closes the nearest modal, styled by the caller.
#[component]
pub fn ModalButton(
    slot: &'static str,
    open: bool,
    #[props(default)] as_child: bool,
    #[props(default)] class: Option<String>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    let ids = modal.ids.peek().clone();
    let expanded = modal.is_open();
    if as_child {
        return rsx! {
        span {
            style: "display: contents;",
            "data-slot": slot,
            "data-state": state_name(expanded),
            "aria-haspopup": open.then_some("dialog"),
            "aria-expanded": open.then_some(expanded),
            "aria-controls": open.then_some(ids.dialog.clone()),
            class: merge("", &class),
            onclick: move |_| modal.set_open(open),
            ..attributes,
            {children}
        }
        };
    }
    rsx! {
        button {
            r#type: "button",
            "data-slot": slot,
            "data-state": state_name(expanded),
            "aria-haspopup": open.then_some("dialog"),
            "aria-expanded": open.then_some(expanded),
            "aria-controls": open.then_some(ids.dialog.clone()),
            class: merge("", &class),
            onclick: move |_| modal.set_open(open),
            ..attributes,
            {children}
        }
    }
}
