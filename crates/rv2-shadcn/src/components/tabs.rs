//! shadcn's `tabs` (Radix Tabs), WAI-ARIA tabs pattern with automatic
//! activation: arrow keys move focus and select, Home and End jump to the
//! ends, and only the selected tab is in the tab order.

use dioxus::prelude::*;

pub use super::orientation::Orientation;
use crate::class::{join, merge};
use crate::dom;
use crate::primitives::roving::{self, Axis};
use crate::primitives::state::{
    Collection, Controllable, Member, disabled_flags, position, use_controllable, use_member,
};

#[derive(Clone, Copy)]
struct TabsContext {
    value: Controllable<String>,
    orientation: Orientation,
    base: Signal<String>,
    triggers: Collection,
}

fn trigger_id(base: &str, value: &str) -> String {
    format!("{base}-trigger-{value}")
}

fn content_id(base: &str, value: &str) -> String {
    format!("{base}-content-{value}")
}

/// A set of panels shown one at a time, chosen by a row of tabs.
#[component]
pub fn Tabs(
    /// The selected tab; controlled when `Some`.
    #[props(default)]
    value: ReadSignal<Option<String>>,
    #[props(default)] default_value: String,
    #[props(default)] on_value_change: Option<EventHandler<String>>,
    #[props(default)] orientation: Orientation,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let selected = use_controllable(value, move || default_value, on_value_change);
    let base = use_signal(|| dom::next_id("tabs"));
    let triggers: Collection = use_signal(Vec::new);
    use_context_provider(|| TabsContext {
        value: selected,
        orientation,
        base,
        triggers,
    });
    rsx! {
        div {
            "data-slot": "tabs",
            "data-orientation": orientation.as_str(),
            class: merge("sh:group/tabs sh:flex sh:gap-2 sh:data-[orientation=horizontal]:flex-col", &class),
            ..attributes,
            {children}
        }
    }
}

/// `variant` of [`TabsList`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsListVariant {
    #[default]
    Default,
    Line,
}

/// The row (or column) of tabs.
#[component]
pub fn TabsList(
    #[props(default)] variant: TabsListVariant,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let tabs = use_context::<TabsContext>();
    let (name, extra) = match variant {
        TabsListVariant::Default => ("default", "sh:bg-muted"),
        TabsListVariant::Line => ("line", "sh:gap-1 sh:bg-transparent"),
    };
    rsx! {
        div {
            role: "tablist",
            "aria-orientation": tabs.orientation.as_str(),
            "data-slot": "tabs-list",
            "data-variant": name,
            "data-orientation": tabs.orientation.as_str(),
            class: merge(
                &join(&[
                    "sh:group/tabs-list sh:inline-flex sh:w-fit sh:items-center sh:justify-center sh:rounded-lg sh:p-[3px] sh:text-muted-foreground sh:group-data-[orientation=horizontal]/tabs:h-9 sh:group-data-[orientation=vertical]/tabs:h-fit sh:group-data-[orientation=vertical]/tabs:flex-col sh:data-[variant=line]:rounded-none",
                    extra,
                ]),
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// One tab, selecting the panel with the same `value`.
#[component]
pub fn TabsTrigger(
    value: String,
    #[props(default)] disabled: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let tabs = use_context::<TabsContext>();
    let base = tabs.base.peek().clone();
    let id = trigger_id(&base, &value);
    use_member(
        tabs.triggers,
        Member {
            id: id.clone(),
            value: value.clone(),
            label: String::new(),
            disabled,
        },
    );
    let active = tabs.value.get() == value;
    let select = value.clone();
    let key_id = id.clone();
    let axis = match tabs.orientation {
        Orientation::Horizontal => Axis::Horizontal,
        Orientation::Vertical => Axis::Vertical,
    };
    rsx! {
        button {
            r#type: "button",
            role: "tab",
            id: "{id}",
            "aria-selected": active,
            "aria-controls": content_id(&base, &value),
            "data-state": if active { "active" } else { "inactive" },
            "data-disabled": disabled.then_some(""),
            "data-orientation": tabs.orientation.as_str(),
            "data-slot": "tabs-trigger",
            tabindex: if active { "0" } else { "-1" },
            disabled,
            class: merge(
                "sh:relative sh:inline-flex sh:h-[calc(100%-1px)] sh:flex-1 sh:items-center sh:justify-center sh:gap-1.5 sh:rounded-md sh:border sh:border-transparent sh:px-2 sh:py-1 sh:text-sm sh:font-medium sh:whitespace-nowrap sh:text-foreground/60 sh:transition-all sh:group-data-[orientation=vertical]/tabs:w-full sh:group-data-[orientation=vertical]/tabs:justify-start sh:hover:text-foreground sh:focus-visible:border-ring sh:focus-visible:ring-[3px] sh:focus-visible:ring-ring/50 sh:focus-visible:outline-1 sh:focus-visible:outline-ring sh:disabled:pointer-events-none sh:disabled:opacity-50 sh:group-data-[variant=default]/tabs-list:data-[state=active]:shadow-sm sh:group-data-[variant=line]/tabs-list:data-[state=active]:shadow-none sh:dark:text-muted-foreground sh:dark:hover:text-foreground sh:[&_svg]:pointer-events-none sh:[&_svg]:shrink-0 sh:[&_svg:not([class*='size-'])]:size-4 sh:group-data-[variant=line]/tabs-list:bg-transparent sh:group-data-[variant=line]/tabs-list:data-[state=active]:bg-transparent sh:dark:group-data-[variant=line]/tabs-list:data-[state=active]:border-transparent sh:dark:group-data-[variant=line]/tabs-list:data-[state=active]:bg-transparent sh:data-[state=active]:bg-background sh:data-[state=active]:text-foreground sh:dark:data-[state=active]:border-input sh:dark:data-[state=active]:bg-input/30 sh:dark:data-[state=active]:text-foreground sh:after:absolute sh:after:bg-foreground sh:after:opacity-0 sh:after:transition-opacity sh:group-data-[orientation=horizontal]/tabs:after:inset-x-0 sh:group-data-[orientation=horizontal]/tabs:after:bottom-[-5px] sh:group-data-[orientation=horizontal]/tabs:after:h-0.5 sh:group-data-[orientation=vertical]/tabs:after:inset-y-0 sh:group-data-[orientation=vertical]/tabs:after:-right-1 sh:group-data-[orientation=vertical]/tabs:after:w-0.5 sh:group-data-[variant=line]/tabs-list:data-[state=active]:after:opacity-100",
                &class,
            ),
            onclick: move |_| tabs.value.set(select.clone()),
            onkeydown: move |event: KeyboardEvent| {
                let members = tabs.triggers.peek().clone();
                let current = position(&members, &key_id);
                let key = event.key().to_string();
                if let Some(next) = roving::step(current, &disabled_flags(&members), &key, axis, false, true) {
                    event.prevent_default();
                    dom::focus(&members[next].id);
                    tabs.value.set(members[next].value.clone());
                }
            },
            ..attributes,
            {children}
        }
    }
}

/// The panel shown while its tab is selected.
#[component]
pub fn TabsContent(
    value: String,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let tabs = use_context::<TabsContext>();
    let base = tabs.base.peek().clone();
    let active = tabs.value.get() == value;
    rsx! {
        div {
            role: "tabpanel",
            id: content_id(&base, &value),
            "aria-labelledby": trigger_id(&base, &value),
            "data-state": if active { "active" } else { "inactive" },
            "data-orientation": tabs.orientation.as_str(),
            "data-slot": "tabs-content",
            tabindex: "0",
            hidden: !active,
            class: merge("sh:flex-1 sh:outline-none", &class),
            ..attributes,
            if active {
                {children}
            }
        }
    }
}
