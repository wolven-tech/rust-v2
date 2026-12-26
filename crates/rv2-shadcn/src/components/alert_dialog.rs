//! shadcn's `alert-dialog` (Radix AlertDialog): a `role="alertdialog"` modal
//! that a click on the overlay does not close.
//!
//! Port losses: as [`super::dialog`].

use dioxus::prelude::*;

use super::button::{ButtonSize, ButtonVariant, button_variants};
use crate::class::merge;
use crate::primitives::modal::{ModalButton, ModalContext, ModalFrame, use_modal};

/// A modal that interrupts to confirm or cancel a consequential action.
#[component]
pub fn AlertDialog(
    /// Controlled when `Some`.
    #[props(default)]
    open: ReadSignal<Option<bool>>,
    #[props(default)] default_open: bool,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    use_modal("alert-dialog", open, default_open, on_open_change);
    rsx! { {children} }
}

/// The button that opens its alert dialog.
#[component]
pub fn AlertDialogTrigger(
    /// Wraps the child (a `display: contents` span) instead of rendering a button.
    #[props(default)]
    as_child: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! { ModalButton { as_child, slot: "alert-dialog-trigger", open: true, class, attributes, {children} } }
}

/// Renders its children in place.
#[component]
pub fn AlertDialogPortal(children: Element) -> Element {
    rsx! { {children} }
}

/// The dimmed backdrop, for parity; [`AlertDialogContent`] draws its own.
#[component]
pub fn AlertDialogOverlay(#[props(default)] class: Option<String>) -> Element {
    rsx! { div { "data-slot": "alert-dialog-overlay", class: merge("sh:fixed sh:inset-0 sh:z-50 sh:bg-overlay/50 sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0", &class) } }
}

/// `size` of [`AlertDialogContent`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertDialogSize {
    #[default]
    Default,
    Sm,
}

/// The alert dialog's panel.
#[component]
pub fn AlertDialogContent(
    #[props(default)] size: AlertDialogSize,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let size = match size {
        AlertDialogSize::Default => "default",
        AlertDialogSize::Sm => "sm",
    };
    rsx! {
        ModalFrame { slot: "alert-dialog", role: "alertdialog", dismiss_on_overlay: false, overlay_class: "sh:fixed sh:inset-0 sh:z-50 sh:bg-overlay/50 sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0",
            div {
                "data-slot": "alert-dialog-content",
                "data-state": "open",
                "data-size": size,
                class: merge(
                    "sh:group/alert-dialog-content sh:fixed sh:top-[50%] sh:left-[50%] sh:z-50 sh:grid sh:w-full sh:max-w-[calc(100%-2rem)] sh:translate-x-[-50%] sh:translate-y-[-50%] sh:gap-4 sh:rounded-lg sh:border sh:bg-background sh:p-6 sh:shadow-lg sh:duration-200 sh:data-[size=sm]:max-w-xs sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=closed]:zoom-out-95 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0 sh:data-[state=open]:zoom-in-95 sh:data-[size=default]:sm:max-w-lg",
                    &class,
                ),
                ..attributes,
                {children}
            }
        }
    }
}

/// The alert dialog's media, title and description.
#[component]
pub fn AlertDialogHeader(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "alert-dialog-header",
            class: merge("sh:grid sh:grid-rows-[auto_1fr] sh:place-items-center sh:gap-1.5 sh:text-center sh:has-data-[slot=alert-dialog-media]:grid-rows-[auto_auto_1fr] sh:has-data-[slot=alert-dialog-media]:gap-x-6 sh:sm:group-data-[size=default]/alert-dialog-content:place-items-start sh:sm:group-data-[size=default]/alert-dialog-content:text-left sh:sm:group-data-[size=default]/alert-dialog-content:has-data-[slot=alert-dialog-media]:grid-rows-[auto_1fr]", &class),
            ..attributes,
            {children}
        }
    }
}

/// The alert dialog's cancel and action buttons.
#[component]
pub fn AlertDialogFooter(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "alert-dialog-footer",
            class: merge("sh:flex sh:flex-col-reverse sh:gap-2 sh:group-data-[size=sm]/alert-dialog-content:grid sh:group-data-[size=sm]/alert-dialog-content:grid-cols-2 sh:sm:flex-row sh:sm:justify-end", &class),
            ..attributes,
            {children}
        }
    }
}

/// The alert dialog's heading.
#[component]
pub fn AlertDialogTitle(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    let id = modal.ids.peek().title.clone();
    rsx! {
        h2 { id: "{id}", "data-slot": "alert-dialog-title", class: merge("sh:text-lg sh:font-semibold sh:sm:group-data-[size=default]/alert-dialog-content:group-has-data-[slot=alert-dialog-media]/alert-dialog-content:col-start-2", &class), ..attributes, {children} }
    }
}

/// What the action will do.
#[component]
pub fn AlertDialogDescription(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    let id = modal.ids.peek().description.clone();
    rsx! {
        p { id: "{id}", "data-slot": "alert-dialog-description", class: merge("sh:text-sm sh:text-muted-foreground", &class), ..attributes, {children} }
    }
}

/// An icon above the alert dialog's title.
#[component]
pub fn AlertDialogMedia(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "alert-dialog-media",
            class: merge("sh:mb-2 sh:inline-flex sh:size-16 sh:items-center sh:justify-center sh:rounded-md sh:bg-muted sh:sm:group-data-[size=default]/alert-dialog-content:row-span-2 sh:*:[svg:not([class*='size-'])]:size-8", &class),
            ..attributes,
            {children}
        }
    }
}

/// The button that confirms the action and closes.
#[component]
pub fn AlertDialogAction(
    #[props(default = ButtonVariant::Default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(default)] class: Option<String>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    rsx! {
        button {
            r#type: "button",
            "data-slot": "alert-dialog-action",
            class: merge(&button_variants(variant, size), &class),
            onclick: move |event| {
                if let Some(handler) = onclick {
                    handler.call(event);
                }
                modal.set_open(false);
            },
            ..attributes,
            {children}
        }
    }
}

/// The button that dismisses the dialog without acting.
#[component]
pub fn AlertDialogCancel(
    #[props(default = ButtonVariant::Outline)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(default)] class: Option<String>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    rsx! {
        button {
            r#type: "button",
            "data-slot": "alert-dialog-cancel",
            class: merge(&button_variants(variant, size), &class),
            onclick: move |event| {
                if let Some(handler) = onclick {
                    handler.call(event);
                }
                modal.set_open(false);
            },
            ..attributes,
            {children}
        }
    }
}
