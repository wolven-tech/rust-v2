//! shadcn's `native-select`.

use dioxus::prelude::*;

use crate::class::merge;
use crate::icons::ChevronDownIcon;

/// `size` of [`NativeSelect`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NativeSelectSize {
    #[default]
    Default,
    Sm,
}

impl NativeSelectSize {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

/// The browser's own `<select>`, styled to match the other fields.
#[component]
pub fn NativeSelect(
    #[props(default)] size: NativeSelectSize,
    #[props(default)] id: Option<String>,
    #[props(default)] name: Option<String>,
    #[props(default)] value: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(default)] onchange: Option<EventHandler<FormEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "native-select-wrapper",
            class: "sh:group/native-select sh:relative sh:w-fit sh:has-[select:disabled]:opacity-50",
            select {
                "data-slot": "native-select",
                "data-size": size.as_str(),
                id,
                name,
                value,
                disabled,
                class: merge(
                    "sh:h-9 sh:w-full sh:min-w-0 sh:appearance-none sh:rounded-md sh:border sh:border-input sh:bg-transparent sh:px-3 sh:py-2 sh:pr-9 sh:text-sm sh:shadow-xs sh:transition-[color,box-shadow] sh:outline-none sh:selection:bg-primary sh:selection:text-primary-foreground sh:placeholder:text-muted-foreground sh:disabled:pointer-events-none sh:disabled:cursor-not-allowed sh:data-[size=sm]:h-8 sh:data-[size=sm]:py-1 sh:dark:bg-input/30 sh:dark:hover:bg-input/50 sh:focus-visible:border-ring sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:aria-invalid:border-destructive sh:aria-invalid:ring-destructive/20 sh:dark:aria-invalid:ring-destructive/40",
                    &class,
                ),
                onchange: move |event| {
                    if let Some(handler) = onchange {
                        handler.call(event);
                    }
                },
                ..attributes,
                {children}
            }
            ChevronDownIcon { class: "sh:pointer-events-none sh:absolute sh:top-1/2 sh:right-3.5 sh:size-4 sh:-translate-y-1/2 sh:text-muted-foreground sh:opacity-50 sh:select-none" }
        }
    }
}

/// One choice in a native select.
#[component]
pub fn NativeSelectOption(
    value: String,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        option {
            "data-slot": "native-select-option",
            value,
            disabled,
            class: merge("sh:bg-[Canvas] sh:text-[CanvasText]", &class),
            {children}
        }
    }
}

/// A labelled group of native select options.
#[component]
pub fn NativeSelectOptGroup(
    label: String,
    #[props(default)] class: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        optgroup {
            "data-slot": "native-select-optgroup",
            label,
            class: merge("sh:bg-[Canvas] sh:text-[CanvasText]", &class),
            {children}
        }
    }
}
