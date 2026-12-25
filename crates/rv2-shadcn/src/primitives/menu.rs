//! The menu shared by DropdownMenu, ContextMenu and Menubar: the WAI-ARIA
//! menu pattern on top of [`super::floating`] and [`super::roving`].
//!
//! - The content is a `role="menu"`; items are `menuitem`,
//!   `menuitemcheckbox` or `menuitemradio`, focused with `tabindex="-1"`.
//! - ArrowUp/ArrowDown, Home and End move focus (looping), a printable key
//!   jumps by typeahead, Enter and Space activate, Escape and a press outside
//!   close, and the pointer focuses the item it moves over.
//! - A sub-menu opens on hover, ArrowRight or Enter on its trigger and closes
//!   on ArrowLeft.
//!
//! Each component module wraps these parts with its own names and `slot`.

use dioxus::prelude::*;

use super::floating::{
    Align, Anchor, Placement, Positioner, Side, align_name, side_name, style, use_focus_when_placed,
};
use super::roving::{self, Axis};
use super::state::{
    Collection, Controllable, Member, disabled_flags, position, use_controllable, use_member,
};
use crate::class::merge;
use crate::dom;
use crate::icons::{CheckIcon, ChevronRightIcon, CircleIcon};

/// `variant` of a menu item: destructive items are tinted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuItemVariant {
    #[default]
    Default,
    Destructive,
}

/// The root state of one menu.
#[derive(Clone, Copy)]
pub struct MenuContext {
    pub open: Controllable<bool>,
    pub trigger: Signal<String>,
    pub content: Signal<String>,
    pub anchor: Signal<Anchor>,
}

/// The items of the menu (or sub-menu) a part sits in, for roving focus.
#[derive(Clone, Copy)]
struct Items {
    members: Collection,
    typed: Signal<String>,
}

#[derive(Clone, Copy)]
struct SubContext {
    open: Signal<bool>,
    trigger: Signal<String>,
    content: Signal<String>,
}

#[derive(Clone, Copy)]
struct RadioContext {
    value: Controllable<String>,
}

/// Provides a menu's root state.
pub fn use_menu(
    stem: &'static str,
    open: ReadSignal<Option<bool>>,
    default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
) -> MenuContext {
    let state = use_controllable(open, move || default_open, on_open_change);
    let base = use_hook(|| dom::next_id(stem));
    let trigger = format!("{base}-trigger");
    let anchor = Anchor::Element(trigger.clone());
    use_context_provider(|| MenuContext {
        open: state,
        trigger: Signal::new(trigger),
        content: Signal::new(format!("{base}-content")),
        anchor: Signal::new(anchor),
    })
}

fn state_name(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

fn focus_first(members: &[Member]) {
    if let Some(first) = members.iter().find(|member| !member.disabled) {
        dom::focus(&first.id);
    }
}

/// Moves focus within `items` for `key`; true when the key was used.
fn rove(items: Items, from: &str, key: &str) -> bool {
    let mut typed = items.typed;
    let members = items.members.peek().clone();
    let current = position(&members, from);
    if let Some(next) = roving::step(
        current,
        &disabled_flags(&members),
        key,
        Axis::Vertical,
        false,
        true,
    ) {
        dom::focus(&members[next].id);
        return true;
    }
    let mut chars = key.chars();
    if let (Some(ch), None) = (chars.next(), chars.next())
        && !ch.is_control()
        && ch != ' '
    {
        let query = format!("{}{ch}", typed.peek());
        let labels: Vec<String> = members.iter().map(|member| member.label.clone()).collect();
        let found =
            roving::typeahead(&labels, &disabled_flags(&members), current, &query).or_else(|| {
                roving::typeahead(&labels, &disabled_flags(&members), current, &ch.to_string())
            });
        if let Some(next) = found {
            dom::focus(&members[next].id);
        }
        typed.set(if found.is_some() {
            query
        } else {
            String::new()
        });
        return true;
    }
    false
}

/// The button that opens the menu.
#[component]
pub(crate) fn MenuTrigger(
    slot: &'static str,
    #[props(default)] as_child: bool,
    class: Option<String>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let menu = use_context::<MenuContext>();
    let open = menu.open.get();
    if as_child {
        return rsx! {
        span {
            style: "display: contents;",
            id: "{menu.trigger}",
            "data-slot": slot,
            "data-state": state_name(open),
            "aria-haspopup": "menu",
            "aria-expanded": open,
            "aria-controls": "{menu.content}",
            class: merge("", &class),
            onclick: move |_| menu.open.set(!menu.open.peek()),
            onkeydown: move |event: KeyboardEvent| {
                if matches!(event.key().to_string().as_str(), "ArrowDown" | "Enter" | " ") {
                    event.prevent_default();
                    menu.open.set(true);
                }
            },
            ..attributes,
            {children}
        }
        };
    }
    rsx! {
        button {
            r#type: "button",
            id: "{menu.trigger}",
            "data-slot": slot,
            "data-state": state_name(open),
            "aria-haspopup": "menu",
            "aria-expanded": open,
            "aria-controls": "{menu.content}",
            class: merge("", &class),
            onclick: move |_| menu.open.set(!menu.open.peek()),
            onkeydown: move |event: KeyboardEvent| {
                if matches!(event.key().to_string().as_str(), "ArrowDown" | "Enter" | " ") {
                    event.prevent_default();
                    menu.open.set(true);
                }
            },
            ..attributes,
            {children}
        }
    }
}

/// The floating `role="menu"` panel, mounted while the menu is open.
#[component]
pub(crate) fn MenuContent(
    slot: &'static str,
    side: Side,
    align: Align,
    offset: f64,
    base_class: &'static str,
    class: Option<String>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let menu = use_context::<MenuContext>();
    if !menu.open.get() {
        return rsx! {};
    }
    rsx! {
        MenuPanel { slot, side, align, offset, base_class, class, attributes, {children} }
    }
}

#[component]
fn MenuPanel(
    slot: &'static str,
    side: Side,
    align: Align,
    offset: f64,
    base_class: &'static str,
    class: Option<String>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let menu = use_context::<MenuContext>();
    let placement = use_signal(|| None::<Placement>);
    let members: Collection = use_signal(Vec::new);
    let items = use_context_provider(|| Items {
        members,
        typed: Signal::new(String::new()),
    });
    use_focus_when_placed(
        || true,
        placement,
        move || focus_first(&items.members.peek()),
    );
    let content = menu.content.peek().clone();
    let trigger = menu.trigger.peek().clone();
    let shown = placement().map_or(side, |at| at.side);
    rsx! {
        Positioner {
            anchor: menu.anchor.peek().clone(),
            content: content.clone(),
            side,
            align,
            offset,
            placement,
            dismiss: move |_| menu.open.set(false),
            inside: vec![trigger, content.clone()],
        }
        div {
            id: "{content}",
            role: "menu",
            tabindex: "-1",
            "aria-labelledby": "{menu.trigger}",
            "aria-orientation": "vertical",
            "data-slot": slot,
            "data-state": "open",
            "data-side": side_name(shown),
            "data-align": align_name(align),
            style: style(placement()),
            class: merge(base_class, &class),
            onkeydown: move |event: KeyboardEvent| {
                match event.key().to_string().as_str() {
                    "Tab" => menu.open.set(false),
                    // Focus is on an item, which unmounts with the panel:
                    // without this it falls to <body>. Radix returns it.
                    "Escape" => {
                        menu.open.set(false);
                        dom::focus(&menu.trigger.peek());
                    }
                    _ => {}
                }
            },
            ..attributes,
            {children}
        }
    }
}

/// What kind of item, for its role and ARIA state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ItemKind {
    Plain,
    Checkbox(bool),
    Radio(bool),
}

/// One menu item of any kind.
#[component]
pub(crate) fn MenuItem(
    slot: &'static str,
    kind: ItemKind,
    base_class: &'static str,
    #[props(default)] label: Option<String>,
    #[props(default)] inset: bool,
    #[props(default)] destructive: bool,
    #[props(default)] disabled: bool,
    #[props(default)] on_select: Option<EventHandler<()>>,
    #[props(default)] class: Option<String>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let menu = use_context::<MenuContext>();
    let items = use_context::<Items>();
    let id = use_hook(|| dom::next_id("menu-item"));
    use_member(
        items.members,
        Member {
            id: id.clone(),
            value: String::new(),
            label: label.unwrap_or_default(),
            disabled,
        },
    );
    let (role, checked) = match kind {
        ItemKind::Plain => ("menuitem", None),
        ItemKind::Checkbox(on) => ("menuitemcheckbox", Some(on)),
        ItemKind::Radio(on) => ("menuitemradio", Some(on)),
    };
    let activate = move || {
        if disabled {
            return;
        }
        if let Some(handler) = on_select {
            handler.call(());
        }
        menu.open.set(false);
        dom::focus(&menu.trigger.peek());
    };
    let hover_id = id.clone();
    let key_id = id.clone();
    rsx! {
        div {
            id: "{id}",
            role,
            tabindex: "-1",
            "aria-checked": checked,
            "aria-disabled": disabled.then_some("true"),
            "data-slot": slot,
            "data-inset": inset.then_some(""),
            "data-variant": if destructive { "destructive" } else { "default" },
            "data-disabled": disabled.then_some(""),
            "data-state": checked.map(|on| if on { "checked" } else { "unchecked" }),
            class: merge(base_class, &class),
            onclick: move |_| activate(),
            onmouseenter: move |_| {
                if !disabled {
                    dom::focus(&hover_id);
                }
            },
            onkeydown: move |event: KeyboardEvent| {
                let key = event.key().to_string();
                if key == "Enter" || key == " " {
                    event.prevent_default();
                    activate();
                } else if rove(items, &key_id, &key) {
                    event.prevent_default();
                }
            },
            ..attributes,
            if let Some(on) = checked {
                span { class: "sh:pointer-events-none sh:absolute sh:left-2 sh:flex sh:size-3.5 sh:items-center sh:justify-center",
                    if on {
                        if matches!(kind, ItemKind::Radio(_)) {
                            CircleIcon { class: "sh:size-2 sh:fill-current" }
                        } else {
                            CheckIcon { class: "sh:size-4" }
                        }
                    }
                }
            }
            {children}
        }
    }
}

/// A radio group inside a menu; its items read and set its value.
#[component]
pub(crate) fn MenuRadioGroup(
    slot: &'static str,
    value: ReadSignal<Option<String>>,
    default_value: String,
    on_value_change: Option<EventHandler<String>>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let state = use_controllable(value, move || default_value, on_value_change);
    use_context_provider(|| RadioContext { value: state });
    rsx! {
        div { role: "group", "data-slot": slot, ..attributes, {children} }
    }
}

/// The current value of the enclosing menu radio group, and its setter.
pub(crate) fn use_menu_radio() -> Option<Controllable<String>> {
    try_use_context::<RadioContext>().map(|radio| radio.value)
}

/// A sub-menu's root state.
#[component]
pub(crate) fn MenuSub(children: Element) -> Element {
    let base = use_hook(|| dom::next_id("menu-sub"));
    use_context_provider(|| SubContext {
        open: Signal::new(false),
        trigger: Signal::new(format!("{base}-trigger")),
        content: Signal::new(format!("{base}-content")),
    });
    rsx! { {children} }
}

/// The item that opens a sub-menu.
#[component]
pub(crate) fn MenuSubTrigger(
    slot: &'static str,
    base_class: &'static str,
    inset: bool,
    class: Option<String>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut sub = use_context::<SubContext>();
    let items = use_context::<Items>();
    let id = sub.trigger.peek().clone();
    use_member(
        items.members,
        Member {
            id: id.clone(),
            value: String::new(),
            label: String::new(),
            disabled: false,
        },
    );
    let open = (sub.open)();
    let key_id = id.clone();
    let hover_id = id.clone();
    rsx! {
        div {
            id: "{id}",
            role: "menuitem",
            tabindex: "-1",
            "aria-haspopup": "menu",
            "aria-expanded": open,
            "aria-controls": "{sub.content}",
            "data-slot": slot,
            "data-inset": inset.then_some(""),
            "data-state": state_name(open),
            class: merge(base_class, &class),
            onclick: move |_| sub.open.set(true),
            onmouseenter: move |_| {
                dom::focus(&hover_id);
                sub.open.set(true);
            },
            onkeydown: move |event: KeyboardEvent| {
                let key = event.key().to_string();
                if key == "ArrowRight" || key == "Enter" || key == " " {
                    event.prevent_default();
                    sub.open.set(true);
                } else if rove(items, &key_id, &key) {
                    event.prevent_default();
                }
            },
            ..attributes,
            {children}
            ChevronRightIcon { class: "sh:ml-auto sh:size-4" }
        }
    }
}

/// A sub-menu's panel, beside its trigger.
#[component]
pub(crate) fn MenuSubContent(
    slot: &'static str,
    base_class: &'static str,
    class: Option<String>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let sub = use_context::<SubContext>();
    if !(sub.open)() {
        return rsx! {};
    }
    rsx! {
        SubPanel { slot, base_class, class, attributes, {children} }
    }
}

#[component]
fn SubPanel(
    slot: &'static str,
    base_class: &'static str,
    class: Option<String>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut sub = use_context::<SubContext>();
    let placement = use_signal(|| None::<Placement>);
    let members: Collection = use_signal(Vec::new);
    let items = use_context_provider(|| Items {
        members,
        typed: Signal::new(String::new()),
    });
    use_focus_when_placed(
        || true,
        placement,
        move || focus_first(&items.members.peek()),
    );
    let content = sub.content.peek().clone();
    let trigger = sub.trigger.peek().clone();
    let back = trigger.clone();
    let shown = placement().map_or(Side::Right, |at| at.side);
    rsx! {
        Positioner {
            anchor: Anchor::Element(trigger),
            content: content.clone(),
            side: Side::Right,
            align: Align::Start,
            offset: 0.0,
            placement,
        }
        div {
            id: "{content}",
            role: "menu",
            tabindex: "-1",
            "data-slot": slot,
            "data-state": "open",
            "data-side": side_name(shown),
            style: style(placement()),
            class: merge(base_class, &class),
            onmouseleave: move |_| sub.open.set(false),
            onkeydown: move |event: KeyboardEvent| {
                if event.key().to_string() == "ArrowLeft" {
                    event.prevent_default();
                    event.stop_propagation();
                    sub.open.set(false);
                    dom::focus(&back);
                }
            },
            ..attributes,
            {children}
        }
    }
}
