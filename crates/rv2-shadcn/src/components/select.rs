//! shadcn's `select` (Radix Select): a `role="combobox"` trigger and a
//! `role="listbox"` of options, placed by [`crate::primitives::floating`].
//!
//! The listbox stays mounted, hidden while closed, so every option has
//! registered its value and label and [`SelectValue`] can show the chosen
//! one. ArrowUp/ArrowDown, Home, End and typeahead move between options;
//! Enter, Space or a click chooses one.
//!
//! Port losses: an option's label for [`SelectValue`] is its `text_value`
//! (or its value), not its rendered children; `position="item-aligned"` is
//! not ported (the listbox always opens below the trigger); the scroll
//! buttons render but do not auto-scroll.

use dioxus::prelude::*;

use crate::class::{join, merge};
use crate::dom;
use crate::icons::{CheckIcon, ChevronDownIcon, ChevronUpIcon};
use crate::primitives::floating::{
    Align, Anchor, Placement, Positioner, Side, align_name, side_name, style, use_focus_when_placed,
};
use crate::primitives::roving::{self, Axis};
use crate::primitives::state::{
    Collection, Controllable, Member, disabled_flags, position, use_controllable, use_member,
};

#[derive(Clone, Copy)]
struct SelectContext {
    value: Controllable<String>,
    open: Controllable<bool>,
    disabled: bool,
    trigger: Signal<String>,
    content: Signal<String>,
    items: Collection,
    typed: Signal<String>,
    name: Signal<Option<String>>,
}

impl SelectContext {
    fn selected_id(&self) -> Option<String> {
        let value = self.value.peek();
        let items = self.items.peek();
        items
            .iter()
            .find(|member| member.value == value)
            .or_else(|| items.iter().find(|member| !member.disabled))
            .map(|member| member.id.clone())
    }
}

/// A dropdown for choosing one value from a list.
#[component]
pub fn Select(
    /// The chosen value; controlled when `Some`.
    #[props(default)]
    value: ReadSignal<Option<String>>,
    #[props(default)] default_value: String,
    #[props(default)] on_value_change: Option<EventHandler<String>>,
    /// Controlled when `Some`.
    #[props(default)]
    open: ReadSignal<Option<bool>>,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    #[props(default)] name: Option<String>,
    #[props(default)] disabled: bool,
    children: Element,
) -> Element {
    let chosen = use_controllable(value, move || default_value, on_value_change);
    let shown = use_controllable(open, || false, on_open_change);
    let base = use_hook(|| dom::next_id("select"));
    let context = use_context_provider(|| SelectContext {
        value: chosen,
        open: shown,
        disabled,
        trigger: Signal::new(format!("{base}-trigger")),
        content: Signal::new(format!("{base}-content")),
        items: Signal::new(Vec::new()),
        typed: Signal::new(String::new()),
        name: Signal::new(name),
    });
    let submitted = context.name.peek().clone();
    rsx! {
        {children}
        if let Some(name) = submitted {
            input { r#type: "hidden", name, value: "{context.value.get()}" }
        }
    }
}

/// A labelled group of options.
#[component]
pub fn SelectGroup(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { role: "group", "data-slot": "select-group", ..attributes, {children} }
    }
}

/// The chosen option's label in the trigger, or `placeholder` when none is chosen.
#[component]
pub fn SelectValue(#[props(default)] placeholder: Option<String>) -> Element {
    let select = use_context::<SelectContext>();
    let value = select.value.get();
    let label = select
        .items
        .read()
        .iter()
        .find(|member| !value.is_empty() && member.value == value)
        .map(|member| member.label.clone());
    rsx! {
        span { "data-slot": "select-value", style: "pointer-events: none;",
            match (label, value.is_empty()) {
                (Some(label), _) => rsx! { "{label}" },
                (None, false) => rsx! { "{value}" },
                (None, true) => rsx! { {placeholder.clone().unwrap_or_default()} },
            }
        }
    }
}

/// `size` of [`SelectTrigger`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectSize {
    #[default]
    Default,
    Sm,
}

/// The button showing the chosen value; it opens the list.
#[component]
pub fn SelectTrigger(
    #[props(default)] size: SelectSize,
    #[props(default)] id: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let select = use_context::<SelectContext>();
    let open = select.open.get();
    let empty = select.value.get().is_empty();
    let trigger = id.unwrap_or_else(|| select.trigger.peek().clone());
    if *select.trigger.peek() != trigger {
        let mut ids = select.trigger;
        ids.set(trigger.clone());
    }
    rsx! {
        button {
            r#type: "button",
            id: "{trigger}",
            role: "combobox",
            "aria-controls": "{select.content}",
            "aria-expanded": open,
            "aria-autocomplete": "none",
            "data-slot": "select-trigger",
            "data-size": if size == SelectSize::Sm { "sm" } else { "default" },
            "data-state": if open { "open" } else { "closed" },
            "data-placeholder": empty.then_some(""),
            disabled: select.disabled,
            class: merge(
                "sh:flex sh:w-fit sh:items-center sh:justify-between sh:gap-2 sh:rounded-md sh:border sh:border-input sh:bg-transparent sh:px-3 sh:py-2 sh:text-sm sh:whitespace-nowrap sh:shadow-xs sh:transition-[color,box-shadow] sh:outline-none sh:focus-visible:border-ring sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:disabled:cursor-not-allowed sh:disabled:opacity-50 sh:aria-invalid:border-destructive sh:aria-invalid:ring-destructive/20 sh:data-[placeholder]:text-muted-foreground sh:data-[size=default]:h-9 sh:data-[size=sm]:h-8 sh:*:data-[slot=select-value]:line-clamp-1 sh:*:data-[slot=select-value]:flex sh:*:data-[slot=select-value]:items-center sh:*:data-[slot=select-value]:gap-2 sh:dark:bg-input/30 sh:dark:hover:bg-input/50 sh:dark:aria-invalid:ring-destructive/40 sh:[&_svg]:pointer-events-none sh:[&_svg]:shrink-0 sh:[&_svg:not([class*='size-'])]:size-4 sh:[&_svg:not([class*='text-'])]:text-muted-foreground",
                &class,
            ),
            onclick: move |_| select.open.set(!select.open.peek()),
            onkeydown: move |event: KeyboardEvent| {
                if matches!(event.key().to_string().as_str(), "ArrowDown" | "ArrowUp" | "Enter" | " ") {
                    event.prevent_default();
                    select.open.set(true);
                }
            },
            ..attributes,
            {children}
            ChevronDownIcon { class: "sh:size-4 sh:opacity-50" }
        }
    }
}

/// The floating list of options.
#[component]
pub fn SelectContent(
    #[props(default = Align::Start)] align: Align,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let select = use_context::<SelectContext>();
    let placement = use_signal(|| None::<Placement>);
    let open = select.open.get();
    use_focus_when_placed(
        move || select.open.get(),
        placement,
        move || {
            if let Some(id) = select.selected_id() {
                dom::focus(&id);
            }
        },
    );
    let content = select.content.peek().clone();
    let trigger = select.trigger.peek().clone();
    let shown = placement().map_or(Side::Bottom, |at| at.side);
    rsx! {
        if open {
            Positioner {
                anchor: Anchor::Element(trigger.clone()),
                content: content.clone(),
                side: Side::Bottom,
                align,
                offset: 4.0,
                placement,
                dismiss: move |_| select.open.set(false),
                inside: vec![trigger.clone(), content.clone()],
            }
        }
        div {
            id: "{content}",
            role: "listbox",
            "aria-labelledby": "{trigger}",
            "data-slot": "select-content",
            "data-state": if open { "open" } else { "closed" },
            "data-side": side_name(shown),
            "data-align": align_name(align),
            hidden: !open,
            style: style(placement()),
            class: merge(
                &join(&[
                    "sh:relative sh:z-50 sh:min-w-[8rem] sh:overflow-x-hidden sh:overflow-y-auto sh:rounded-md sh:border sh:bg-popover sh:text-popover-foreground sh:shadow-md sh:data-[side=bottom]:slide-in-from-top-2 sh:data-[side=left]:slide-in-from-right-2 sh:data-[side=right]:slide-in-from-left-2 sh:data-[side=top]:slide-in-from-bottom-2 sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=closed]:zoom-out-95 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0 sh:data-[state=open]:zoom-in-95",
                    "sh:data-[side=bottom]:translate-y-1 sh:data-[side=left]:-translate-x-1 sh:data-[side=right]:translate-x-1 sh:data-[side=top]:-translate-y-1",
                ]),
                &class,
            ),
            ..attributes,
            div { class: "sh:p-1", {children} }
        }
    }
}

/// A heading inside the list.
#[component]
pub fn SelectLabel(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { "data-slot": "select-label", class: merge("sh:px-2 sh:py-1.5 sh:text-xs sh:text-muted-foreground", &class), ..attributes, {children} }
    }
}

/// One option of the list.
#[component]
pub fn SelectItem(
    value: String,
    /// The label [`SelectValue`] shows and typeahead matches; the value when absent.
    #[props(default)]
    text_value: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut select = use_context::<SelectContext>();
    let id = use_hook(|| dom::next_id("select-item"));
    use_member(
        select.items,
        Member {
            id: id.clone(),
            value: value.clone(),
            label: text_value.unwrap_or_else(|| value.clone()),
            disabled,
        },
    );
    let selected = select.value.get() == value;
    let choose = value.clone();
    let key_id = id.clone();
    let hover_id = id.clone();
    let pick = move |chosen: String| {
        select.value.set(chosen);
        select.open.set(false);
        dom::focus(&select.trigger.peek());
    };
    rsx! {
        div {
            id: "{id}",
            role: "option",
            tabindex: "-1",
            "aria-selected": selected,
            "aria-disabled": disabled.then_some("true"),
            "data-slot": "select-item",
            "data-state": if selected { "checked" } else { "unchecked" },
            "data-disabled": disabled.then_some(""),
            class: merge(
                "sh:relative sh:flex sh:w-full sh:cursor-default sh:items-center sh:gap-2 sh:rounded-sm sh:py-1.5 sh:pr-8 sh:pl-2 sh:text-sm sh:outline-hidden sh:select-none sh:focus:bg-accent sh:focus:text-accent-foreground sh:data-[disabled]:pointer-events-none sh:data-[disabled]:opacity-50 sh:[&_svg]:pointer-events-none sh:[&_svg]:shrink-0 sh:[&_svg:not([class*='size-'])]:size-4 sh:[&_svg:not([class*='text-'])]:text-muted-foreground sh:*:[span]:last:flex sh:*:[span]:last:items-center sh:*:[span]:last:gap-2",
                &class,
            ),
            onclick: {
                let choose = choose.clone();
                move |_| {
                    if !disabled {
                        pick(choose.clone());
                    }
                }
            },
            onmouseenter: move |_| {
                if !disabled {
                    dom::focus(&hover_id);
                }
            },
            onkeydown: move |event: KeyboardEvent| {
                let key = event.key().to_string();
                if key == "Enter" || key == " " {
                    event.prevent_default();
                    if !disabled {
                        pick(choose.clone());
                    }
                    return;
                }
                let members = select.items.peek().clone();
                let current = position(&members, &key_id);
                if let Some(next) = roving::step(current, &disabled_flags(&members), &key, Axis::Vertical, false, false) {
                    event.prevent_default();
                    dom::focus(&members[next].id);
                    return;
                }
                let mut chars = key.chars();
                if let (Some(ch), None) = (chars.next(), chars.next()) {
                    let query = format!("{}{ch}", select.typed.peek());
                    let labels: Vec<String> = members.iter().map(|member| member.label.clone()).collect();
                    if let Some(next) = roving::typeahead(&labels, &disabled_flags(&members), current, &query) {
                        dom::focus(&members[next].id);
                        select.typed.set(query);
                    } else {
                        select.typed.set(String::new());
                    }
                }
            },
            ..attributes,
            span {
                "data-slot": "select-item-indicator",
                class: "sh:absolute sh:right-2 sh:flex sh:size-3.5 sh:items-center sh:justify-center",
                if selected {
                    CheckIcon { class: "sh:size-4" }
                }
            }
            span { {children} }
        }
    }
}

/// A rule between groups of options.
#[component]
pub fn SelectSeparator(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        div { "aria-hidden": "true", "data-slot": "select-separator", class: merge("sh:pointer-events-none sh:-mx-1 sh:my-1 sh:h-px sh:bg-border", &class) }
    }
}

/// The up-arrow strip at the top of a long list.
#[component]
pub fn SelectScrollUpButton(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        div { "aria-hidden": "true", "data-slot": "select-scroll-up-button", hidden: true, class: merge("sh:flex sh:cursor-default sh:items-center sh:justify-center sh:py-1", &class),
            ChevronUpIcon { class: "sh:size-4" }
        }
    }
}

/// The down-arrow strip at the bottom of a long list.
#[component]
pub fn SelectScrollDownButton(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        div { "aria-hidden": "true", "data-slot": "select-scroll-down-button", hidden: true, class: merge("sh:flex sh:cursor-default sh:items-center sh:justify-center sh:py-1", &class),
            ChevronDownIcon { class: "sh:size-4" }
        }
    }
}
