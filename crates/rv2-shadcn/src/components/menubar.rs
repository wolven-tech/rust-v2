//! shadcn's `menubar` (Radix Menubar): a row of menus, as in a desktop app.
//! ArrowLeft and ArrowRight move between the bar's triggers; while one menu
//! is open, hovering another trigger switches to it.

use dioxus::prelude::*;

use crate::class::merge;
pub use crate::primitives::floating::{Align, Side};
pub use crate::primitives::menu::MenuItemVariant;
use crate::primitives::menu::{
    ItemKind, MenuContent, MenuItem, MenuRadioGroup, MenuSub, MenuSubContent, MenuSubTrigger,
    use_menu, use_menu_radio,
};

const ITEM: &str = "sh:relative sh:flex sh:cursor-default sh:items-center sh:gap-2 sh:rounded-sm sh:px-2 sh:py-1.5 sh:text-sm sh:outline-hidden sh:select-none sh:focus:bg-accent sh:focus:text-accent-foreground sh:data-[disabled]:pointer-events-none sh:data-[disabled]:opacity-50 sh:data-[inset]:pl-8 sh:data-[variant=destructive]:text-destructive sh:data-[variant=destructive]:focus:bg-destructive/10 sh:data-[variant=destructive]:focus:text-destructive sh:dark:data-[variant=destructive]:focus:bg-destructive/20 sh:[&_svg]:pointer-events-none sh:[&_svg]:shrink-0 sh:[&_svg:not([class*='size-'])]:size-4 sh:[&_svg:not([class*='text-'])]:text-muted-foreground sh:data-[variant=destructive]:*:[svg]:text-destructive!";
const CHECK_ITEM: &str = "sh:relative sh:flex sh:cursor-default sh:items-center sh:gap-2 sh:rounded-sm sh:py-1.5 sh:pr-2 sh:pl-8 sh:text-sm sh:outline-hidden sh:select-none sh:focus:bg-accent sh:focus:text-accent-foreground sh:data-[disabled]:pointer-events-none sh:data-[disabled]:opacity-50 sh:[&_svg]:pointer-events-none sh:[&_svg]:shrink-0 sh:[&_svg:not([class*='size-'])]:size-4";
const LABEL: &str = "sh:px-2 sh:py-1.5 sh:text-sm sh:font-medium sh:data-[inset]:pl-8";
const SUB_TRIGGER: &str = "sh:flex sh:cursor-default sh:items-center sh:gap-2 sh:rounded-sm sh:px-2 sh:py-1.5 sh:text-sm sh:outline-hidden sh:select-none sh:focus:bg-accent sh:focus:text-accent-foreground sh:data-[inset]:pl-8 sh:data-[state=open]:bg-accent sh:data-[state=open]:text-accent-foreground sh:[&_svg]:pointer-events-none sh:[&_svg]:shrink-0 sh:[&_svg:not([class*='size-'])]:size-4 sh:[&_svg:not([class*='text-'])]:text-muted-foreground";
const SUB_CONTENT: &str = "sh:z-50 sh:min-w-[8rem] sh:overflow-hidden sh:rounded-md sh:border sh:bg-popover sh:p-1 sh:text-popover-foreground sh:shadow-lg sh:data-[side=bottom]:slide-in-from-top-2 sh:data-[side=left]:slide-in-from-right-2 sh:data-[side=right]:slide-in-from-left-2 sh:data-[side=top]:slide-in-from-bottom-2 sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=closed]:zoom-out-95 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0 sh:data-[state=open]:zoom-in-95";
use crate::dom;
use crate::primitives::menu::MenuContext;
use crate::primitives::roving::{self, Axis};
use crate::primitives::state::{Collection, Member, disabled_flags, position, use_member};

#[derive(Clone, Copy)]
struct BarContext {
    active: Signal<Option<String>>,
    triggers: Collection,
}

/// A horizontal bar of menus.
#[component]
pub fn Menubar(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    use_context_provider(|| BarContext {
        active: Signal::new(None),
        triggers: Signal::new(Vec::new()),
    });
    rsx! {
        div {
            role: "menubar",
            "data-slot": "menubar",
            class: merge("sh:flex sh:h-9 sh:items-center sh:gap-1 sh:rounded-md sh:border sh:bg-background sh:p-1 sh:shadow-xs", &class),
            ..attributes,
            {children}
        }
    }
}

#[derive(Clone, PartialEq)]
struct MenuValue(String);

/// One menu of the bar.
#[component]
pub fn MenubarMenu(#[props(default)] value: Option<String>, children: Element) -> Element {
    let mut bar = use_context::<BarContext>();
    let value = use_hook(|| value.unwrap_or_else(|| dom::next_id("menubar-menu")));
    let mine = value.clone();
    let watched = value.clone();
    let open = use_memo(move || Some(bar.active.read().as_deref() == Some(watched.as_str())));
    use_context_provider(|| MenuValue(value.clone()));
    use_menu(
        "menubar",
        open.into(),
        false,
        Some(EventHandler::new(move |now: bool| {
            bar.active.set(now.then(|| mine.clone()));
        })),
    );
    rsx! { {children} }
}

/// A menu's label on the bar, which opens it.
#[component]
pub fn MenubarTrigger(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut bar = use_context::<BarContext>();
    let menu = use_context::<MenuContext>();
    let MenuValue(value) = use_context::<MenuValue>();
    let id = menu.trigger.peek().clone();
    use_member(
        bar.triggers,
        Member {
            id: id.clone(),
            value: value.clone(),
            label: String::new(),
            disabled: false,
        },
    );
    let open = menu.open.get();
    let (click, hover, key_id) = (value.clone(), value.clone(), id.clone());
    rsx! {
        button {
            r#type: "button",
            role: "menuitem",
            id: "{id}",
            "data-slot": "menubar-trigger",
            "data-state": if open { "open" } else { "closed" },
            "aria-haspopup": "menu",
            "aria-expanded": open,
            class: merge(
                "sh:flex sh:items-center sh:rounded-sm sh:px-2 sh:py-1 sh:text-sm sh:font-medium sh:outline-hidden sh:select-none sh:focus:bg-accent sh:focus:text-accent-foreground sh:data-[state=open]:bg-accent sh:data-[state=open]:text-accent-foreground",
                &class,
            ),
            onclick: move |_| {
                let next = if bar.active.peek().as_deref() == Some(click.as_str()) { None } else { Some(click.clone()) };
                bar.active.set(next);
            },
            onmouseenter: move |_| {
                if bar.active.peek().is_some() {
                    bar.active.set(Some(hover.clone()));
                }
            },
            onkeydown: move |event: KeyboardEvent| {
                let members = bar.triggers.peek().clone();
                let key = event.key().to_string();
                let current = position(&members, &key_id);
                if let Some(next) = roving::step(current, &disabled_flags(&members), &key, Axis::Horizontal, false, true) {
                    event.prevent_default();
                    dom::focus(&members[next].id);
                    if bar.active.peek().is_some() {
                        bar.active.set(Some(members[next].value.clone()));
                    }
                } else if key == "ArrowDown" || key == "Enter" || key == " " {
                    event.prevent_default();
                    bar.active.set(Some(members[current.unwrap_or(0)].value.clone()));
                }
            },
            ..attributes,
            {children}
        }
    }
}

/// A bar menu's floating panel.
#[component]
pub fn MenubarContent(
    #[props(default = Align::Start)] align: Align,
    #[props(default = 8.0)] side_offset: f64,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        MenuContent {
            slot: "menubar-content",
            side: Side::Bottom,
            align,
            offset: side_offset,
            base_class: "sh:z-50 sh:min-w-[12rem] sh:overflow-hidden sh:rounded-md sh:border sh:bg-popover sh:p-1 sh:text-popover-foreground sh:shadow-md sh:data-[side=bottom]:slide-in-from-top-2 sh:data-[side=left]:slide-in-from-right-2 sh:data-[side=right]:slide-in-from-left-2 sh:data-[side=top]:slide-in-from-bottom-2 sh:data-[state=closed]:fade-out-0 sh:data-[state=closed]:zoom-out-95 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0 sh:data-[state=open]:zoom-in-95",
            class,
            attributes,
            {children}
        }
    }
}

/// One item; `on_select` runs and the menu closes when it is chosen.
#[component]
pub fn MenubarItem(
    #[props(default)] inset: bool,
    #[props(default)] variant: MenuItemVariant,
    #[props(default)] disabled: bool,
    /// The text typeahead matches; defaults to none.
    #[props(default)]
    text_value: Option<String>,
    #[props(default)] on_select: Option<EventHandler<()>>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        MenuItem {
            slot: "menubar-item",
            kind: ItemKind::Plain,
            base_class: ITEM,
            label: text_value,
            inset,
            destructive: variant == MenuItemVariant::Destructive,
            disabled,
            on_select,
            class,
            attributes,
            {children}
        }
    }
}

/// An item that toggles a setting on and off.
#[component]
pub fn MenubarCheckboxItem(
    checked: bool,
    #[props(default)] on_checked_change: Option<EventHandler<bool>>,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        MenuItem {
            slot: "menubar-checkbox-item",
            kind: ItemKind::Checkbox(checked),
            base_class: CHECK_ITEM,
            disabled,
            on_select: move |_| {
                if let Some(handler) = on_checked_change {
                    handler.call(!checked);
                }
            },
            class,
            attributes,
            {children}
        }
    }
}

/// A group of radio items with one value.
#[component]
pub fn MenubarRadioGroup(
    /// Controlled when `Some`.
    #[props(default)]
    value: ReadSignal<Option<String>>,
    #[props(default)] default_value: String,
    #[props(default)] on_value_change: Option<EventHandler<String>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        MenuRadioGroup { slot: "menubar-radio-group", value, default_value, on_value_change, attributes, {children} }
    }
}

/// One choice of a radio group in the menu.
#[component]
pub fn MenubarRadioItem(
    value: String,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let radio = use_menu_radio();
    let checked = radio.is_some_and(|radio| radio.get() == value);
    rsx! {
        MenuItem {
            slot: "menubar-radio-item",
            kind: ItemKind::Radio(checked),
            base_class: CHECK_ITEM,
            disabled,
            on_select: move |_| {
                if let Some(radio) = radio {
                    radio.set(value.clone());
                }
            },
            class,
            attributes,
            {children}
        }
    }
}

/// A non-interactive heading inside the menu.
#[component]
pub fn MenubarLabel(
    #[props(default)] inset: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { "data-slot": "menubar-label", "data-inset": inset.then_some(""), class: merge(LABEL, &class), ..attributes, {children} }
    }
}

/// A rule between groups of items.
#[component]
pub fn MenubarSeparator(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        div { role: "separator", "aria-orientation": "horizontal", "data-slot": "menubar-separator", class: merge("sh:-mx-1 sh:my-1 sh:h-px sh:bg-border", &class) }
    }
}

/// A keyboard shortcut shown at an item's end.
#[component]
pub fn MenubarShortcut(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        span { "data-slot": "menubar-shortcut", class: merge("sh:ml-auto sh:text-xs sh:tracking-widest sh:text-muted-foreground", &class), ..attributes, {children} }
    }
}

/// A group of related items.
#[component]
pub fn MenubarGroup(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { role: "group", "data-slot": "menubar-group", ..attributes, {children} }
    }
}

/// Renders its children in place.
#[component]
pub fn MenubarPortal(children: Element) -> Element {
    rsx! { {children} }
}

/// A nested menu inside this one.
#[component]
pub fn MenubarSub(children: Element) -> Element {
    rsx! { MenuSub { {children} } }
}

/// The item that opens a nested menu.
#[component]
pub fn MenubarSubTrigger(
    #[props(default)] inset: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        MenuSubTrigger { slot: "menubar-sub-trigger", base_class: SUB_TRIGGER, inset, class, attributes, {children} }
    }
}

/// A nested menu's panel.
#[component]
pub fn MenubarSubContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        MenuSubContent { slot: "menubar-sub-content", base_class: SUB_CONTENT, class, attributes, {children} }
    }
}
