//! shadcn's `input`.

use dioxus::prelude::*;

use crate::class::merge;

pub(crate) const INPUT_CLASS: &str = "sh:h-9 sh:w-full sh:min-w-0 sh:rounded-md sh:border sh:border-input sh:bg-transparent sh:px-3 sh:py-1 sh:text-base sh:shadow-xs sh:transition-[color,box-shadow] sh:outline-none sh:selection:bg-primary sh:selection:text-primary-foreground sh:file:inline-flex sh:file:h-7 sh:file:border-0 sh:file:bg-transparent sh:file:text-sm sh:file:font-medium sh:file:text-foreground sh:placeholder:text-muted-foreground sh:disabled:pointer-events-none sh:disabled:cursor-not-allowed sh:disabled:opacity-50 sh:md:text-sm sh:dark:bg-input/30 sh:focus-visible:border-ring sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:aria-invalid:border-destructive sh:aria-invalid:ring-destructive/20 sh:dark:aria-invalid:ring-destructive/40";

/// A single-line text field.
#[component]
pub fn Input(
    #[props(default = "text".to_string())] r#type: String,
    #[props(default)] id: Option<String>,
    #[props(default)] name: Option<String>,
    #[props(default)] value: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] required: bool,
    #[props(default)] autocomplete: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(default)] oninput: Option<EventHandler<FormEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        input {
            "data-slot": "input",
            r#type,
            id,
            name,
            value,
            placeholder,
            disabled,
            required,
            autocomplete,
            class: merge(INPUT_CLASS, &class),
            oninput: move |event| {
                if let Some(handler) = oninput {
                    handler.call(event);
                }
            },
            ..attributes,
        }
    }
}
