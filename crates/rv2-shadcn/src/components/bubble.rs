//! shadcn's `bubble`: a chat bubble, its content and reactions.
//!
//! Port losses: `BubbleContent`'s `asChild` is not ported.

use dioxus::prelude::*;

pub use super::message::MessageAlign;
use crate::class::{join, merge};

/// `variant` of [`Bubble`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleVariant {
    #[default]
    Default,
    Secondary,
    Muted,
    Tinted,
    Outline,
    Ghost,
    Destructive,
}

impl BubbleVariant {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Secondary => "secondary",
            Self::Muted => "muted",
            Self::Tinted => "tinted",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Destructive => "destructive",
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::Default => {
                "sh:*:data-[slot=bubble-content]:bg-primary sh:*:data-[slot=bubble-content]:text-primary-foreground sh:[&>[data-slot=bubble-content]:is(button,a):hover]:bg-primary/80"
            }
            Self::Secondary => {
                "sh:*:data-[slot=bubble-content]:bg-secondary sh:*:data-[slot=bubble-content]:text-secondary-foreground sh:[&>[data-slot=bubble-content]:is(button,a):hover]:bg-[color-mix(in_oklch,var(--sh-color-secondary),var(--sh-color-foreground)_5%)]"
            }
            Self::Muted => {
                "sh:*:data-[slot=bubble-content]:bg-muted sh:[&>[data-slot=bubble-content]:is(button,a):hover]:bg-[color-mix(in_oklch,var(--sh-color-muted),var(--sh-color-foreground)_5%)]"
            }
            Self::Tinted => {
                "sh:*:data-[slot=bubble-content]:bg-[oklch(from_var(--sh-color-primary)_0.93_calc(c*0.4)_h)] sh:*:data-[slot=bubble-content]:text-foreground sh:dark:*:data-[slot=bubble-content]:bg-[oklch(from_var(--sh-color-primary)_0.3_calc(c*0.4)_h)] sh:[&>[data-slot=bubble-content]:is(button,a):hover]:bg-[oklch(from_var(--sh-color-primary)_0.88_calc(c*0.5)_h)] sh:dark:[&>[data-slot=bubble-content]:is(button,a):hover]:bg-[oklch(from_var(--sh-color-primary)_0.35_calc(c*0.5)_h)]"
            }
            Self::Outline => {
                "sh:*:data-[slot=bubble-content]:border-border sh:*:data-[slot=bubble-content]:bg-background sh:[&>[data-slot=bubble-content]:is(button,a):hover]:bg-muted sh:[&>[data-slot=bubble-content]:is(button,a):hover]:text-foreground sh:dark:[&>[data-slot=bubble-content]:is(button,a):hover]:bg-input/30"
            }
            Self::Ghost => {
                "sh:border-none sh:*:data-[slot=bubble-content]:rounded-none sh:*:data-[slot=bubble-content]:bg-transparent sh:*:data-[slot=bubble-content]:p-0 sh:[&>[data-slot=bubble-content]:is(button,a):hover]:bg-muted sh:[&>[data-slot=bubble-content]:is(button,a):hover]:text-foreground sh:dark:[&>[data-slot=bubble-content]:is(button,a):hover]:bg-muted/50"
            }
            Self::Destructive => {
                "sh:*:data-[slot=bubble-content]:bg-destructive/10 sh:*:data-[slot=bubble-content]:text-destructive sh:dark:*:data-[slot=bubble-content]:bg-destructive/20 sh:[&>[data-slot=bubble-content]:is(button,a):hover]:bg-destructive/20 sh:dark:[&>[data-slot=bubble-content]:is(button,a):hover]:bg-destructive/30"
            }
        }
    }
}

/// Which edge of a bubble its reactions sit on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleSide {
    Top,
    #[default]
    Bottom,
}

/// Consecutive bubbles of one message.
#[component]
pub fn BubbleGroup(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "bubble-group",
            class: merge("sh:flex sh:min-w-0 sh:flex-col sh:gap-2", &class),
            ..attributes,
            {children}
        }
    }
}

/// A chat bubble in one of seven variants, aligned to the start or the end.
#[component]
pub fn Bubble(
    #[props(default)] variant: BubbleVariant,
    #[props(default)] align: MessageAlign,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "bubble",
            "data-variant": variant.as_str(),
            "data-align": align.as_str(),
            class: merge(
                &join(&[
                    "sh:group/bubble sh:relative sh:flex sh:w-fit sh:max-w-[80%] sh:min-w-0 sh:flex-col sh:gap-1 sh:group-data-[align=end]/message:self-end sh:data-[align=end]:self-end sh:data-[variant=ghost]:max-w-full",
                    variant.class(),
                ]),
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// The bubble's text.
#[component]
pub fn BubbleContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "bubble-content",
            class: merge("sh:w-fit sh:max-w-full sh:min-w-0 sh:overflow-hidden sh:rounded-xl sh:border sh:border-transparent sh:px-3 sh:py-2 sh:text-sm sh:leading-relaxed sh:wrap-break-word sh:group-data-[align=end]/bubble:self-end sh:[button]:text-left sh:[button,a]:transition-colors sh:[button,a]:outline-none sh:[button,a]:focus-visible:border-ring sh:[button,a]:focus-visible:ring-3 sh:[button,a]:focus-visible:ring-ring/50", &class),
            ..attributes,
            {children}
        }
    }
}

/// Emoji reactions pinned to a bubble's corner.
#[component]
pub fn BubbleReactions(
    #[props(default)] side: BubbleSide,
    #[props(default = MessageAlign::End)] align: MessageAlign,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (side_name, side_class) = match side {
        BubbleSide::Top => ("top", "sh:top-0 sh:-translate-y-3/4"),
        BubbleSide::Bottom => ("bottom", "sh:bottom-0 sh:translate-y-3/4"),
    };
    let align_class = match align {
        MessageAlign::Start => "sh:left-3",
        MessageAlign::End => "sh:right-3",
    };
    rsx! {
        div {
            "data-slot": "bubble-reactions",
            "data-align": align.as_str(),
            "data-side": side_name,
            class: merge(
                &join(&[
                    "sh:absolute sh:z-10 sh:flex sh:w-fit sh:shrink-0 sh:items-center sh:justify-center sh:gap-1 sh:rounded-full sh:bg-muted sh:px-1.5 sh:py-0.5 sh:text-sm sh:ring-3 sh:ring-card sh:has-[button]:p-0",
                    side_class,
                    align_class,
                ]),
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}
