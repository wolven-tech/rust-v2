//! shadcn's `radio-group` (Radix RadioGroup), WAI-ARIA radio group pattern:
//! one item in the tab order, arrow keys move focus and check the item.
//!
//! With `name`, each checked item also renders a hidden input so a native
//! form submits the value.

use dioxus::prelude::*;

pub use super::orientation::Orientation;
use crate::class::merge;
use crate::dom;
use crate::icons::CircleIcon;
use crate::primitives::roving::{self, Axis};
use crate::primitives::state::{
    Collection, Controllable, Member, disabled_flags, position, use_controllable, use_member,
};

#[derive(Clone, Copy)]
struct RadioContext {
    value: Controllable<String>,
    name: Signal<Option<String>>,
    disabled: bool,
    orientation: Option<Orientation>,
    items: Collection,
}

/// A set of options where exactly one can be chosen.
#[component]
pub fn RadioGroup(
    /// The checked value; controlled when `Some`.
    #[props(default)]
    value: ReadSignal<Option<String>>,
    #[props(default)] default_value: String,
    #[props(default)] on_value_change: Option<EventHandler<String>>,
    #[props(default)] name: Option<String>,
    #[props(default)] disabled: bool,
    /// Restricts arrow keys to one axis; both axes move when `None`.
    #[props(default)]
    orientation: Option<Orientation>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let state = use_controllable(value, move || default_value, on_value_change);
    let name = use_signal(|| name);
    let items: Collection = use_signal(Vec::new);
    use_context_provider(|| RadioContext {
        value: state,
        name,
        disabled,
        orientation,
        items,
    });
    rsx! {
        div {
            role: "radiogroup",
            "aria-orientation": orientation.map(Orientation::as_str),
            "data-slot": "radio-group",
            "data-disabled": disabled.then_some(""),
            class: merge("sh:grid sh:gap-3", &class),
            ..attributes,
            {children}
        }
    }
}

/// One option of a radio group.
#[component]
pub fn RadioGroupItem(
    value: String,
    #[props(default)] id: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let group = use_context::<RadioContext>();
    let generated = use_hook(|| dom::next_id("radio"));
    let id = id.unwrap_or(generated);
    let disabled = disabled || group.disabled;
    use_member(
        group.items,
        Member {
            id: id.clone(),
            value: value.clone(),
            label: String::new(),
            disabled,
        },
    );
    let checked = group.value.get() == value;
    let is_first = group
        .items
        .read()
        .first()
        .is_some_and(|member| member.id == id);
    let tabindex = if checked || (group.value.peek().is_empty() && is_first) {
        "0"
    } else {
        "-1"
    };
    let state = if checked { "checked" } else { "unchecked" };
    let check = value.clone();
    let key_id = id.clone();
    let axis = match group.orientation {
        None => Axis::Both,
        Some(Orientation::Horizontal) => Axis::Horizontal,
        Some(Orientation::Vertical) => Axis::Vertical,
    };
    let name = group.name.peek().clone();
    rsx! {
        button {
            r#type: "button",
            role: "radio",
            id: "{id}",
            "aria-checked": checked,
            "data-state": state,
            "data-slot": "radio-group-item",
            "data-disabled": disabled.then_some(""),
            tabindex,
            disabled,
            class: merge(
                "sh:aspect-square sh:size-4 sh:shrink-0 sh:rounded-full sh:border sh:border-input sh:text-primary sh:shadow-xs sh:transition-[color,box-shadow] sh:outline-none sh:focus-visible:border-ring sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:disabled:cursor-not-allowed sh:disabled:opacity-50 sh:aria-invalid:border-destructive sh:aria-invalid:ring-destructive/20 sh:dark:bg-input/30 sh:dark:aria-invalid:ring-destructive/40",
                &class,
            ),
            onclick: move |_| group.value.set(check.clone()),
            onkeydown: move |event: KeyboardEvent| {
                let members = group.items.peek().clone();
                let current = position(&members, &key_id);
                let key = event.key().to_string();
                if matches!(key.as_str(), "Home" | "End" | "PageUp" | "PageDown") {
                    return;
                }
                if let Some(next) = roving::step(current, &disabled_flags(&members), &key, axis, false, true) {
                    event.prevent_default();
                    dom::focus(&members[next].id);
                    group.value.set(members[next].value.clone());
                }
            },
            ..attributes,
            if checked {
                span {
                    "data-slot": "radio-group-indicator",
                    "data-state": state,
                    class: "sh:relative sh:flex sh:items-center sh:justify-center",
                    CircleIcon { class: "sh:absolute sh:top-1/2 sh:left-1/2 sh:size-2 sh:-translate-x-1/2 sh:-translate-y-1/2 sh:fill-primary" }
                }
            }
        }
        if let (Some(name), true) = (name, checked) {
            input { r#type: "hidden", name, value }
        }
    }
}
