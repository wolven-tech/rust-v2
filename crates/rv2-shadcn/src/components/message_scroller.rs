//! shadcn's `message-scroller`: a chat log that stays pinned to its newest
//! message unless the reader has scrolled up.
//!
//! The viewport tracks whether it is at the bottom on every scroll; an item
//! that mounts while pinned scrolls the viewport to the bottom. The button
//! shows while unpinned and jumps back.
//!
//! Port losses: `MessageScrollerItem`'s `scrollAnchor`, the visibility hooks
//! and the `start` direction of the button are not ported.

use dioxus::prelude::*;

use super::button::{ButtonSize, ButtonVariant, button_variants};
use crate::class::{join, merge};
use crate::dom;
use crate::icons::ArrowDownIcon;

/// Pixels from the bottom that still count as "at the bottom".
const PIN_SLACK: f64 = 8.0;

/// Whether a viewport scrolled to `top` with `height` content in a
/// `client_height` window is at its bottom.
pub fn is_pinned(top: f64, height: f64, client_height: f64) -> bool {
    top + client_height >= height - PIN_SLACK
}

#[derive(Clone, Copy)]
struct ScrollerContext {
    viewport: Signal<String>,
    pinned: Signal<bool>,
}

/// Shares one scroller's state with parts rendered outside it.
#[component]
pub fn MessageScrollerProvider(children: Element) -> Element {
    provide_scroller();
    rsx! { {children} }
}

fn provide_scroller() -> ScrollerContext {
    let existing = try_use_context::<ScrollerContext>();
    let viewport = use_signal(|| dom::next_id("message-scroller"));
    let pinned = use_signal(|| true);
    use_hook(move || {
        existing.unwrap_or_else(|| provide_context(ScrollerContext { viewport, pinned }))
    })
}

/// A chat log that follows new messages unless the reader scrolls up.
#[component]
pub fn MessageScroller(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    provide_scroller();
    rsx! {
        div {
            "data-slot": "message-scroller",
            class: merge(
                "sh:group/message-scroller sh:relative sh:flex sh:size-full sh:min-h-0 sh:flex-col sh:overflow-hidden",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// The scrolling element of a message scroller.
#[component]
pub fn MessageScrollerViewport(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut context = use_context::<ScrollerContext>();
    let id = context.viewport.peek().clone();
    let read = id.clone();
    rsx! {
        div {
            id: "{id}",
            "data-slot": "message-scroller-viewport",
            "data-pinned": (context.pinned)(),
            class: merge(
                "sh:size-full sh:min-h-0 sh:min-w-0 sh:scroll-fade-b sh:scrollbar-thin sh:overflow-y-auto sh:overscroll-contain sh:contain-content",
                &class,
            ),
            onscroll: move |_| {
                if let Some(metrics) = dom::scroll_metrics(&read) {
                    let now = is_pinned(metrics.top, metrics.height, metrics.client_height);
                    if *context.pinned.peek() != now {
                        context.pinned.set(now);
                    }
                }
            },
            ..attributes,
            {children}
        }
    }
}

/// The column of messages inside the viewport.
#[component]
pub fn MessageScrollerContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "message-scroller-content",
            class: merge("sh:flex sh:h-max sh:min-h-full sh:flex-col sh:gap-8", &class),
            ..attributes,
            {children}
        }
    }
}

/// One message in the log; mounting it while pinned scrolls to the bottom.
#[component]
pub fn MessageScrollerItem(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_context::<ScrollerContext>();
    rsx! {
        div {
            "data-slot": "message-scroller-item",
            class: merge(
                "sh:min-w-0 sh:shrink-0 sh:[contain-intrinsic-size:auto_10rem] sh:[content-visibility:auto]",
                &class,
            ),
            onmounted: move |_| {
                if *context.pinned.peek() {
                    dom::scroll_to_bottom(&context.viewport.peek());
                }
            },
            ..attributes,
            {children}
        }
    }
}

/// A floating button, shown while scrolled up, that jumps to the newest message.
#[component]
pub fn MessageScrollerButton(
    #[props(default = ButtonVariant::Secondary)] variant: ButtonVariant,
    #[props(default = ButtonSize::IconSm)] size: ButtonSize,
    #[props(default)] class: Option<String>,
    children: Option<Element>,
) -> Element {
    let mut context = use_context::<ScrollerContext>();
    let active = !(context.pinned)();
    rsx! {
        button {
            r#type: "button",
            "data-slot": "message-scroller-button",
            "data-direction": "end",
            "data-active": active,
            "data-variant": variant.as_str(),
            "data-size": size.as_str(),
            tabindex: if active { "0" } else { "-1" },
            class: merge(
                &join(&[
                    button_variants(variant, size).as_str(),
                    "sh:absolute sh:left-1/2 sh:-translate-x-1/2 sh:border-border sh:bg-background sh:text-foreground sh:transition-[translate,scale,opacity] sh:duration-200 sh:hover:bg-muted sh:hover:text-foreground sh:data-[active=false]:pointer-events-none sh:data-[active=false]:scale-95 sh:data-[active=false]:opacity-0 sh:data-[active=true]:translate-y-0 sh:data-[active=true]:scale-100 sh:data-[active=true]:opacity-100 sh:data-[direction=end]:bottom-4 sh:data-[direction=end]:data-[active=false]:translate-y-full",
                ]),
                &class,
            ),
            onclick: move |_| {
                dom::scroll_to_bottom(&context.viewport.peek());
                context.pinned.set(true);
            },
            match children {
                Some(children) => children,
                None => rsx! {
                    ArrowDownIcon {}
                    span { class: "sh:sr-only", "Scroll to end" }
                },
            }
        }
    }
}
