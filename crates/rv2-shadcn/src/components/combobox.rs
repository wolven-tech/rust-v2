//! shadcn's `combobox` (`@base-ui/react` Combobox): a text input that filters
//! a listbox of options as you type, single or multiple, with chips for a
//! multiple selection.
//!
//! The input keeps focus and is a `role="combobox"`; ArrowUp/ArrowDown move
//! the highlighted option (`aria-activedescendant`, `data-highlighted`),
//! Enter picks it, Escape and a press outside close the list. Filtering and
//! ranking are [`crate::primitives::filter`].
//!
//! Port losses: base-ui's virtualised collections, `itemToString` and
//! custom filters are not ported; an option's label is its `label` prop.

use dioxus::prelude::*;

use super::button::{ButtonSize, ButtonVariant, button_variants};
use super::input::INPUT_CLASS;
use super::input_group::{InputGroup, InputGroupAddon, InputGroupAlign};
use crate::class::{join, merge};
use crate::dom;
use crate::icons::{CheckIcon, ChevronDownIcon, XIcon};
use crate::primitives::filter;
use crate::primitives::floating::{Align, Anchor, Placement, Positioner, Side, side_name, style};
use crate::primitives::state::{Collection, Controllable, Member, use_controllable, use_member};

#[derive(Clone, Copy)]
struct ComboboxContext {
    value: Controllable<Vec<String>>,
    multiple: bool,
    open: Signal<bool>,
    query: Signal<String>,
    items: Collection,
    highlighted: Signal<Option<String>>,
    input: Signal<String>,
    anchor: Signal<String>,
    list: Signal<String>,
}

impl ComboboxContext {
    fn ranked(&self) -> Vec<Member> {
        let members = self.items.read().clone();
        let rows: Vec<(String, Vec<String>)> = members
            .iter()
            .map(|member| (member.label.clone(), Vec::new()))
            .collect();
        filter::rank(&rows, &self.query.read())
            .into_iter()
            .filter(|&at| !members[at].disabled)
            .map(|at| members[at].clone())
            .collect()
    }

    fn pick(&self, value: String) {
        let mut chosen = self.value.peek();
        if self.multiple {
            if chosen.contains(&value) {
                chosen.retain(|item| item != &value);
            } else {
                chosen.push(value);
            }
        } else {
            chosen = vec![value];
            let mut open = self.open;
            open.set(false);
        }
        self.value.set(chosen);
        let mut query = self.query;
        query.set(String::new());
    }

    fn label_of(&self, value: &str) -> String {
        self.items
            .read()
            .iter()
            .find(|member| member.value == value)
            .map_or_else(|| value.to_string(), |member| member.label.clone())
    }
}

/// A text field that filters a list of options as you type.
#[component]
pub fn Combobox(
    /// The chosen values; controlled when `Some`.
    #[props(default)]
    value: ReadSignal<Option<Vec<String>>>,
    #[props(default)] default_value: Vec<String>,
    #[props(default)] on_value_change: Option<EventHandler<Vec<String>>>,
    /// Lets several values be chosen, shown as chips.
    #[props(default)]
    multiple: bool,
    children: Element,
) -> Element {
    let chosen = use_controllable(value, move || default_value, on_value_change);
    let base = use_hook(|| dom::next_id("combobox"));
    use_context_provider(|| ComboboxContext {
        value: chosen,
        multiple,
        open: Signal::new(false),
        query: Signal::new(String::new()),
        items: Signal::new(Vec::new()),
        highlighted: Signal::new(None),
        input: Signal::new(format!("{base}-input")),
        anchor: Signal::new(format!("{base}-anchor")),
        list: Signal::new(format!("{base}-list")),
    });
    rsx! { {children} }
}

/// The id of the element the list is placed against (shadcn's `useComboboxAnchor`).
pub fn use_combobox_anchor() -> String {
    use_context::<ComboboxContext>().anchor.peek().clone()
}

/// The chosen value's label, for a custom trigger.
#[component]
pub fn ComboboxValue(#[props(default)] placeholder: Option<String>) -> Element {
    let combobox = use_context::<ComboboxContext>();
    let labels: Vec<String> = combobox
        .value
        .get()
        .iter()
        .map(|value| combobox.label_of(value))
        .collect();
    let text = if labels.is_empty() {
        placeholder.unwrap_or_default()
    } else {
        labels.join(", ")
    };
    rsx! { span { "data-slot": "combobox-value", "{text}" } }
}

/// The button that opens and closes the list.
#[component]
pub fn ComboboxTrigger(#[props(default)] class: Option<String>, children: Element) -> Element {
    let mut combobox = use_context::<ComboboxContext>();
    let open = (combobox.open)();
    rsx! {
        button {
            r#type: "button",
            "data-slot": "combobox-trigger",
            "aria-label": "Open",
            "aria-expanded": open,
            tabindex: "-1",
            class: merge(
                &join(&[
                    button_variants(ButtonVariant::Ghost, ButtonSize::IconXs).as_str(),
                    "sh:[&_svg:not([class*='size-'])]:size-4 sh:group-has-data-[slot=combobox-clear]/input-group:hidden sh:data-pressed:bg-transparent",
                ]),
                &class,
            ),
            onclick: move |_| {
                let open = *combobox.open.peek();
                combobox.open.set(!open);
                dom::focus(&combobox.input.peek());
            },
            {children}
            ChevronDownIcon { class: "sh:pointer-events-none sh:size-4 sh:text-muted-foreground" }
        }
    }
}

/// A button that clears the choice and the search.
#[component]
pub fn ComboboxClear(
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
) -> Element {
    let mut combobox = use_context::<ComboboxContext>();
    rsx! {
        button {
            r#type: "button",
            "data-slot": "combobox-clear",
            "aria-label": "Clear",
            disabled,
            class: merge(&button_variants(ButtonVariant::Ghost, ButtonSize::IconXs), &class),
            onclick: move |_| {
                combobox.value.set(Vec::new());
                combobox.query.set(String::new());
            },
            XIcon { class: "sh:pointer-events-none" }
        }
    }
}

fn input_keys(mut combobox: ComboboxContext, event: &KeyboardEvent) {
    let ranked = combobox.ranked();
    let at = combobox
        .highlighted
        .peek()
        .as_ref()
        .and_then(|id| ranked.iter().position(|item| &item.id == id));
    match event.key().to_string().as_str() {
        "ArrowDown" => {
            event.prevent_default();
            combobox.open.set(true);
            if !ranked.is_empty() {
                let next = at.map_or(0, |at| (at + 1).min(ranked.len() - 1));
                combobox.highlighted.set(Some(ranked[next].id.clone()));
            }
        }
        "ArrowUp" if !ranked.is_empty() => {
            event.prevent_default();
            let next = at.map_or(0, |at| at.saturating_sub(1));
            combobox.highlighted.set(Some(ranked[next].id.clone()));
        }
        "Enter" => {
            if let Some(item) = at.and_then(|at| ranked.get(at)) {
                event.prevent_default();
                combobox.pick(item.value.clone());
            }
        }
        "Escape" => combobox.open.set(false),
        "Backspace" if combobox.multiple && combobox.query.peek().is_empty() => {
            let mut chosen = combobox.value.peek();
            chosen.pop();
            combobox.value.set(chosen);
        }
        _ => {}
    }
}

/// The search input, in an input group with the trigger and clear buttons.
#[component]
pub fn ComboboxInput(
    #[props(default)] placeholder: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default = true)] show_trigger: bool,
    #[props(default)] show_clear: bool,
    #[props(default)] class: Option<String>,
    children: Element,
) -> Element {
    let combobox = use_context::<ComboboxContext>();
    let anchor = combobox.anchor.peek().clone();
    rsx! {
        div { id: "{anchor}", style: "display: contents;",
            InputGroup { class: merge("sh:w-auto", &class),
                ComboboxField { placeholder, disabled }
                InputGroupAddon { align: InputGroupAlign::InlineEnd,
                    if show_trigger {
                        ComboboxTrigger {}
                    }
                    if show_clear {
                        ComboboxClear { disabled }
                    }
                }
                {children}
            }
        }
    }
}

#[component]
fn ComboboxField(
    placeholder: Option<String>,
    disabled: bool,
    #[props(default)] class: Option<String>,
) -> Element {
    let mut combobox = use_context::<ComboboxContext>();
    let open = (combobox.open)();
    let shown = if combobox.multiple || open || !combobox.query.read().is_empty() {
        combobox.query.read().clone()
    } else {
        combobox
            .value
            .get()
            .first()
            .map(|value| combobox.label_of(value))
            .unwrap_or_default()
    };
    rsx! {
        input {
            id: "{combobox.input}",
            "data-slot": "input-group-control",
            role: "combobox",
            "aria-expanded": open,
            "aria-controls": "{combobox.list}",
            "aria-autocomplete": "list",
            "aria-activedescendant": combobox.highlighted.read().clone(),
            autocomplete: "off",
            disabled,
            placeholder,
            value: "{shown}",
            class: merge(
                &merge(INPUT_CLASS, &Some("sh:flex-1 sh:rounded-none sh:border-0 sh:bg-transparent sh:shadow-none sh:focus-visible:ring-0 sh:dark:bg-transparent".to_string())),
                &class,
            ),
            onfocus: move |_| combobox.open.set(true),
            oninput: move |event: FormEvent| {
                combobox.query.set(event.value());
                combobox.highlighted.set(None);
                combobox.open.set(true);
            },
            onkeydown: move |event: KeyboardEvent| input_keys(combobox, &event),
        }
    }
}

/// The floating list of options, under the input.
#[component]
pub fn ComboboxContent(
    #[props(default = Side::Bottom)] side: Side,
    #[props(default = 6.0)] side_offset: f64,
    #[props(default = Align::Start)] align: Align,
    #[props(default)] class: Option<String>,
    children: Element,
) -> Element {
    let mut combobox = use_context::<ComboboxContext>();
    let placement = use_signal(|| None::<Placement>);
    let open = (combobox.open)();
    let anchor = combobox.anchor.peek().clone();
    let content = format!("{}-content", combobox.list.peek());
    let empty = combobox.ranked().is_empty();
    let shown = placement().map_or(side, |at| at.side);
    rsx! {
        if open {
            Positioner {
                anchor: Anchor::Element(anchor.clone()),
                content: content.clone(),
                side,
                align,
                offset: side_offset,
                placement,
                dismiss: move |_| combobox.open.set(false),
                inside: vec![anchor, content.clone()],
            }
        }
        div {
            id: "{content}",
            "data-slot": "combobox-content",
            "data-open": open.then_some(""),
            "data-closed": (!open).then_some(""),
            "data-empty": empty.then_some(""),
            "data-side": side_name(shown),
            hidden: !open,
            style: style(placement()),
            class: merge(
                "sh:group/combobox-content sh:relative sh:max-h-96 sh:min-w-48 sh:overflow-hidden sh:rounded-md sh:bg-popover sh:text-popover-foreground sh:shadow-md sh:ring-1 sh:ring-foreground/10 sh:duration-100 sh:data-[side=bottom]:slide-in-from-top-2 sh:data-[side=left]:slide-in-from-right-2 sh:data-[side=right]:slide-in-from-left-2 sh:data-[side=top]:slide-in-from-bottom-2 sh:data-open:animate-in sh:data-open:fade-in-0 sh:data-open:zoom-in-95",
                &class,
            ),
            {children}
        }
    }
}

/// The listbox inside the content.
#[component]
pub fn ComboboxList(#[props(default)] class: Option<String>, children: Element) -> Element {
    let combobox = use_context::<ComboboxContext>();
    let empty = combobox.ranked().is_empty();
    rsx! {
        div {
            id: "{combobox.list}",
            role: "listbox",
            "aria-multiselectable": combobox.multiple.then_some("true"),
            "data-slot": "combobox-list",
            "data-empty": empty.then_some(""),
            style: "display: flex; flex-direction: column;",
            class: merge("sh:max-h-[min(calc(--spacing(96)---spacing(9)),calc(100vh---spacing(9)))] sh:scroll-py-1 sh:overflow-y-auto sh:p-1 sh:data-empty:p-0", &class),
            {children}
        }
    }
}

/// One option; hidden when it does not match the search.
#[component]
pub fn ComboboxItem(
    value: String,
    /// What the search matches and the input shows; the value when absent.
    #[props(default)]
    label: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    children: Element,
) -> Element {
    let mut combobox = use_context::<ComboboxContext>();
    let id = use_hook(|| dom::next_id("combobox-item"));
    use_member(
        combobox.items,
        Member {
            id: id.clone(),
            value: value.clone(),
            label: label.unwrap_or_else(|| value.clone()),
            disabled,
        },
    );
    let ranked = combobox.ranked();
    let Some(order) = ranked.iter().position(|member| member.id == id) else {
        return rsx! {};
    };
    let selected = combobox.value.get().contains(&value);
    let highlighted = combobox.highlighted.read().as_deref() == Some(id.as_str());
    let hover = id.clone();
    rsx! {
        div {
            id: "{id}",
            role: "option",
            "aria-selected": selected,
            "data-slot": "combobox-item",
            "data-selected": selected.then_some(""),
            "data-highlighted": highlighted.then_some(""),
            "data-disabled": disabled.then_some(""),
            style: "order: {order};",
            class: merge(
                "sh:relative sh:flex sh:w-full sh:cursor-default sh:items-center sh:gap-2 sh:rounded-sm sh:py-1.5 sh:pr-8 sh:pl-2 sh:text-sm sh:outline-hidden sh:select-none sh:data-highlighted:bg-accent sh:data-highlighted:text-accent-foreground sh:data-[disabled]:pointer-events-none sh:data-[disabled]:opacity-50 sh:[&_svg]:pointer-events-none sh:[&_svg]:shrink-0 sh:[&_svg:not([class*='size-'])]:size-4",
                &class,
            ),
            onmousedown: move |event: MouseEvent| event.prevent_default(),
            onmouseenter: move |_| combobox.highlighted.set(Some(hover.clone())),
            onclick: move |_| combobox.pick(value.clone()),
            {children}
            span { "data-slot": "combobox-item-indicator", class: "sh:pointer-events-none sh:absolute sh:right-2 sh:flex sh:size-4 sh:items-center sh:justify-center",
                if selected {
                    CheckIcon { class: "sh:pointer-events-none sh:size-4" }
                }
            }
        }
    }
}

/// A labelled group of options.
#[component]
pub fn ComboboxGroup(#[props(default)] class: Option<String>, children: Element) -> Element {
    rsx! { div { role: "group", "data-slot": "combobox-group", class: merge("", &class), {children} } }
}

/// A group's heading.
#[component]
pub fn ComboboxLabel(#[props(default)] class: Option<String>, children: Element) -> Element {
    rsx! {
        div { "data-slot": "combobox-label", class: merge("sh:px-2 sh:py-1.5 sh:text-xs sh:text-muted-foreground sh:pointer-coarse:px-3 sh:pointer-coarse:py-2 sh:pointer-coarse:text-sm", &class), {children} }
    }
}

/// Renders its children; options are registered by [`ComboboxItem`] itself.
#[component]
pub fn ComboboxCollection(children: Element) -> Element {
    rsx! { {children} }
}

/// Shown when no option matches the search.
#[component]
pub fn ComboboxEmpty(#[props(default)] class: Option<String>, children: Element) -> Element {
    let combobox = use_context::<ComboboxContext>();
    if !combobox.ranked().is_empty() {
        return rsx! {};
    }
    rsx! {
        div { "data-slot": "combobox-empty", class: merge("sh:flex sh:w-full sh:justify-center sh:py-2 sh:text-center sh:text-sm sh:text-muted-foreground", &class), {children} }
    }
}

/// A rule between groups.
#[component]
pub fn ComboboxSeparator(#[props(default)] class: Option<String>) -> Element {
    rsx! { div { role: "separator", "data-slot": "combobox-separator", class: merge("sh:-mx-1 sh:my-1 sh:h-px sh:bg-border", &class) } }
}

/// The chosen values as chips around the input, for a multiple combobox.
#[component]
pub fn ComboboxChips(#[props(default)] class: Option<String>, children: Element) -> Element {
    let combobox = use_context::<ComboboxContext>();
    rsx! {
        div {
            id: "{combobox.anchor}",
            "data-slot": "combobox-chips",
            class: merge(
                "sh:flex sh:min-h-9 sh:flex-wrap sh:items-center sh:gap-1.5 sh:rounded-md sh:border sh:border-input sh:bg-transparent sh:bg-clip-padding sh:px-2.5 sh:py-1.5 sh:text-sm sh:shadow-xs sh:transition-[color,box-shadow] sh:focus-within:border-ring sh:focus-within:ring-[3px] sh:focus-within:ring-ring/50 sh:has-aria-invalid:border-destructive sh:has-aria-invalid:ring-[3px] sh:has-aria-invalid:ring-destructive/20 sh:has-data-[slot=combobox-chip]:px-1.5 sh:dark:bg-input/30 sh:dark:has-aria-invalid:border-destructive/50 sh:dark:has-aria-invalid:ring-destructive/40",
                &class,
            ),
            {children}
        }
    }
}

/// One chosen value as a chip, with a remove button.
#[component]
pub fn ComboboxChip(
    value: String,
    #[props(default = true)] show_remove: bool,
    #[props(default)] class: Option<String>,
    children: Element,
) -> Element {
    let combobox = use_context::<ComboboxContext>();
    rsx! {
        div {
            "data-slot": "combobox-chip",
            class: merge(
                "sh:flex sh:h-[calc(--spacing(5.5))] sh:w-fit sh:items-center sh:justify-center sh:gap-1 sh:rounded-sm sh:bg-muted sh:px-1.5 sh:text-xs sh:font-medium sh:whitespace-nowrap sh:text-foreground sh:has-disabled:pointer-events-none sh:has-disabled:cursor-not-allowed sh:has-disabled:opacity-50 sh:has-data-[slot=combobox-chip-remove]:pr-0",
                &class,
            ),
            {children}
            if show_remove {
                button {
                    r#type: "button",
                    "data-slot": "combobox-chip-remove",
                    "aria-label": "Remove",
                    class: join(&[button_variants(ButtonVariant::Ghost, ButtonSize::IconXs).as_str(), "sh:-ml-1 sh:opacity-50 sh:hover:opacity-100"]),
                    onclick: move |_| {
                        let mut chosen = combobox.value.peek();
                        chosen.retain(|item| item != &value);
                        combobox.value.set(chosen);
                    },
                    XIcon { class: "sh:pointer-events-none" }
                }
            }
        }
    }
}

/// The search input inside a chips field.
#[component]
pub fn ComboboxChipsInput(
    #[props(default)] placeholder: Option<String>,
    #[props(default)] class: Option<String>,
) -> Element {
    rsx! {
        ComboboxField { placeholder, disabled: false, class: merge("sh:min-w-16 sh:flex-1 sh:outline-none sh:h-auto sh:p-0", &class) }
    }
}

/// Every chosen value as a [`ComboboxChip`], for a multiple combobox.
#[component]
pub fn ComboboxChosenChips() -> Element {
    let combobox = use_context::<ComboboxContext>();
    rsx! {
        for value in combobox.value.get() {
            ComboboxChip { key: "{value}", value: value.clone(), "{combobox.label_of(&value)}" }
        }
    }
}
