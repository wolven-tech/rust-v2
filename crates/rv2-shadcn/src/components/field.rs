//! shadcn's `field`: layout parts for a form control, its label, description
//! and error.

use dioxus::prelude::*;

use super::separator::Separator;
use crate::class::{join, merge};

/// A fieldset grouping related fields under one legend.
#[component]
pub fn FieldSet(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        fieldset {
            "data-slot": "field-set",
            class: merge("sh:flex sh:flex-col sh:gap-6 sh:has-[&>[data-slot=checkbox-group]]:gap-3 sh:has-[&>[data-slot=radio-group]]:gap-3", &class),
            ..attributes,
            {children}
        }
    }
}

/// `variant` of [`FieldLegend`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldLegendVariant {
    #[default]
    Legend,
    Label,
}

/// The heading of a field set.
#[component]
pub fn FieldLegend(
    #[props(default)] variant: FieldLegendVariant,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let variant = match variant {
        FieldLegendVariant::Legend => "legend",
        FieldLegendVariant::Label => "label",
    };
    rsx! {
        legend {
            "data-slot": "field-legend",
            "data-variant": variant,
            class: merge("sh:mb-3 sh:font-medium sh:data-[variant=legend]:text-base sh:data-[variant=label]:text-sm", &class),
            ..attributes,
            {children}
        }
    }
}

/// A stack of fields with even spacing.
#[component]
pub fn FieldGroup(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "field-group",
            class: merge("sh:group/field-group sh:@container/field-group sh:flex sh:w-full sh:flex-col sh:gap-7 sh:data-[slot=checkbox-group]:gap-3 sh:[&>[data-slot=field-group]]:gap-4", &class),
            ..attributes,
            {children}
        }
    }
}

/// `orientation` of [`Field`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldOrientation {
    #[default]
    Vertical,
    Horizontal,
    Responsive,
}

impl FieldOrientation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
            Self::Responsive => "responsive",
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::Vertical => "sh:flex-col sh:[&>*]:w-full sh:[&>.sr-only]:w-auto",
            Self::Horizontal => {
                "sh:flex-row sh:items-center sh:[&>[data-slot=field-label]]:flex-auto sh:has-[&>[data-slot=field-content]]:items-start sh:has-[&>[data-slot=field-content]]:[&>[role=checkbox],[role=radio]]:mt-px"
            }
            Self::Responsive => {
                "sh:flex-col sh:@md/field-group:flex-row sh:@md/field-group:items-center sh:[&>*]:w-full sh:@md/field-group:[&>*]:w-auto sh:[&>.sr-only]:w-auto sh:@md/field-group:[&>[data-slot=field-label]]:flex-auto sh:@md/field-group:has-[&>[data-slot=field-content]]:items-start sh:@md/field-group:has-[&>[data-slot=field-content]]:[&>[role=checkbox],[role=radio]]:mt-px"
            }
        }
    }
}

/// One form control with its label, description and error, laid out together.
#[component]
pub fn Field(
    #[props(default)] orientation: FieldOrientation,
    /// Sets `data-invalid`, which colours the field as an error.
    #[props(default)]
    invalid: bool,
    /// Sets `data-disabled`, which dims the field.
    #[props(default)]
    disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            role: "group",
            "data-slot": "field",
            "data-orientation": orientation.as_str(),
            "data-invalid": invalid.then_some("true"),
            "data-disabled": disabled.then_some("true"),
            class: merge(
                &join(&["sh:group/field sh:flex sh:w-full sh:gap-3 sh:data-[invalid=true]:text-destructive", orientation.class()]),
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// The label-and-description column beside a field's control.
#[component]
pub fn FieldContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "field-content",
            class: merge("sh:group/field-content sh:flex sh:flex-1 sh:flex-col sh:gap-1.5 sh:leading-snug", &class),
            ..attributes,
            {children}
        }
    }
}

/// A field's label, tied to its control by `html_for`.
#[component]
pub fn FieldLabel(
    #[props(default)] html_for: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        label {
            "data-slot": "field-label",
            r#for: html_for,
            class: merge(
                "sh:flex sh:items-center sh:text-sm sh:font-medium sh:select-none sh:group-data-[disabled=true]:pointer-events-none sh:peer-disabled:cursor-not-allowed sh:peer-disabled:opacity-50 sh:group/field-label sh:peer/field-label sh:w-fit sh:gap-2 sh:leading-snug sh:group-data-[disabled=true]/field:opacity-50 sh:has-[&>[data-slot=field]]:w-full sh:has-[&>[data-slot=field]]:flex-col sh:has-[&>[data-slot=field]]:rounded-md sh:has-[&>[data-slot=field]]:border sh:[&>*]:data-[slot=field]:p-4 sh:has-data-[state=checked]:border-primary sh:has-data-[state=checked]:bg-primary/5 sh:dark:has-data-[state=checked]:bg-primary/10",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// A field's title when it is not a label element.
#[component]
pub fn FieldTitle(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "field-label",
            class: merge("sh:flex sh:w-fit sh:items-center sh:gap-2 sh:text-sm sh:leading-snug sh:font-medium sh:group-data-[disabled=true]/field:opacity-50", &class),
            ..attributes,
            {children}
        }
    }
}

/// Help text under a field.
#[component]
pub fn FieldDescription(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        p {
            "data-slot": "field-description",
            class: merge("sh:text-sm sh:leading-normal sh:font-normal sh:text-muted-foreground sh:group-has-[[data-orientation=horizontal]]/field:text-balance sh:last:mt-0 sh:nth-last-2:-mt-1 sh:[[data-variant=legend]+&]:-mt-1.5 sh:[&>a]:underline sh:[&>a]:underline-offset-4 sh:[&>a:hover]:text-primary", &class),
            ..attributes,
            {children}
        }
    }
}

/// A rule between fields, with optional centred text such as "Or".
#[component]
pub fn FieldSeparator(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let has_content = children.is_some();
    rsx! {
        div {
            "data-slot": "field-separator",
            "data-content": has_content,
            class: merge("sh:relative sh:-my-2 sh:h-5 sh:text-sm sh:group-data-[variant=outline]/field-group:-mb-2", &class),
            ..attributes,
            Separator { class: "sh:absolute sh:inset-0 sh:top-1/2" }
            if let Some(children) = children {
                span {
                    "data-slot": "field-separator-content",
                    class: "sh:relative sh:mx-auto sh:block sh:w-fit sh:bg-background sh:px-2 sh:text-muted-foreground",
                    {children}
                }
            }
        }
    }
}

/// A field's error: `children`, or the distinct `errors` (one line, or a list
/// when there are several). Renders nothing when both are empty.
#[component]
pub fn FieldError(
    #[props(default)] errors: Vec<String>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let mut unique: Vec<String> = Vec::new();
    for error in errors {
        if !error.is_empty() && !unique.contains(&error) {
            unique.push(error);
        }
    }
    let content = match (children, unique.len()) {
        (Some(children), _) => children,
        (None, 0) => return rsx! {},
        (None, 1) => rsx! { "{unique[0]}" },
        (None, _) => rsx! {
            ul { class: "sh:ml-4 sh:flex sh:list-disc sh:flex-col sh:gap-1",
                for error in unique {
                    li { "{error}" }
                }
            }
        },
    };
    rsx! {
        div {
            role: "alert",
            "data-slot": "field-error",
            class: merge("sh:text-sm sh:font-normal sh:text-destructive", &class),
            ..attributes,
            {content}
        }
    }
}
