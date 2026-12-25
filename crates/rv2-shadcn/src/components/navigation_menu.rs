//! shadcn's `navigation-menu` (Radix NavigationMenu): a site navigation bar
//! whose items open panels of links on hover or click.
//!
//! ArrowLeft and ArrowRight move between the triggers and links of the bar;
//! Escape or the pointer leaving the menu closes the open panel.
//!
//! Port losses: each panel opens in place under its item (shadcn's
//! `viewport={false}` layout); the shared animated viewport and the
//! indicator's position tracking are not ported. `data-motion` is not set.

use dioxus::prelude::*;

use crate::class::{join, merge};
use crate::dom;
use crate::icons::ChevronDownIcon;
use crate::primitives::roving::{self, Axis};
use crate::primitives::state::{Collection, Member, disabled_flags, position, use_member};

#[derive(Clone, Copy)]
struct NavContext {
    active: Signal<Option<String>>,
    focusables: Collection,
}

#[derive(Clone, PartialEq)]
struct ItemValue(String);

/// shadcn's `navigationMenuTriggerStyle`, for a link styled as a trigger.
pub fn navigation_menu_trigger_style() -> &'static str {
    "sh:group sh:inline-flex sh:h-9 sh:w-max sh:items-center sh:justify-center sh:rounded-md sh:bg-background sh:px-4 sh:py-2 sh:text-sm sh:font-medium sh:transition-[color,box-shadow] sh:outline-none sh:hover:bg-accent sh:hover:text-accent-foreground sh:focus:bg-accent sh:focus:text-accent-foreground sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:focus-visible:outline-1 sh:disabled:pointer-events-none sh:disabled:opacity-50 sh:data-[state=open]:bg-accent/50 sh:data-[state=open]:text-accent-foreground sh:data-[state=open]:hover:bg-accent sh:data-[state=open]:focus:bg-accent"
}

/// A site navigation bar whose items open panels of links.
#[component]
pub fn NavigationMenu(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut nav = use_context_provider(|| NavContext {
        active: Signal::new(None),
        focusables: Signal::new(Vec::new()),
    });
    rsx! {
        nav {
            "aria-label": "Main",
            "data-slot": "navigation-menu",
            "data-viewport": "false",
            class: merge(
                "sh:group/navigation-menu sh:relative sh:flex sh:max-w-max sh:flex-1 sh:items-center sh:justify-center",
                &class,
            ),
            onmouseleave: move |_| nav.active.set(None),
            onkeydown: move |event: KeyboardEvent| {
                if event.key().to_string() == "Escape" {
                    nav.active.set(None);
                }
            },
            ..attributes,
            {children}
        }
    }
}

/// The bar's list of items.
#[component]
pub fn NavigationMenuList(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        ul {
            "data-slot": "navigation-menu-list",
            "data-orientation": "horizontal",
            class: merge("sh:group sh:flex sh:flex-1 sh:list-none sh:items-center sh:justify-center sh:gap-1", &class),
            ..attributes,
            {children}
        }
    }
}

/// One item of the bar: a trigger and its panel, or a single link.
#[component]
pub fn NavigationMenuItem(
    #[props(default)] value: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let value = use_hook(|| value.unwrap_or_else(|| dom::next_id("navigation-menu-item")));
    use_context_provider(|| ItemValue(value));
    rsx! {
        li { "data-slot": "navigation-menu-item", class: merge("sh:relative", &class), ..attributes, {children} }
    }
}

fn rove(nav: NavContext, from: &str, event: &KeyboardEvent) {
    let members = nav.focusables.peek().clone();
    let current = position(&members, from);
    let key = event.key().to_string();
    if let Some(next) = roving::step(
        current,
        &disabled_flags(&members),
        &key,
        Axis::Horizontal,
        false,
        false,
    ) {
        event.prevent_default();
        dom::focus(&members[next].id);
    }
}

/// The button that opens an item's panel.
#[component]
pub fn NavigationMenuTrigger(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut nav = use_context::<NavContext>();
    let ItemValue(value) = use_context::<ItemValue>();
    let id = format!("{value}-trigger");
    use_member(
        nav.focusables,
        Member {
            id: id.clone(),
            value: value.clone(),
            label: String::new(),
            disabled: false,
        },
    );
    let open = nav.active.read().as_deref() == Some(value.as_str());
    let (click, hover, key_id) = (value.clone(), value.clone(), id.clone());
    rsx! {
        button {
            r#type: "button",
            id: "{id}",
            "data-slot": "navigation-menu-trigger",
            "data-state": if open { "open" } else { "closed" },
            "aria-expanded": open,
            "aria-controls": "{value}-content",
            class: merge(&join(&[navigation_menu_trigger_style(), "sh:group"]), &class),
            onclick: move |_| {
                let next = if nav.active.peek().as_deref() == Some(click.as_str()) { None } else { Some(click.clone()) };
                nav.active.set(next);
            },
            onmouseenter: move |_| nav.active.set(Some(hover.clone())),
            onkeydown: move |event: KeyboardEvent| rove(nav, &key_id, &event),
            ..attributes,
            {children}
            " "
            ChevronDownIcon { class: "sh:relative sh:top-[1px] sh:ml-1 sh:size-3 sh:transition sh:duration-300 sh:group-data-[state=open]:rotate-180" }
        }
    }
}

/// The panel of links an item opens.
#[component]
pub fn NavigationMenuContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let nav = use_context::<NavContext>();
    let ItemValue(value) = use_context::<ItemValue>();
    if nav.active.read().as_deref() != Some(value.as_str()) {
        return rsx! {};
    }
    rsx! {
        div {
            id: "{value}-content",
            "data-slot": "navigation-menu-content",
            "data-state": "open",
            "aria-labelledby": "{value}-trigger",
            class: merge(
                "sh:top-0 sh:left-0 sh:w-full sh:p-2 sh:pr-2.5 sh:md:absolute sh:md:w-auto sh:group-data-[viewport=false]/navigation-menu:top-full sh:group-data-[viewport=false]/navigation-menu:mt-1.5 sh:group-data-[viewport=false]/navigation-menu:overflow-hidden sh:group-data-[viewport=false]/navigation-menu:rounded-md sh:group-data-[viewport=false]/navigation-menu:border sh:group-data-[viewport=false]/navigation-menu:bg-popover sh:group-data-[viewport=false]/navigation-menu:text-popover-foreground sh:group-data-[viewport=false]/navigation-menu:shadow sh:group-data-[viewport=false]/navigation-menu:duration-200 sh:**:data-[slot=navigation-menu-link]:focus:ring-0 sh:**:data-[slot=navigation-menu-link]:focus:outline-none sh:group-data-[viewport=false]/navigation-menu:data-[state=closed]:animate-out sh:group-data-[viewport=false]/navigation-menu:data-[state=closed]:fade-out-0 sh:group-data-[viewport=false]/navigation-menu:data-[state=closed]:zoom-out-95 sh:group-data-[viewport=false]/navigation-menu:data-[state=open]:animate-in sh:group-data-[viewport=false]/navigation-menu:data-[state=open]:fade-in-0 sh:group-data-[viewport=false]/navigation-menu:data-[state=open]:zoom-in-95",
                &class,
            ),
            style: "position: absolute; z-index: 50;",
            ..attributes,
            {children}
        }
    }
}

/// A link inside the bar or one of its panels; `active` marks the current page.
#[component]
pub fn NavigationMenuLink(
    #[props(default)] href: String,
    #[props(default)] active: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let nav = use_context::<NavContext>();
    let id = use_hook(|| dom::next_id("navigation-menu-link"));
    use_member(
        nav.focusables,
        Member {
            id: id.clone(),
            value: String::new(),
            label: String::new(),
            disabled: false,
        },
    );
    let key_id = id.clone();
    rsx! {
        a {
            id: "{id}",
            href,
            "data-slot": "navigation-menu-link",
            "data-active": active,
            "aria-current": active.then_some("page"),
            class: merge(
                "sh:flex sh:flex-col sh:gap-1 sh:rounded-sm sh:p-2 sh:text-sm sh:transition-all sh:outline-none sh:hover:bg-accent sh:hover:text-accent-foreground sh:focus:bg-accent sh:focus:text-accent-foreground sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:focus-visible:outline-1 sh:data-[active=true]:bg-accent/50 sh:data-[active=true]:text-accent-foreground sh:data-[active=true]:hover:bg-accent sh:data-[active=true]:focus:bg-accent sh:[&_svg:not([class*='size-'])]:size-4 sh:[&_svg:not([class*='text-'])]:text-muted-foreground",
                &class,
            ),
            onkeydown: move |event: KeyboardEvent| rove(nav, &key_id, &event),
            ..attributes,
            {children}
        }
    }
}

/// Renders nothing; panels open in place (see the module's port losses).
#[component]
pub fn NavigationMenuViewport() -> Element {
    rsx! {}
}

/// The small arrow under the open trigger.
#[component]
pub fn NavigationMenuIndicator(#[props(default)] class: Option<String>) -> Element {
    let nav = use_context::<NavContext>();
    let visible = nav.active.read().is_some();
    rsx! {
        div {
            "data-slot": "navigation-menu-indicator",
            "data-state": if visible { "visible" } else { "hidden" },
            hidden: !visible,
            class: merge(
                "sh:top-full sh:z-[1] sh:flex sh:h-1.5 sh:items-end sh:justify-center sh:overflow-hidden sh:data-[state=hidden]:animate-out sh:data-[state=hidden]:fade-out sh:data-[state=visible]:animate-in sh:data-[state=visible]:fade-in",
                &class,
            ),
            div { class: "sh:relative sh:top-[60%] sh:h-2 sh:w-2 sh:rotate-45 sh:rounded-tl-sm sh:bg-border sh:shadow-md" }
        }
    }
}
