//! shadcn's `context-menu` (Radix ContextMenu): a menu opened at the pointer
//! by a right click (or the context-menu key) on its trigger area
//! ([`crate::primitives::menu`]).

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
const CONTENT: &str = "sh:z-50 sh:min-w-[8rem] sh:overflow-x-hidden sh:overflow-y-auto sh:rounded-md sh:border sh:bg-popover sh:p-1 sh:text-popover-foreground sh:shadow-md sh:data-[side=bottom]:slide-in-from-top-2 sh:data-[side=left]:slide-in-from-right-2 sh:data-[side=right]:slide-in-from-left-2 sh:data-[side=top]:slide-in-from-bottom-2 sh:data-[state=closed]:animate-out sh:data-[state=closed]:fade-out-0 sh:data-[state=closed]:zoom-out-95 sh:data-[state=open]:animate-in sh:data-[state=open]:fade-in-0 sh:data-[state=open]:zoom-in-95";
use crate::primitives::floating::Anchor;
use crate::primitives::menu::MenuContext;

/// A menu of actions opened by right-clicking an area.
#[component]
pub fn ContextMenu(
    /// Controlled when `Some`.
    #[props(default)]
    open: ReadSignal<Option<bool>>,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    use_menu("context-menu", open, false, on_open_change);
    rsx! { {children} }
}

/// The area whose right click opens the menu at the pointer.
#[component]
pub fn ContextMenuTrigger(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut menu = use_context::<MenuContext>();
    let open = menu.open.get();
    rsx! {
        span {
            id: "{menu.trigger}",
            "data-slot": "context-menu-trigger",
            "data-state": if open { "open" } else { "closed" },
            class: merge("", &class),
            oncontextmenu: move |event: MouseEvent| {
                event.prevent_default();
                let point = event.client_coordinates();
                menu.anchor.set(Anchor::Point { x: point.x, y: point.y });
                menu.open.set(true);
            },
            ..attributes,
            {children}
        }
    }
}

/// The menu's floating panel, at the pointer.
#[component]
pub fn ContextMenuContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        MenuContent { slot: "context-menu-content", side: Side::Bottom, align: Align::Start, offset: 2.0, base_class: CONTENT, class, attributes, {children} }
    }
}

/// One item; `on_select` runs and the menu closes when it is chosen.
#[component]
pub fn ContextMenuItem(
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
            slot: "context-menu-item",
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
pub fn ContextMenuCheckboxItem(
    checked: bool,
    #[props(default)] on_checked_change: Option<EventHandler<bool>>,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        MenuItem {
            slot: "context-menu-checkbox-item",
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
pub fn ContextMenuRadioGroup(
    /// Controlled when `Some`.
    #[props(default)]
    value: ReadSignal<Option<String>>,
    #[props(default)] default_value: String,
    #[props(default)] on_value_change: Option<EventHandler<String>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        MenuRadioGroup { slot: "context-menu-radio-group", value, default_value, on_value_change, attributes, {children} }
    }
}

/// One choice of a radio group in the menu.
#[component]
pub fn ContextMenuRadioItem(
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
            slot: "context-menu-radio-item",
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
pub fn ContextMenuLabel(
    #[props(default)] inset: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { "data-slot": "context-menu-label", "data-inset": inset.then_some(""), class: merge(LABEL, &class), ..attributes, {children} }
    }
}

/// A rule between groups of items.
#[component]
pub fn ContextMenuSeparator(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        div { role: "separator", "aria-orientation": "horizontal", "data-slot": "context-menu-separator", class: merge("sh:-mx-1 sh:my-1 sh:h-px sh:bg-border", &class) }
    }
}

/// A keyboard shortcut shown at an item's end.
#[component]
pub fn ContextMenuShortcut(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        span { "data-slot": "context-menu-shortcut", class: merge("sh:ml-auto sh:text-xs sh:tracking-widest sh:text-muted-foreground", &class), ..attributes, {children} }
    }
}

/// A group of related items.
#[component]
pub fn ContextMenuGroup(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { role: "group", "data-slot": "context-menu-group", ..attributes, {children} }
    }
}

/// Renders its children in place.
#[component]
pub fn ContextMenuPortal(children: Element) -> Element {
    rsx! { {children} }
}

/// A nested menu inside this one.
#[component]
pub fn ContextMenuSub(children: Element) -> Element {
    rsx! { MenuSub { {children} } }
}

/// The item that opens a nested menu.
#[component]
pub fn ContextMenuSubTrigger(
    #[props(default)] inset: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        MenuSubTrigger { slot: "context-menu-sub-trigger", base_class: SUB_TRIGGER, inset, class, attributes, {children} }
    }
}

/// A nested menu's panel.
#[component]
pub fn ContextMenuSubContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        MenuSubContent { slot: "context-menu-sub-content", base_class: SUB_CONTENT, class, attributes, {children} }
    }
}
