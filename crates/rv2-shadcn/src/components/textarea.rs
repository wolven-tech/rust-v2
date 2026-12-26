//! shadcn's `textarea`.

use dioxus::prelude::*;

use crate::class::merge;

/// A multi-line text field that grows with its content.
#[component]
pub fn Textarea(
    #[props(default)] id: Option<String>,
    #[props(default)] name: Option<String>,
    #[props(default)] value: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(default)] oninput: Option<EventHandler<FormEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        textarea {
            "data-slot": "textarea",
            id,
            name,
            value,
            placeholder,
            disabled,
            class: merge(
                "sh:flex sh:field-sizing-content sh:min-h-16 sh:w-full sh:rounded-md sh:border sh:border-input sh:bg-transparent sh:px-3 sh:py-2 sh:text-base sh:shadow-xs sh:transition-[color,box-shadow] sh:outline-none sh:placeholder:text-muted-foreground sh:focus-visible:border-ring sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:disabled:cursor-not-allowed sh:disabled:opacity-50 sh:aria-invalid:border-destructive sh:aria-invalid:ring-destructive/20 sh:md:text-sm sh:dark:bg-input/30 sh:dark:aria-invalid:ring-destructive/40",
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
