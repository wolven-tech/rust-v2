//! shadcn's `sheet` (Radix Dialog as a side panel) on a native `<dialog>`
//! opened with `showModal()` ([`crate::primitives::modal`]).
//!
//! Port losses: as [`super::dialog`].

use dioxus::prelude::*;

use crate::class::{join, merge};
use crate::icons::XIcon;
use crate::primitives::modal::{ModalButton, ModalContext, ModalFrame, use_modal};

/// A side panel that slides over the page from one edge and holds focus until
/// it is closed.
#[component]
pub fn Sheet(
    /// Controlled when `Some`.
    #[props(default)]
    open: ReadSignal<Option<bool>>,
    #[props(default)] default_open: bool,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    use_modal("sheet", open, default_open, on_open_change);
    rsx! { {children} }
}

/// The button that opens its sheet.
#[component]
pub fn SheetTrigger(
    /// Wraps the child (a `display: contents` span) instead of rendering a button.
    #[props(default)]
    as_child: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! { ModalButton { as_child, slot: "sheet-trigger", open: true, class, attributes, {children} } }
}

/// A button that closes its sheet.
#[component]
pub fn SheetClose(
    /// Wraps the child (a `display: contents` span) instead of rendering a button.
    #[props(default)]
    as_child: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! { ModalButton { as_child, slot: "sheet-close", open: false, class, attributes, {children} } }
}

/// Renders its children in place; the sheet's top layer does the portal's job.
#[component]
pub fn SheetPortal(children: Element) -> Element {
    rsx! { {children} }
}

/// The dimmed backdrop; [`SheetContent`] draws its own, so this exists for parity.
#[component]
pub fn SheetOverlay(#[props(default)] class: Option<String>) -> Element {
    rsx! { div { "data-slot": "sheet-overlay", class: merge("sh:fixed sh:inset-0 sh:z-50 sh:bg-overlay/50 sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0", &class) } }
}

/// The sheet's heading, its accessible name.
#[component]
pub fn SheetTitle(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    let id = modal.ids.peek().title.clone();
    rsx! {
        h2 { id: "{id}", "data-slot": "sheet-title", class: merge("sh:font-semibold sh:text-foreground", &class), ..attributes, {children} }
    }
}

/// The sheet's supporting text, its accessible description.
#[component]
pub fn SheetDescription(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    let id = modal.ids.peek().description.clone();
    rsx! {
        p { id: "{id}", "data-slot": "sheet-description", class: merge("sh:text-sm sh:text-muted-foreground", &class), ..attributes, {children} }
    }
}

/// The edge a sheet slides in from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetSide {
    Top,
    #[default]
    Right,
    Bottom,
    Left,
}

impl SheetSide {
    fn class(self) -> &'static str {
        match self {
            Self::Right => {
                "sh:inset-y-0 sh:right-0 sh:h-full sh:w-3/4 sh:border-l sh:data-[state=closed]:slide-out-to-right sh:data-[state=open]:slide-in-from-right sh:sm:max-w-sm"
            }
            Self::Left => {
                "sh:inset-y-0 sh:left-0 sh:h-full sh:w-3/4 sh:border-r sh:data-[state=closed]:slide-out-to-left sh:data-[state=open]:slide-in-from-left sh:sm:max-w-sm"
            }
            Self::Top => {
                "sh:inset-x-0 sh:top-0 sh:h-auto sh:border-b sh:data-[state=closed]:slide-out-to-top sh:data-[state=open]:slide-in-from-top"
            }
            Self::Bottom => {
                "sh:inset-x-0 sh:bottom-0 sh:h-auto sh:border-t sh:data-[state=closed]:slide-out-to-bottom sh:data-[state=open]:slide-in-from-bottom"
            }
        }
    }
}

/// The sheet's panel, docked to `side`.
#[component]
pub fn SheetContent(
    #[props(default)] side: SheetSide,
    #[props(default = true)] show_close_button: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    rsx! {
        ModalFrame { slot: "sheet", overlay_class: "sh:fixed sh:inset-0 sh:z-50 sh:bg-overlay/50 sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0",
            div {
                "data-slot": "sheet-content",
                "data-state": "open",
                class: merge(
                    &join(&[
                        "sh:fixed sh:z-50 sh:flex sh:flex-col sh:gap-4 sh:bg-background sh:shadow-lg sh:transition sh:ease-in-out sh:data-[state=closed]:animate-out sh:data-[state=closed]:duration-300 sh:data-[state=open]:animate-in sh:data-[state=open]:duration-500",
                        side.class(),
                    ]),
                    &class,
                ),
                ..attributes,
                {children}
                if show_close_button {
                    button {
                        r#type: "button",
                        "data-slot": "sheet-close",
                        "data-state": "open",
                        class: "sh:absolute sh:top-4 sh:right-4 sh:rounded-xs sh:opacity-70 sh:ring-offset-background sh:transition-opacity sh:hover:opacity-100 sh:focus:ring-2 sh:focus:ring-ring sh:focus:ring-offset-2 sh:focus:outline-hidden sh:disabled:pointer-events-none sh:data-[state=open]:bg-secondary",
                        onclick: move |_| modal.set_open(false),
                        XIcon { class: "sh:size-4" }
                        span { class: "sh:sr-only", "Close" }
                    }
                }
            }
        }
    }
}

/// The sheet's title and description.
#[component]
pub fn SheetHeader(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "sheet-header",
            class: merge("sh:flex sh:flex-col sh:gap-1.5 sh:p-4", &class),
            ..attributes,
            {children}
        }
    }
}

/// The sheet's bottom actions.
#[component]
pub fn SheetFooter(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "sheet-footer",
            class: merge("sh:mt-auto sh:flex sh:flex-col sh:gap-2 sh:p-4", &class),
            ..attributes,
            {children}
        }
    }
}
