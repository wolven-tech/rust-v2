//! shadcn's `accordion` (Radix Accordion), WAI-ARIA accordion pattern.
//!
//! Each trigger is a button with `aria-expanded` and `aria-controls`; arrow
//! keys, Home and End move between triggers.
//!
//! Port losses: a closed panel is `hidden` at once, so the close animation
//! (`animate-accordion-up`) does not play; Radix keeps it mounted until the
//! animation ends.

use dioxus::prelude::*;

use crate::class::merge;
use crate::dom;
use crate::icons::ChevronDownIcon;
use crate::primitives::roving::{self, Axis};
use crate::primitives::state::{
    Collection, Controllable, Member, disabled_flags, position, use_controllable, use_member,
};

/// Whether one or several items may be open at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccordionType {
    #[default]
    Single,
    Multiple,
}

#[derive(Clone, Copy)]
struct AccordionContext {
    open: Controllable<Vec<String>>,
    kind: AccordionType,
    collapsible: bool,
    disabled: bool,
    triggers: Collection,
}

#[derive(Clone, PartialEq)]
struct ItemContext {
    value: String,
    open: bool,
    disabled: bool,
    trigger_id: String,
    content_id: String,
}

/// Stacked sections whose bodies expand and collapse under their headings.
#[component]
pub fn Accordion(
    #[props(default)] r#type: AccordionType,
    /// The open item values; controlled when `Some`.
    #[props(default)]
    value: ReadSignal<Option<Vec<String>>>,
    #[props(default)] default_value: Vec<String>,
    #[props(default)] on_value_change: Option<EventHandler<Vec<String>>>,
    /// With `Single`, lets the open item close again.
    #[props(default)]
    collapsible: bool,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let open = use_controllable(value, move || default_value, on_value_change);
    let triggers: Collection = use_signal(Vec::new);
    use_context_provider(|| AccordionContext {
        open,
        kind: r#type,
        collapsible,
        disabled,
        triggers,
    });
    rsx! {
        div {
            "data-slot": "accordion",
            "data-orientation": "vertical",
            class: merge("", &class),
            ..attributes,
            {children}
        }
    }
}

/// One section of an accordion: a trigger and its content.
#[component]
pub fn AccordionItem(
    value: String,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let accordion = use_context::<AccordionContext>();
    let base = use_hook(|| dom::next_id("accordion"));
    let open = accordion.open.get().contains(&value);
    let disabled = disabled || accordion.disabled;
    let item = ItemContext {
        value: value.clone(),
        open,
        disabled,
        trigger_id: format!("{base}-trigger"),
        content_id: format!("{base}-content"),
    };
    let mut shared = use_context_provider(|| Signal::new(item.clone()));
    if *shared.peek() != item {
        shared.set(item);
    }
    let state = if open { "open" } else { "closed" };
    rsx! {
        div {
            "data-slot": "accordion-item",
            "data-state": state,
            "data-disabled": disabled.then_some(""),
            "data-orientation": "vertical",
            class: merge("sh:border-b sh:last:border-b-0", &class),
            ..attributes,
            {children}
        }
    }
}

/// The heading button that opens and closes its item.
#[component]
pub fn AccordionTrigger(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let accordion = use_context::<AccordionContext>();
    let item = use_context::<Signal<ItemContext>>();
    let ItemContext {
        value,
        open,
        disabled,
        trigger_id,
        content_id,
    } = item();
    use_member(
        accordion.triggers,
        Member {
            id: trigger_id.clone(),
            value: value.clone(),
            label: String::new(),
            disabled,
        },
    );
    let state = if open { "open" } else { "closed" };
    let toggle_value = value.clone();
    let key_id = trigger_id.clone();
    rsx! {
        h3 { "data-orientation": "vertical", "data-state": state, class: "sh:flex",
            button {
                r#type: "button",
                id: "{trigger_id}",
                "data-slot": "accordion-trigger",
                "data-state": state,
                "data-orientation": "vertical",
                "data-disabled": disabled.then_some(""),
                "aria-expanded": open,
                "aria-controls": "{content_id}",
                disabled,
                class: merge(
                    "sh:flex sh:flex-1 sh:items-start sh:justify-between sh:gap-4 sh:rounded-md sh:py-4 sh:text-left sh:text-sm sh:font-medium sh:transition-all sh:outline-none sh:hover:underline sh:focus-visible:border-ring sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:disabled:pointer-events-none sh:disabled:opacity-50 sh:[&[data-state=open]>svg]:rotate-180",
                    &class,
                ),
                onclick: move |_| {
                    let mut next = accordion.open.peek();
                    let is_open = next.contains(&toggle_value);
                    match (accordion.kind, is_open) {
                        (AccordionType::Single, true) if !accordion.collapsible => return,
                        (_, true) => next.retain(|open| open != &toggle_value),
                        (AccordionType::Single, false) => next = vec![toggle_value.clone()],
                        (AccordionType::Multiple, false) => next.push(toggle_value.clone()),
                    }
                    accordion.open.set(next);
                },
                onkeydown: move |event: KeyboardEvent| {
                    let members = accordion.triggers.peek().clone();
                    let key = event.key().to_string();
                    let current = position(&members, &key_id);
                    if let Some(next) = roving::step(current, &disabled_flags(&members), &key, Axis::Vertical, false, true) {
                        event.prevent_default();
                        dom::focus(&members[next].id);
                    }
                },
                ..attributes,
                {children}
                ChevronDownIcon { class: "sh:pointer-events-none sh:size-4 sh:shrink-0 sh:translate-y-0.5 sh:text-muted-foreground sh:transition-transform sh:duration-200" }
            }
        }
    }
}

/// The body an accordion item reveals when open.
#[component]
pub fn AccordionContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let item = use_context::<Signal<ItemContext>>();
    let ItemContext {
        open,
        trigger_id,
        content_id,
        ..
    } = item();
    let state = if open { "open" } else { "closed" };
    rsx! {
        div {
            role: "region",
            id: "{content_id}",
            "aria-labelledby": "{trigger_id}",
            "data-slot": "accordion-content",
            "data-state": state,
            "data-orientation": "vertical",
            hidden: !open,
            class: "sh:overflow-hidden sh:text-sm sh:data-[state=closed]:animate-accordion-up sh:data-[state=open]:animate-accordion-down",
            ..attributes,
            div { class: merge("sh:pt-0 sh:pb-4", &class), {children} }
        }
    }
}
