//! shadcn's `label` (Radix Label).

use dioxus::prelude::*;

use crate::class::merge;

/// A form control's caption, tied to it by `html_for`.
#[component]
pub fn Label(
    #[props(default)] html_for: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        label {
            "data-slot": "label",
            r#for: html_for,
            class: merge(
                "sh:flex sh:items-center sh:gap-2 sh:text-sm sh:leading-none sh:font-medium sh:select-none sh:group-data-[disabled=true]:pointer-events-none sh:group-data-[disabled=true]:opacity-50 sh:peer-disabled:cursor-not-allowed sh:peer-disabled:opacity-50",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}
