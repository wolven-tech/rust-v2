//! shadcn's `form`: layout and ARIA wiring for a form's fields.
//!
//! The original binds `react-hook-form` and `zod`. Validation belongs to the
//! caller here (ADR 006): a [`FormField`] takes the field's `error`, and the
//! parts read it to set `aria-invalid`, `aria-describedby` and the message.
//!
//! Port losses: `FormControl` cannot push attributes onto its child (no
//! `Slot`). It renders a wrapper with `data-slot="form-control"`; the control
//! inside takes its id and ARIA from [`use_form_field`].

use dioxus::prelude::*;

use crate::class::merge;
use crate::dom;

/// The ids and state of the field a part sits in.
#[derive(Clone, Debug, PartialEq)]
pub struct FormFieldState {
    pub name: String,
    pub error: Option<String>,
    pub form_item_id: String,
    pub form_description_id: String,
    pub form_message_id: String,
}

impl FormFieldState {
    /// `aria-describedby` for the control: the description, plus the
    /// message while there is an error.
    pub fn described_by(&self) -> String {
        match self.error {
            None => self.form_description_id.clone(),
            Some(_) => format!("{} {}", self.form_description_id, self.form_message_id),
        }
    }
}

#[derive(Clone, PartialEq)]
struct FieldContext {
    name: String,
    error: Option<String>,
}

#[derive(Clone, PartialEq)]
struct ItemContext {
    id: String,
}

/// A form element whose submit is handled in Rust.
#[component]
pub fn Form(
    #[props(default)] onsubmit: Option<EventHandler<FormEvent>>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        form {
            class: merge("", &class),
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                if let Some(handler) = onsubmit {
                    handler.call(event);
                }
            },
            ..attributes,
            {children}
        }
    }
}

/// One named field of a form and its current error, for the parts inside.
#[component]
pub fn FormField(
    name: String,
    #[props(default)] error: Option<String>,
    children: Element,
) -> Element {
    let field = FieldContext { name, error };
    let mut shared = use_context_provider(|| Signal::new(field.clone()));
    if *shared.peek() != field {
        shared.set(field);
    }
    rsx! { {children} }
}

/// The ids and error of the enclosing field, for wiring a control by hand.
pub fn use_form_field() -> FormFieldState {
    let field = try_use_context::<Signal<FieldContext>>()
        .map(|field| field())
        .unwrap_or(FieldContext {
            name: String::new(),
            error: None,
        });
    let id = try_use_context::<ItemContext>().map_or_else(String::new, |item| item.id);
    FormFieldState {
        name: field.name,
        error: field.error,
        form_item_id: format!("{id}-form-item"),
        form_description_id: format!("{id}-form-item-description"),
        form_message_id: format!("{id}-form-item-message"),
    }
}

/// A field's label, control, description and message, stacked.
#[component]
pub fn FormItem(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    use_context_provider(|| ItemContext {
        id: dom::next_id("form"),
    });
    rsx! {
        div { "data-slot": "form-item", class: merge("sh:grid sh:gap-2", &class), ..attributes, {children} }
    }
}

/// The field's label, red while the field has an error.
#[component]
pub fn FormLabel(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let field = use_form_field();
    rsx! {
        label {
            "data-slot": "form-label",
            "data-error": field.error.is_some(),
            r#for: "{field.form_item_id}",
            class: merge(
                "sh:flex sh:items-center sh:gap-2 sh:text-sm sh:leading-none sh:font-medium sh:select-none sh:data-[error=true]:text-destructive",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// Wraps the field's control; the control takes its id from [`use_form_field`].
#[component]
pub fn FormControl(children: Element) -> Element {
    let field = use_form_field();
    rsx! {
        div {
            "data-slot": "form-control",
            "data-error": field.error.is_some(),
            style: "display: contents;",
            {children}
        }
    }
}

/// Help text under the field.
#[component]
pub fn FormDescription(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let field = use_form_field();
    rsx! {
        p {
            "data-slot": "form-description",
            id: "{field.form_description_id}",
            class: merge("sh:text-sm sh:text-muted-foreground", &class),
            ..attributes,
            {children}
        }
    }
}

/// The field's error, or `children` when there is none; nothing when both
/// are empty.
#[component]
pub fn FormMessage(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let field = use_form_field();
    let body = match (field.error.clone(), children) {
        (Some(error), _) if !error.is_empty() => rsx! { "{error}" },
        (_, Some(children)) => children,
        _ => return rsx! {},
    };
    rsx! {
        p {
            "data-slot": "form-message",
            id: "{field.form_message_id}",
            class: merge("sh:text-sm sh:text-destructive", &class),
            ..attributes,
            {body}
        }
    }
}
