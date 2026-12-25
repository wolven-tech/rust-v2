//! shadcn's `message`: one chat message, with avatar, header and footer.

use dioxus::prelude::*;

use crate::class::merge;

/// Which side a message or bubble sits on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageAlign {
    #[default]
    Start,
    End,
}

impl MessageAlign {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Consecutive messages from one sender.
#[component]
pub fn MessageGroup(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "message-group",
            class: merge("sh:flex sh:min-w-0 sh:flex-col sh:gap-2", &class),
            ..attributes,
            {children}
        }
    }
}

/// One chat message, aligned to the start or the end.
#[component]
pub fn Message(
    #[props(default)] align: MessageAlign,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "message",
            "data-align": align.as_str(),
            class: merge(
                "sh:group/message sh:relative sh:flex sh:w-full sh:min-w-0 sh:gap-2 sh:text-sm sh:data-[align=end]:flex-row-reverse",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// The sender's avatar beside a message.
#[component]
pub fn MessageAvatar(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "message-avatar",
            class: merge("sh:flex sh:w-fit sh:min-w-8 sh:shrink-0 sh:items-center sh:justify-center sh:self-end sh:overflow-hidden sh:rounded-full sh:bg-muted sh:group-has-data-[slot=message-footer]/message:-translate-y-8", &class),
            ..attributes,
            {children}
        }
    }
}

/// The message's bubbles and attachments.
#[component]
pub fn MessageContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "message-content",
            class: merge("sh:flex sh:w-full sh:min-w-0 sh:flex-col sh:gap-2.5 sh:wrap-break-word sh:group-data-[align=end]/message:*:data-slot:self-end", &class),
            ..attributes,
            {children}
        }
    }
}

/// The sender's name or time above a message.
#[component]
pub fn MessageHeader(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "message-header",
            class: merge("sh:flex sh:max-w-full sh:min-w-0 sh:items-center sh:px-3 sh:text-xs sh:font-medium sh:text-muted-foreground sh:group-has-data-[variant=ghost]/message:px-0", &class),
            ..attributes,
            {children}
        }
    }
}

/// Status or actions under a message.
#[component]
pub fn MessageFooter(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "message-footer",
            class: merge("sh:flex sh:max-w-full sh:min-w-0 sh:items-center sh:px-3 sh:text-xs sh:font-medium sh:text-muted-foreground sh:group-has-data-[variant=ghost]/message:px-0 sh:group-data-[align=end]/message:justify-end", &class),
            ..attributes,
            {children}
        }
    }
}
