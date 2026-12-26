//! shadcn's `attachment`: a file chip with media, name, status and actions.
//!
//! Port losses: `AttachmentTrigger`'s `asChild` is not ported; the
//! `shimmer`, `scroll-fade-x` and `scrollbar-none` utilities come from
//! `assets/utilities.css`.

use dioxus::prelude::*;

use super::button::{Button, ButtonSize, ButtonVariant};
pub use super::orientation::Orientation;
use crate::class::{join, merge};

/// Where an attachment's upload is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentState {
    Idle,
    Uploading,
    Processing,
    Error,
    #[default]
    Done,
}

impl AttachmentState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Uploading => "uploading",
            Self::Processing => "processing",
            Self::Error => "error",
            Self::Done => "done",
        }
    }
}

/// `size` of [`Attachment`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentSize {
    #[default]
    Default,
    Sm,
    Xs,
}

/// `variant` of [`AttachmentMedia`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentMediaVariant {
    #[default]
    Icon,
    Image,
}

/// A file attached to a message or form, with its upload state.
#[component]
pub fn Attachment(
    #[props(default)] state: AttachmentState,
    #[props(default)] size: AttachmentSize,
    #[props(default)] orientation: Orientation,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (size_name, size_class) = match size {
        AttachmentSize::Default => (
            "default",
            "sh:gap-2 sh:text-sm sh:has-data-[slot=attachment-content]:px-2.5 sh:has-data-[slot=attachment-content]:py-2 sh:has-data-[slot=attachment-media]:p-2",
        ),
        AttachmentSize::Sm => (
            "sm",
            "sh:gap-2.5 sh:text-xs sh:has-data-[slot=attachment-content]:px-2 sh:has-data-[slot=attachment-content]:py-1.5 sh:has-data-[slot=attachment-media]:p-1.5",
        ),
        AttachmentSize::Xs => (
            "xs",
            "sh:gap-1.5 sh:rounded-lg sh:text-xs sh:has-data-[slot=attachment-content]:px-1.5 sh:has-data-[slot=attachment-content]:py-1 sh:has-data-[slot=attachment-media]:p-1",
        ),
    };
    let orientation_class = match orientation {
        Orientation::Horizontal => "sh:min-w-40 sh:items-center",
        Orientation::Vertical => "sh:w-24 sh:flex-col sh:has-data-[slot=attachment-content]:w-30",
    };
    rsx! {
        div {
            "data-slot": "attachment",
            "data-state": state.as_str(),
            "data-size": size_name,
            "data-orientation": orientation.as_str(),
            class: merge(
                &join(&[
                    "sh:group/attachment sh:relative sh:flex sh:w-fit sh:max-w-full sh:min-w-0 sh:shrink-0 sh:flex-wrap sh:rounded-xl sh:border sh:bg-card sh:text-card-foreground sh:transition-colors sh:focus-within:ring-1 sh:focus-within:ring-ring/50 sh:has-[&>a,&>button]:hover:bg-muted/50 sh:data-[state=error]:border-destructive/30 sh:data-[state=idle]:border-dashed",
                    size_class,
                    orientation_class,
                ]),
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// The attachment's file icon or thumbnail.
#[component]
pub fn AttachmentMedia(
    #[props(default)] variant: AttachmentMediaVariant,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (name, extra) = match variant {
        AttachmentMediaVariant::Icon => ("icon", ""),
        AttachmentMediaVariant::Image => (
            "image",
            "sh:opacity-60 sh:group-data-[state=done]/attachment:opacity-100 sh:group-data-[state=idle]/attachment:opacity-100 sh:*:[img]:aspect-square sh:*:[img]:w-full sh:*:[img]:object-cover",
        ),
    };
    rsx! {
        div {
            "data-slot": "attachment-media",
            "data-variant": name,
            class: merge(
                &join(&[
                    "sh:relative sh:flex sh:aspect-square sh:w-10 sh:shrink-0 sh:items-center sh:justify-center sh:overflow-hidden sh:rounded-lg sh:bg-muted sh:text-foreground sh:group-data-[orientation=vertical]/attachment:w-full sh:group-data-[size=sm]/attachment:w-8 sh:group-data-[size=xs]/attachment:w-7 sh:group-data-[size=xs]/attachment:rounded-md sh:group-data-[state=error]/attachment:bg-destructive/10 sh:group-data-[state=error]/attachment:text-destructive sh:group-data-[orientation=vertical]/attachment:*:data-[slot=spinner]:size-6! sh:[&_svg]:pointer-events-none sh:[&_svg:not([class*='size-'])]:size-4 sh:group-data-[orientation=vertical]/attachment:[&_svg:not([class*='size-'])]:size-6 sh:group-data-[size=xs]/attachment:[&_svg:not([class*='size-'])]:size-3.5",
                    extra,
                ]),
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// The attachment's name and detail column.
#[component]
pub fn AttachmentContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "attachment-content",
            class: merge("sh:max-w-full sh:min-w-0 sh:flex-1 sh:leading-tight sh:group-data-[orientation=vertical]/attachment:px-1", &class),
            ..attributes,
            {children}
        }
    }
}

/// The attachment's file name, shimmering while it uploads.
#[component]
pub fn AttachmentTitle(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        span {
            "data-slot": "attachment-title",
            class: merge("sh:block sh:max-w-full sh:min-w-0 sh:truncate sh:font-medium sh:group-data-[state=processing]/attachment:shimmer sh:group-data-[state=uploading]/attachment:shimmer", &class),
            ..attributes,
            {children}
        }
    }
}

/// The attachment's size, type or error.
#[component]
pub fn AttachmentDescription(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        span {
            "data-slot": "attachment-description",
            class: merge("sh:mt-0.5 sh:block sh:min-w-0 sh:truncate sh:text-xs sh:text-muted-foreground sh:group-data-[state=error]/attachment:text-destructive/80 sh:max-w-full", &class),
            ..attributes,
            {children}
        }
    }
}

/// The attachment's buttons, such as remove.
#[component]
pub fn AttachmentActions(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "attachment-actions",
            class: merge("sh:relative sh:z-20 sh:flex sh:shrink-0 sh:items-center sh:group-data-[orientation=vertical]/attachment:absolute sh:group-data-[orientation=vertical]/attachment:top-3 sh:group-data-[orientation=vertical]/attachment:right-3 sh:group-data-[orientation=vertical]/attachment:gap-1", &class),
            ..attributes,
            {children}
        }
    }
}

/// One small icon button on an attachment.
#[component]
pub fn AttachmentAction(
    #[props(default = ButtonVariant::Ghost)] variant: ButtonVariant,
    #[props(default = ButtonSize::IconXs)] size: ButtonSize,
    #[props(default)] class: Option<String>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        Button { variant, size, class, onclick, attributes, {children} }
    }
}

/// An invisible button over the whole attachment, for opening it.
#[component]
pub fn AttachmentTrigger(
    #[props(default)] class: Option<String>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        button {
            "data-slot": "attachment-trigger",
            r#type: "button",
            class: merge("sh:absolute sh:inset-0 sh:z-10 sh:outline-none", &class),
            onclick: move |event| {
                if let Some(handler) = onclick {
                    handler.call(event);
                }
            },
            ..attributes,
            {children}
        }
    }
}

/// A horizontally scrolling row of attachments.
#[component]
pub fn AttachmentGroup(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "attachment-group",
            class: merge("sh:flex sh:min-w-0 sh:scroll-fade-x sh:snap-x sh:snap-mandatory sh:scroll-px-1 sh:scrollbar-none sh:gap-3 sh:overflow-x-auto sh:overscroll-x-contain sh:py-1 sh:*:data-[slot=attachment]:flex-none sh:*:data-[slot=attachment]:snap-start", &class),
            ..attributes,
            {children}
        }
    }
}
