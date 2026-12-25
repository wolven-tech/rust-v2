//! shadcn's `carousel` (`embla-carousel-react`).
//!
//! The track is a CSS scroll-snap container; previous and next scroll it by
//! one slide (`scroll_by`, smooth), and ArrowLeft/ArrowRight on the carousel
//! do the same. Whether each button is enabled is read from the track's
//! scroll position on every scroll.
//!
//! Port losses: Embla's options, plugins (autoplay), `setApi`, loop mode and
//! drag physics are not ported; swiping uses the browser's own scrolling.

use dioxus::prelude::*;

use super::button::{ButtonSize, ButtonVariant, button_variants};
pub use super::orientation::Orientation;
use crate::class::{join, merge};
use crate::dom;
use crate::icons::{ArrowLeftIcon, ArrowRightIcon};

#[derive(Clone, Copy)]
struct CarouselContext {
    track: Signal<String>,
    orientation: Orientation,
    can_prev: Signal<bool>,
    can_next: Signal<bool>,
}

impl CarouselContext {
    fn scroll(self, forward: bool) {
        let id = self.track.peek().clone();
        let Some(metrics) = dom::scroll_metrics(&id) else {
            return;
        };
        let sign = if forward { 1.0 } else { -1.0 };
        match self.orientation {
            Orientation::Horizontal => dom::scroll_by(&id, sign * metrics.client_width, 0.0),
            Orientation::Vertical => dom::scroll_by(&id, 0.0, sign * metrics.client_height),
        }
    }

    fn refresh(mut self) {
        if let Some(metrics) = dom::scroll_metrics(&self.track.peek()) {
            let (at, extent, window) = match self.orientation {
                Orientation::Horizontal => (metrics.left, metrics.width, metrics.client_width),
                Orientation::Vertical => (metrics.top, metrics.height, metrics.client_height),
            };
            self.can_prev.set(at > 1.0);
            self.can_next.set(at + window < extent - 1.0);
        }
    }
}

/// A row of slides shown one view at a time, with previous and next buttons.
#[component]
pub fn Carousel(
    #[props(default)] orientation: Orientation,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_context_provider(|| CarouselContext {
        track: Signal::new(dom::next_id("carousel")),
        orientation,
        can_prev: Signal::new(false),
        can_next: Signal::new(true),
    });
    rsx! {
        div {
            role: "region",
            "aria-roledescription": "carousel",
            "data-slot": "carousel",
            class: merge("sh:relative", &class),
            onkeydown: move |event: KeyboardEvent| match event.key().to_string().as_str() {
                "ArrowLeft" => {
                    event.prevent_default();
                    context.scroll(false);
                }
                "ArrowRight" => {
                    event.prevent_default();
                    context.scroll(true);
                }
                _ => {}
            },
            ..attributes,
            {children}
        }
    }
}

/// The scrolling track that holds the slides.
#[component]
pub fn CarouselContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_context::<CarouselContext>();
    let horizontal = context.orientation == Orientation::Horizontal;
    let snap = if horizontal {
        "overflow-x: auto; overflow-y: hidden; scroll-snap-type: x mandatory; scrollbar-width: none;"
    } else {
        "overflow-y: auto; overflow-x: hidden; scroll-snap-type: y mandatory; scrollbar-width: none;"
    };
    rsx! {
        div {
            id: "{context.track}",
            "data-slot": "carousel-content",
            style: "{snap}",
            onscroll: move |_| context.refresh(),
            onmounted: move |_| context.refresh(),
            div {
                class: merge(
                    &join(&["sh:flex", if horizontal { "sh:-ml-4" } else { "sh:-mt-4 sh:flex-col" }]),
                    &class,
                ),
                ..attributes,
                {children}
            }
        }
    }
}

/// One slide of a carousel.
#[component]
pub fn CarouselItem(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_context::<CarouselContext>();
    let horizontal = context.orientation == Orientation::Horizontal;
    rsx! {
        div {
            role: "group",
            "aria-roledescription": "slide",
            "data-slot": "carousel-item",
            style: "scroll-snap-align: start;",
            class: merge(
                &join(&["sh:min-w-0 sh:shrink-0 sh:grow-0 sh:basis-full", if horizontal { "sh:pl-4" } else { "sh:pt-4" }]),
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

fn nav_class(previous: bool, horizontal: bool) -> &'static str {
    match (previous, horizontal) {
        (true, true) => {
            "sh:absolute sh:size-8 sh:rounded-full sh:top-1/2 sh:-left-12 sh:-translate-y-1/2"
        }
        (true, false) => {
            "sh:absolute sh:size-8 sh:rounded-full sh:-top-12 sh:left-1/2 sh:-translate-x-1/2 sh:rotate-90"
        }
        (false, true) => {
            "sh:absolute sh:size-8 sh:rounded-full sh:top-1/2 sh:-right-12 sh:-translate-y-1/2"
        }
        (false, false) => {
            "sh:absolute sh:size-8 sh:rounded-full sh:-bottom-12 sh:left-1/2 sh:-translate-x-1/2 sh:rotate-90"
        }
    }
}

/// The button that scrolls back one slide.
#[component]
pub fn CarouselPrevious(
    #[props(default = ButtonVariant::Outline)] variant: ButtonVariant,
    #[props(default = ButtonSize::Icon)] size: ButtonSize,
    #[props(default)] class: Option<String>,
) -> Element {
    let context = use_context::<CarouselContext>();
    let horizontal = context.orientation == Orientation::Horizontal;
    rsx! {
        button {
            r#type: "button",
            "data-slot": "carousel-previous",
            disabled: !(context.can_prev)(),
            class: merge(&join(&[button_variants(variant, size).as_str(), nav_class(true, horizontal)]), &class),
            onclick: move |_| context.scroll(false),
            ArrowLeftIcon {}
            span { class: "sh:sr-only", "Previous slide" }
        }
    }
}

/// The button that scrolls forward one slide.
#[component]
pub fn CarouselNext(
    #[props(default = ButtonVariant::Outline)] variant: ButtonVariant,
    #[props(default = ButtonSize::Icon)] size: ButtonSize,
    #[props(default)] class: Option<String>,
) -> Element {
    let context = use_context::<CarouselContext>();
    let horizontal = context.orientation == Orientation::Horizontal;
    rsx! {
        button {
            r#type: "button",
            "data-slot": "carousel-next",
            disabled: !(context.can_next)(),
            class: merge(&join(&[button_variants(variant, size).as_str(), nav_class(false, horizontal)]), &class),
            onclick: move |_| context.scroll(true),
            ArrowRightIcon {}
            span { class: "sh:sr-only", "Next slide" }
        }
    }
}
