//! shadcn's `input-group`: an input or textarea with addons inside its border.
//!
//! Port losses: the original focuses the group's input on any addon click
//! that is not on a button, found by DOM query. Here the group gives its
//! control an id and an addon click focuses it; `InputGroupButton` stops the
//! click from reaching the addon.

use dioxus::prelude::*;

use super::button::{Button, ButtonVariant};
use super::input::INPUT_CLASS;
use crate::class::merge;
use crate::dom;

#[derive(Clone, PartialEq)]
struct GroupId(String);

/// An input with icons, text or buttons inside its border.
#[component]
pub fn InputGroup(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    use_context_provider(|| GroupId(dom::next_id("input-group")));
    rsx! {
        div {
            "data-slot": "input-group",
            role: "group",
            class: merge(
                "sh:group/input-group sh:relative sh:flex sh:w-full sh:items-center sh:rounded-md sh:border sh:border-input sh:shadow-xs sh:transition-[color,box-shadow] sh:outline-none sh:dark:bg-input/30 sh:h-9 sh:min-w-0 sh:has-[&>textarea]:h-auto sh:has-[&>[data-align=inline-start]]:[&>input]:pl-2 sh:has-[&>[data-align=inline-end]]:[&>input]:pr-2 sh:has-[&>[data-align=block-start]]:h-auto sh:has-[&>[data-align=block-start]]:flex-col sh:has-[&>[data-align=block-start]]:[&>input]:pb-3 sh:has-[&>[data-align=block-end]]:h-auto sh:has-[&>[data-align=block-end]]:flex-col sh:has-[&>[data-align=block-end]]:[&>input]:pt-3 sh:has-[[data-slot=input-group-control]:focus-visible]:border-ring sh:has-[[data-slot=input-group-control]:focus-visible]:ring-[3px] sh:has-[[data-slot=input-group-control]:focus-visible]:ring-ring/50 sh:has-[[data-slot][aria-invalid=true]]:border-destructive sh:has-[[data-slot][aria-invalid=true]]:ring-destructive/20 sh:dark:has-[[data-slot][aria-invalid=true]]:ring-destructive/40",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// `align` of [`InputGroupAddon`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputGroupAlign {
    #[default]
    InlineStart,
    InlineEnd,
    BlockStart,
    BlockEnd,
}

impl InputGroupAlign {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InlineStart => "inline-start",
            Self::InlineEnd => "inline-end",
            Self::BlockStart => "block-start",
            Self::BlockEnd => "block-end",
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::InlineStart => {
                "sh:order-first sh:pl-3 sh:has-[&>button]:ml-[-0.45rem] sh:has-[&>kbd]:ml-[-0.35rem]"
            }
            Self::InlineEnd => {
                "sh:order-last sh:pr-3 sh:has-[&>button]:mr-[-0.45rem] sh:has-[&>kbd]:mr-[-0.35rem]"
            }
            Self::BlockStart => {
                "sh:order-first sh:w-full sh:justify-start sh:px-3 sh:pt-3 sh:group-has-[&>input]/input-group:pt-2.5 sh:[.border-b]:pb-3"
            }
            Self::BlockEnd => {
                "sh:order-last sh:w-full sh:justify-start sh:px-3 sh:pb-3 sh:group-has-[&>input]/input-group:pb-2.5 sh:[.border-t]:pt-3"
            }
        }
    }
}

/// An icon, text or button placed at one edge of an input group.
#[component]
pub fn InputGroupAddon(
    #[props(default)] align: InputGroupAlign,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let group = try_use_context::<GroupId>();
    rsx! {
        div {
            role: "group",
            "data-slot": "input-group-addon",
            "data-align": align.as_str(),
            class: merge(
                &crate::class::join(&[
                    "sh:flex sh:h-auto sh:cursor-text sh:items-center sh:justify-center sh:gap-2 sh:py-1.5 sh:text-sm sh:font-medium sh:text-muted-foreground sh:select-none sh:group-data-[disabled=true]/input-group:opacity-50 sh:[&>kbd]:rounded-[calc(var(--sh-radius)-5px)] sh:[&>svg:not([class*='size-'])]:size-4",
                    align.class(),
                ]),
                &class,
            ),
            onclick: move |_| {
                if let Some(GroupId(id)) = &group {
                    dom::focus(&format!("{id}-control"));
                }
            },
            ..attributes,
            {children}
        }
    }
}

/// `size` of [`InputGroupButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputGroupButtonSize {
    #[default]
    Xs,
    Sm,
    IconXs,
    IconSm,
}

impl InputGroupButtonSize {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::IconXs => "icon-xs",
            Self::IconSm => "icon-sm",
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::Xs => {
                "sh:h-6 sh:gap-1 sh:rounded-[calc(var(--sh-radius)-5px)] sh:px-2 sh:has-[&>svg]:px-2 sh:[&>svg:not([class*='size-'])]:size-3.5"
            }
            Self::Sm => "sh:h-8 sh:gap-1.5 sh:rounded-md sh:px-2.5 sh:has-[&>svg]:px-2.5",
            Self::IconXs => {
                "sh:size-6 sh:rounded-[calc(var(--sh-radius)-5px)] sh:p-0 sh:has-[&>svg]:p-0"
            }
            Self::IconSm => "sh:size-8 sh:p-0 sh:has-[&>svg]:p-0",
        }
    }
}

/// A compact button inside an input group addon.
#[component]
pub fn InputGroupButton(
    #[props(default = ButtonVariant::Ghost)] variant: ButtonVariant,
    #[props(default)] size: InputGroupButtonSize,
    #[props(default)] class: Option<String>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        Button {
            variant,
            class: merge(
                &crate::class::join(&["sh:flex sh:items-center sh:gap-2 sh:text-sm sh:shadow-none", size.class()]),
                &class,
            ),
            onclick: move |event: MouseEvent| {
                event.stop_propagation();
                if let Some(handler) = onclick {
                    handler.call(event);
                }
            },
            attributes,
            {children}
        }
    }
}

/// Plain text or an icon inside an input group addon.
#[component]
pub fn InputGroupText(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        span {
            class: merge(
                "sh:flex sh:items-center sh:gap-2 sh:text-sm sh:text-muted-foreground sh:[&_svg]:pointer-events-none sh:[&_svg:not([class*='size-'])]:size-4",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// The input of an input group, borderless inside the group's border.
#[component]
pub fn InputGroupInput(
    #[props(default = "text".to_string())] r#type: String,
    #[props(default)] name: Option<String>,
    #[props(default)] value: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(default)] oninput: Option<EventHandler<FormEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let id = try_use_context::<GroupId>().map(|GroupId(id)| format!("{id}-control"));
    rsx! {
        input {
            "data-slot": "input-group-control",
            id,
            r#type,
            name,
            value,
            placeholder,
            disabled,
            class: merge(
                &merge(INPUT_CLASS, &Some("sh:flex-1 sh:rounded-none sh:border-0 sh:bg-transparent sh:shadow-none sh:focus-visible:ring-0 sh:dark:bg-transparent".to_string())),
                &class,
            ),
            oninput: move |event| {
                if let Some(handler) = oninput {
                    handler.call(event);
                }
            },
            ..attributes,
        }
    }
}

/// The textarea of an input group, borderless inside the group's border.
#[component]
pub fn InputGroupTextarea(
    #[props(default)] name: Option<String>,
    #[props(default)] value: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(default)] oninput: Option<EventHandler<FormEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let id = try_use_context::<GroupId>().map(|GroupId(id)| format!("{id}-control"));
    rsx! {
        textarea {
            "data-slot": "input-group-control",
            id,
            name,
            value,
            placeholder,
            class: merge(
                "sh:flex sh:field-sizing-content sh:min-h-16 sh:w-full sh:px-3 sh:text-base sh:transition-[color,box-shadow] sh:outline-none sh:placeholder:text-muted-foreground sh:disabled:cursor-not-allowed sh:disabled:opacity-50 sh:md:text-sm sh:flex-1 sh:resize-none sh:rounded-none sh:border-0 sh:bg-transparent sh:py-3 sh:shadow-none sh:focus-visible:ring-0 sh:dark:bg-transparent",
                &class,
            ),
            oninput: move |event| {
                if let Some(handler) = oninput {
                    handler.call(event);
                }
            },
            ..attributes,
        }
    }
}
