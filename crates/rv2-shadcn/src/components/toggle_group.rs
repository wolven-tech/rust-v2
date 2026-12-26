//! shadcn's `toggle-group` (Radix ToggleGroup).
//!
//! `Single` items are radios (`role="radio"`, `aria-checked`) and `Multiple`
//! items are toggle buttons (`aria-pressed`). Focus roves between items with
//! the arrow keys; only one item is in the tab order.

use dioxus::prelude::*;

pub use super::orientation::Orientation;
use super::toggle::toggle_variants;
pub use super::toggle::{ToggleSize, ToggleVariant};
use crate::class::{join, merge};
use crate::dom;
use crate::primitives::roving::{self, Axis};
use crate::primitives::state::{
    Collection, Controllable, Member, disabled_flags, position, use_controllable, use_member,
};

/// Whether one or several items may be on at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleGroupType {
    #[default]
    Single,
    Multiple,
}

#[derive(Clone, Copy)]
struct GroupContext {
    value: Controllable<Vec<String>>,
    kind: ToggleGroupType,
    variant: ToggleVariant,
    size: ToggleSize,
    spacing: u32,
    orientation: Orientation,
    disabled: bool,
    items: Collection,
}

/// A row of toggles where one, or several, can be on.
#[component]
pub fn ToggleGroup(
    #[props(default)] r#type: ToggleGroupType,
    /// The values that are on; controlled when `Some`.
    #[props(default)]
    value: ReadSignal<Option<Vec<String>>>,
    #[props(default)] default_value: Vec<String>,
    #[props(default)] on_value_change: Option<EventHandler<Vec<String>>>,
    #[props(default)] variant: ToggleVariant,
    #[props(default)] size: ToggleSize,
    /// Gap between items in spacing units; 0 joins them edge to edge.
    #[props(default)]
    spacing: u32,
    #[props(default)] orientation: Orientation,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let state = use_controllable(value, move || default_value, on_value_change);
    let items: Collection = use_signal(Vec::new);
    use_context_provider(|| GroupContext {
        value: state,
        kind: r#type,
        variant,
        size,
        spacing,
        orientation,
        disabled,
        items,
    });
    rsx! {
        div {
            role: "group",
            "data-slot": "toggle-group",
            "data-variant": variant.as_str(),
            "data-size": size.as_str(),
            "data-spacing": "{spacing}",
            "data-orientation": orientation.as_str(),
            style: "--sh-gap: {spacing};",
            class: merge(
                "sh:group/toggle-group sh:flex sh:w-fit sh:items-center sh:gap-[calc(var(--sh-spacing)*var(--sh-gap))] sh:rounded-md sh:data-[spacing=default]:data-[variant=outline]:shadow-xs",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// One toggle of a toggle group.
#[component]
pub fn ToggleGroupItem(
    value: String,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let group = use_context::<GroupContext>();
    let id = use_hook(|| dom::next_id("toggle-group-item"));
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
    let selected = group.value.get();
    let on = selected.contains(&value);
    // The tab stop is the first item that is on, or the first item when none is.
    let first_on = group
        .items
        .read()
        .iter()
        .find(|member| selected.contains(&member.value))
        .map(|member| member.id.clone());
    let is_first = group
        .items
        .read()
        .first()
        .is_some_and(|member| member.id == id);
    let tab_stop = if selected.is_empty() {
        is_first
    } else {
        first_on.as_deref() == Some(id.as_str())
    };
    let tabindex = if tab_stop { "0" } else { "-1" };
    let single = group.kind == ToggleGroupType::Single;
    let toggle_value = value.clone();
    let key_id = id.clone();
    let axis = match group.orientation {
        Orientation::Horizontal => Axis::Horizontal,
        Orientation::Vertical => Axis::Vertical,
    };
    rsx! {
        button {
            r#type: "button",
            id: "{id}",
            role: single.then_some("radio"),
            "aria-checked": single.then_some(on),
            "aria-pressed": (!single).then_some(on),
            "data-slot": "toggle-group-item",
            "data-state": if on { "on" } else { "off" },
            "data-variant": group.variant.as_str(),
            "data-size": group.size.as_str(),
            "data-spacing": "{group.spacing}",
            "data-disabled": disabled.then_some(""),
            tabindex,
            disabled,
            class: merge(
                &join(&[
                    toggle_variants(group.variant, group.size).as_str(),
                    "sh:w-auto sh:min-w-0 sh:shrink-0 sh:px-3 sh:focus:z-10 sh:focus-visible:z-10 sh:data-[spacing=0]:rounded-none sh:data-[spacing=0]:shadow-none sh:data-[spacing=0]:first:rounded-l-md sh:data-[spacing=0]:last:rounded-r-md sh:data-[spacing=0]:data-[variant=outline]:border-l-0 sh:data-[spacing=0]:data-[variant=outline]:first:border-l",
                ]),
                &class,
            ),
            onclick: move |_| {
                let mut next = group.value.peek();
                let was_on = next.contains(&toggle_value);
                match (group.kind, was_on) {
                    (_, true) => next.retain(|on| on != &toggle_value),
                    (ToggleGroupType::Single, false) => next = vec![toggle_value.clone()],
                    (ToggleGroupType::Multiple, false) => next.push(toggle_value.clone()),
                }
                group.value.set(next);
            },
            onkeydown: move |event: KeyboardEvent| {
                let members = group.items.peek().clone();
                let current = position(&members, &key_id);
                let key = event.key().to_string();
                if let Some(next) = roving::step(current, &disabled_flags(&members), &key, axis, false, true) {
                    event.prevent_default();
                    dom::focus(&members[next].id);
                }
            },
            ..attributes,
            {children}
        }
    }
}
