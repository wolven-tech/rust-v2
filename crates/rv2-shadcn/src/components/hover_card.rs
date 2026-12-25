//! shadcn's `hover-card` (Radix HoverCard): a preview card that opens after
//! the pointer rests on a link and closes after it leaves both.
//!
//! The open and close delays are `setTimeout`s held in one slot, so a newer
//! one replaces the older one and unmounting clears whatever is pending (ADR
//! 006, S7).
//!
//! Port losses: as Radix, touch devices get no hover card.

use dioxus::prelude::*;

use crate::class::merge;
use crate::dom::{self, Slot, Timeout};
pub use crate::primitives::floating::{Align, Side};
use crate::primitives::floating::{Anchor, Placement, Positioner, align_name, side_name, style};
use crate::primitives::state::{Controllable, use_controllable};

#[derive(Clone)]
struct HoverContext {
    open: Controllable<bool>,
    trigger: Signal<String>,
    content: Signal<String>,
    timer: Slot<Timeout>,
    open_delay: u32,
    close_delay: u32,
}

impl HoverContext {
    fn schedule(&self, open: bool) {
        let state = self.open;
        let delay = if open {
            self.open_delay
        } else {
            self.close_delay
        };
        *self.timer.borrow_mut() = Some(dom::timeout(delay, move || state.set(open)));
    }

    fn cancel(&self) {
        self.timer.borrow_mut().take();
    }
}

/// A preview card for a link, shown on hover.
#[component]
pub fn HoverCard(
    /// Controlled when `Some`.
    #[props(default)]
    open: ReadSignal<Option<bool>>,
    #[props(default)] default_open: bool,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    #[props(default = 700)] open_delay: u32,
    #[props(default = 300)] close_delay: u32,
    children: Element,
) -> Element {
    let state = use_controllable(open, move || default_open, on_open_change);
    let base = use_hook(|| dom::next_id("hover-card"));
    let timer: Slot<Timeout> = dom::use_slot();
    use_context_provider(|| HoverContext {
        open: state,
        trigger: Signal::new(format!("{base}-trigger")),
        content: Signal::new(format!("{base}-content")),
        timer,
        open_delay,
        close_delay,
    });
    rsx! { {children} }
}

/// The link the card previews.
#[component]
pub fn HoverCardTrigger(
    #[props(default)] href: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let card = use_context::<HoverContext>();
    let open = card.open.get();
    let (enter, leave, focus, blur) = (card.clone(), card.clone(), card.clone(), card.clone());
    rsx! {
        a {
            id: "{card.trigger}",
            href,
            "data-slot": "hover-card-trigger",
            "data-state": if open { "open" } else { "closed" },
            class: merge("", &class),
            onmouseenter: move |_| enter.schedule(true),
            onmouseleave: move |_| leave.schedule(false),
            onfocus: move |_| focus.schedule(true),
            onblur: move |_| blur.schedule(false),
            ..attributes,
            {children}
        }
    }
}

/// The hover card's floating panel.
#[component]
pub fn HoverCardContent(
    #[props(default = Side::Bottom)] side: Side,
    #[props(default = Align::Center)] align: Align,
    #[props(default = 4.0)] side_offset: f64,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let card = use_context::<HoverContext>();
    let placement = use_signal(|| None::<Placement>);
    if !card.open.get() {
        return rsx! {};
    }
    let shown = placement().map_or(side, |at| at.side);
    let trigger = card.trigger.peek().clone();
    let content = card.content.peek().clone();
    let state = card.open;
    let (stay, go) = (card.clone(), card.clone());
    rsx! {
        Positioner {
            anchor: Anchor::Element(trigger),
            content: content.clone(),
            side,
            align,
            offset: side_offset,
            placement,
            dismiss: move |_| state.set(false),
        }
        div {
            id: "{content}",
            "data-slot": "hover-card-content",
            "data-state": "open",
            "data-side": side_name(shown),
            "data-align": align_name(align),
            style: style(placement()),
            class: merge(
                "sh:z-50 sh:w-64 sh:rounded-md sh:border sh:bg-popover sh:p-4 sh:text-popover-foreground sh:shadow-md sh:outline-hidden sh:data-[side=bottom]:slide-in-from-top-2 sh:data-[side=left]:slide-in-from-right-2 sh:data-[side=right]:slide-in-from-left-2 sh:data-[side=top]:slide-in-from-bottom-2 sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=closed]:zoom-out-95 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0 sh:data-[state=open]:zoom-in-95",
                &class,
            ),
            onmouseenter: move |_| stay.cancel(),
            onmouseleave: move |_| go.schedule(false),
            ..attributes,
            {children}
        }
    }
}
