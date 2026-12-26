//! shadcn's `drawer` (`vaul`) on a native `<dialog>` opened with
//! `showModal()` ([`crate::primitives::modal`]), plus drag-to-dismiss: a
//! pointer drag on the panel towards its edge past [`DISMISS_RATIO`] of its
//! size closes it; a shorter drag springs back.
//!
//! Port losses: vaul's snap points, velocity-based dismissal, background
//! scaling and nested drawers are not ported.

use dioxus::prelude::*;

use crate::class::merge;
use crate::dom;
use crate::primitives::modal::{ModalButton, ModalContext, ModalFrame, use_modal};

/// The share of the panel's size a drag must cover to dismiss it.
pub const DISMISS_RATIO: f64 = 0.25;

/// Whether a drag of `moved` pixels towards the drawer's edge, on a panel of
/// `extent` pixels, dismisses it.
pub fn dismisses(moved: f64, extent: f64) -> bool {
    extent > 0.0 && moved / extent >= DISMISS_RATIO
}

/// A panel that slides in from an edge of the screen, bottom by default, and
/// closes when dragged back towards it.
#[component]
pub fn Drawer(
    /// Controlled when `Some`.
    #[props(default)]
    open: ReadSignal<Option<bool>>,
    #[props(default)] default_open: bool,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    use_modal("drawer", open, default_open, on_open_change);
    rsx! { {children} }
}

/// The button that opens its drawer.
#[component]
pub fn DrawerTrigger(
    /// Wraps the child (a `display: contents` span) instead of rendering a button.
    #[props(default)]
    as_child: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! { ModalButton { as_child, slot: "drawer-trigger", open: true, class, attributes, {children} } }
}

/// A button that closes its drawer.
#[component]
pub fn DrawerClose(
    /// Wraps the child (a `display: contents` span) instead of rendering a button.
    #[props(default)]
    as_child: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! { ModalButton { as_child, slot: "drawer-close", open: false, class, attributes, {children} } }
}

/// Renders its children in place; the drawer's top layer does the portal's job.
#[component]
pub fn DrawerPortal(children: Element) -> Element {
    rsx! { {children} }
}

/// The dimmed backdrop; [`DrawerContent`] draws its own, so this exists for parity.
#[component]
pub fn DrawerOverlay(#[props(default)] class: Option<String>) -> Element {
    rsx! { div { "data-slot": "drawer-overlay", class: merge("sh:fixed sh:inset-0 sh:z-50 sh:bg-overlay/50 sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0", &class) } }
}

/// The drawer's heading, its accessible name.
#[component]
pub fn DrawerTitle(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    let id = modal.ids.peek().title.clone();
    rsx! {
        h2 { id: "{id}", "data-slot": "drawer-title", class: merge("sh:font-semibold sh:text-foreground", &class), ..attributes, {children} }
    }
}

/// The drawer's supporting text, its accessible description.
#[component]
pub fn DrawerDescription(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    let id = modal.ids.peek().description.clone();
    rsx! {
        p { id: "{id}", "data-slot": "drawer-description", class: merge("sh:text-sm sh:text-muted-foreground", &class), ..attributes, {children} }
    }
}

/// The edge a drawer comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerDirection {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

impl DrawerDirection {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    /// Pixels moved towards this edge by a drag from `from` to `to`.
    pub fn toward_edge(self, from: (f64, f64), to: (f64, f64)) -> f64 {
        match self {
            Self::Bottom => to.1 - from.1,
            Self::Top => from.1 - to.1,
            Self::Right => to.0 - from.0,
            Self::Left => from.0 - to.0,
        }
    }
}

/// The drawer's panel, sliding from `direction`; drag it towards its edge to close.
#[component]
pub fn DrawerContent(
    #[props(default)] direction: DrawerDirection,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let modal = use_context::<ModalContext>();
    let id = use_hook(|| dom::next_id("drawer-panel"));
    let mut start = use_signal(|| None::<(f64, f64)>);
    let mut offset = use_signal(|| 0.0f64);
    let capture = id.clone();
    let measure = id.clone();
    let transform = match direction {
        DrawerDirection::Bottom => format!("transform: translateY({}px);", offset().max(0.0)),
        DrawerDirection::Top => format!("transform: translateY({}px);", -offset().max(0.0)),
        DrawerDirection::Right => format!("transform: translateX({}px);", offset().max(0.0)),
        DrawerDirection::Left => format!("transform: translateX({}px);", -offset().max(0.0)),
    };
    rsx! {
        ModalFrame { slot: "drawer", overlay_class: "sh:fixed sh:inset-0 sh:z-50 sh:bg-overlay/50 sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0",
            div {
                id: "{id}",
                "data-slot": "drawer-content",
                "data-state": "open",
                "data-vaul-drawer-direction": direction.as_str(),
                style: "{transform} touch-action: none;",
                class: merge(
                    "sh:group/drawer-content sh:fixed sh:z-50 sh:flex sh:h-auto sh:flex-col sh:bg-background sh:data-[vaul-drawer-direction=top]:inset-x-0 sh:data-[vaul-drawer-direction=top]:top-0 sh:data-[vaul-drawer-direction=top]:mb-24 sh:data-[vaul-drawer-direction=top]:max-h-[80vh] sh:data-[vaul-drawer-direction=top]:rounded-b-lg sh:data-[vaul-drawer-direction=top]:border-b sh:data-[vaul-drawer-direction=bottom]:inset-x-0 sh:data-[vaul-drawer-direction=bottom]:bottom-0 sh:data-[vaul-drawer-direction=bottom]:mt-24 sh:data-[vaul-drawer-direction=bottom]:max-h-[80vh] sh:data-[vaul-drawer-direction=bottom]:rounded-t-lg sh:data-[vaul-drawer-direction=bottom]:border-t sh:data-[vaul-drawer-direction=right]:inset-y-0 sh:data-[vaul-drawer-direction=right]:right-0 sh:data-[vaul-drawer-direction=right]:w-3/4 sh:data-[vaul-drawer-direction=right]:border-l sh:data-[vaul-drawer-direction=right]:sm:max-w-sm sh:data-[vaul-drawer-direction=left]:inset-y-0 sh:data-[vaul-drawer-direction=left]:left-0 sh:data-[vaul-drawer-direction=left]:w-3/4 sh:data-[vaul-drawer-direction=left]:border-r sh:data-[vaul-drawer-direction=left]:sm:max-w-sm",
                    &class,
                ),
                onpointerdown: move |event: PointerEvent| {
                    let point = event.client_coordinates();
                    start.set(Some((point.x, point.y)));
                    dom::set_pointer_capture(&capture, event.pointer_id());
                },
                onpointermove: move |event: PointerEvent| {
                    if let Some(from) = start() {
                        let point = event.client_coordinates();
                        offset.set(direction.toward_edge(from, (point.x, point.y)));
                    }
                },
                onpointerup: move |_| {
                    let extent = dom::rect(&measure).map_or(0.0, |rect| match direction {
                        DrawerDirection::Top | DrawerDirection::Bottom => rect.height,
                        _ => rect.width,
                    });
                    if start().is_some() && dismisses(offset(), extent) {
                        modal.set_open(false);
                    }
                    start.set(None);
                    offset.set(0.0);
                },
                ..attributes,
                div { class: "sh:mx-auto sh:mt-4 sh:hidden sh:h-2 sh:w-[100px] sh:shrink-0 sh:rounded-full sh:bg-muted sh:group-data-[vaul-drawer-direction=bottom]/drawer-content:block" }
                {children}
            }
        }
    }
}

/// The drawer's title and description.
#[component]
pub fn DrawerHeader(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "drawer-header",
            class: merge("sh:flex sh:flex-col sh:gap-0.5 sh:p-4 sh:group-data-[vaul-drawer-direction=bottom]/drawer-content:text-center sh:group-data-[vaul-drawer-direction=top]/drawer-content:text-center sh:md:gap-1.5 sh:md:text-left", &class),
            ..attributes,
            {children}
        }
    }
}

/// The drawer's bottom actions.
#[component]
pub fn DrawerFooter(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "drawer-footer",
            class: merge("sh:mt-auto sh:flex sh:flex-col sh:gap-2 sh:p-4", &class),
            ..attributes,
            {children}
        }
    }
}
