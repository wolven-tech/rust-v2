//! shadcn's `command` (`cmdk`): a search box over a list of commands,
//! filtered and ranked as you type ([`crate::primitives::filter`]).
//!
//! The input is a `role="combobox"` that keeps focus; ArrowUp/ArrowDown move
//! the highlighted option (`aria-activedescendant`, `data-selected`), Enter
//! runs it. Items that do not match are hidden; the rest are ordered by score
//! with CSS `order`, so the DOM never reorders.
//!
//! Port losses: cmdk's `shouldFilter={false}`, `loop` and async loading
//! states are not ported; group headings are a `heading` prop.

use dioxus::prelude::*;

use super::dialog::{Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle};
use crate::class::merge;
use crate::dom;
use crate::icons::SearchIcon;
use crate::primitives::filter;
use crate::primitives::state::{Collection, Member, use_member};

#[derive(Clone, Copy)]
struct CommandContext {
    query: Signal<String>,
    items: Collection,
    keywords: Signal<Vec<(String, Vec<String>)>>,
    active: Signal<Option<String>>,
    actions: Signal<Vec<(String, Option<EventHandler<String>>)>>,
    list: Signal<String>,
}

impl CommandContext {
    /// Item ids in ranked order, the matching ones only.
    fn ranked(&self) -> Vec<String> {
        let members = self.items.read();
        let keywords = self.keywords.read();
        let rows: Vec<(String, Vec<String>)> = members
            .iter()
            .map(|member| {
                let extra = keywords
                    .iter()
                    .find(|(id, _)| id == &member.id)
                    .map(|(_, k)| k.clone())
                    .unwrap_or_default();
                (member.label.clone(), extra)
            })
            .collect();
        filter::rank(&rows, &self.query.read())
            .into_iter()
            .filter(|&at| !members[at].disabled)
            .map(|at| members[at].id.clone())
            .collect()
    }

    fn run(&self, id: &str) {
        let action = self
            .actions
            .peek()
            .iter()
            .find(|(item, _)| item == id)
            .and_then(|(_, run)| *run);
        let value = self
            .items
            .peek()
            .iter()
            .find(|member| member.id == id)
            .map(|member| member.value.clone());
        if let (Some(run), Some(value)) = (action, value) {
            run.call(value);
        }
    }
}

/// A command palette: a search box over a filtered, ranked list.
#[component]
pub fn Command(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = use_hook(|| dom::next_id("command"));
    let context = use_context_provider(|| CommandContext {
        query: Signal::new(String::new()),
        items: Signal::new(Vec::new()),
        keywords: Signal::new(Vec::new()),
        active: Signal::new(None),
        actions: Signal::new(Vec::new()),
        list: Signal::new(format!("{base}-list")),
    });
    let mut active = context.active;
    let first = context.ranked().first().cloned();
    let current = active.peek().clone();
    let stale = current.is_none()
        || current
            .as_ref()
            .is_some_and(|id| !context.ranked().contains(id));
    if stale && *active.peek() != first {
        active.set(first);
    }
    rsx! {
        div {
            "data-slot": "command",
            class: merge("sh:flex sh:h-full sh:w-full sh:flex-col sh:overflow-hidden sh:rounded-md sh:bg-popover sh:text-popover-foreground", &class),
            ..attributes,
            {children}
        }
    }
}

/// A command palette in a dialog.
#[component]
pub fn CommandDialog(
    #[props(default)] open: ReadSignal<Option<bool>>,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    #[props(default = "Command Palette".to_string())] title: String,
    #[props(default = "Search for a command to run...".to_string())] description: String,
    #[props(default = true)] show_close_button: bool,
    #[props(default)] class: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        Dialog { open, on_open_change,
            DialogContent { class: merge("sh:overflow-hidden sh:p-0", &class), show_close_button,
                DialogHeader { class: "sh:sr-only",
                    DialogTitle { "{title}" }
                    DialogDescription { "{description}" }
                }
                Command { class: "sh:**:data-[slot=command-input-wrapper]:h-12 sh:**:data-[slot=command-group]:px-2 sh:**:data-[slot=command-item]:px-2 sh:**:data-[slot=command-item]:py-3",
                    {children}
                }
            }
        }
    }
}

/// The palette's search box.
#[component]
pub fn CommandInput(
    #[props(default)] placeholder: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let command = use_context::<CommandContext>();
    let mut query = command.query;
    let mut active = command.active;
    rsx! {
        div { "data-slot": "command-input-wrapper", class: "sh:flex sh:h-9 sh:items-center sh:gap-2 sh:border-b sh:px-3",
            SearchIcon { class: "sh:size-4 sh:shrink-0 sh:opacity-50" }
            input {
                "data-slot": "command-input",
                role: "combobox",
                "aria-expanded": "true",
                "aria-controls": "{command.list}",
                "aria-activedescendant": command.active.read().clone(),
                "aria-autocomplete": "list",
                autocomplete: "off",
                spellcheck: "false",
                placeholder,
                value: "{query}",
                class: merge(
                    "sh:flex sh:h-10 sh:w-full sh:rounded-md sh:bg-transparent sh:py-3 sh:text-sm sh:outline-hidden sh:placeholder:text-muted-foreground sh:disabled:cursor-not-allowed sh:disabled:opacity-50",
                    &class,
                ),
                oninput: move |event: FormEvent| {
                    query.set(event.value());
                    active.set(None);
                },
                onkeydown: move |event: KeyboardEvent| {
                    let ranked = command.ranked();
                    let at = active.peek().as_ref().and_then(|id| ranked.iter().position(|item| item == id));
                    match event.key().to_string().as_str() {
                        "ArrowDown" if !ranked.is_empty() => {
                            event.prevent_default();
                            let next = at.map_or(0, |at| (at + 1).min(ranked.len() - 1));
                            active.set(Some(ranked[next].clone()));
                        }
                        "ArrowUp" if !ranked.is_empty() => {
                            event.prevent_default();
                            let next = at.map_or(0, |at| at.saturating_sub(1));
                            active.set(Some(ranked[next].clone()));
                        }
                        "Home" if !ranked.is_empty() => active.set(Some(ranked[0].clone())),
                        "End" if !ranked.is_empty() => active.set(ranked.last().cloned()),
                        "Enter" => {
                            if let Some(id) = active.peek().clone() {
                                event.prevent_default();
                                command.run(&id);
                            }
                        }
                        _ => {}
                    }
                },
                ..attributes,
            }
        }
    }
}

/// The scrolling list of groups and items.
#[component]
pub fn CommandList(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let command = use_context::<CommandContext>();
    rsx! {
        div {
            id: "{command.list}",
            role: "listbox",
            "data-slot": "command-list",
            class: merge("sh:max-h-[300px] sh:scroll-py-1 sh:overflow-x-hidden sh:overflow-y-auto", &class),
            ..attributes,
            {children}
        }
    }
}

/// Shown when no item matches the search.
#[component]
pub fn CommandEmpty(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let command = use_context::<CommandContext>();
    if !command.ranked().is_empty() || command.items.read().is_empty() {
        return rsx! {};
    }
    rsx! {
        div { role: "presentation", "data-slot": "command-empty", class: merge("sh:py-6 sh:text-center sh:text-sm", &class), ..attributes, {children} }
    }
}

/// A titled group of items; hidden when none of them matches.
#[component]
pub fn CommandGroup(
    #[props(default)] heading: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            role: "presentation",
            "data-slot": "command-group",
            class: merge(
                "sh:overflow-hidden sh:p-1 sh:text-foreground sh:**:data-[slot=command-group-heading]:px-2 sh:**:data-[slot=command-group-heading]:py-1.5 sh:**:data-[slot=command-group-heading]:text-xs sh:**:data-[slot=command-group-heading]:font-medium sh:**:data-[slot=command-group-heading]:text-muted-foreground",
                &class,
            ),
            ..attributes,
            if let Some(heading) = heading {
                div { "data-slot": "command-group-heading", "aria-hidden": "true", "{heading}" }
            }
            div { role: "group", style: "display: flex; flex-direction: column;", {children} }
        }
    }
}

/// A rule between groups.
#[component]
pub fn CommandSeparator(#[props(default)] class: Option<String>) -> Element {
    let command = use_context::<CommandContext>();
    if !command.query.read().is_empty() {
        return rsx! {};
    }
    rsx! {
        div { role: "separator", "data-slot": "command-separator", class: merge("sh:-mx-1 sh:h-px sh:bg-border", &class) }
    }
}

/// One command; `on_select` runs with its `value` on click or Enter.
#[component]
pub fn CommandItem(
    value: String,
    /// Extra words the search matches.
    #[props(default)]
    keywords: Vec<String>,
    #[props(default)] disabled: bool,
    #[props(default)] on_select: Option<EventHandler<String>>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let command = use_context::<CommandContext>();
    let id = use_hook(|| dom::next_id("command-item"));
    use_member(
        command.items,
        Member {
            id: id.clone(),
            value: value.clone(),
            label: value.clone(),
            disabled,
        },
    );
    let registered = id.clone();
    let words = keywords.clone();
    let mut keyword_table = command.keywords;
    let mut action_table = command.actions;
    use_hook(move || {
        keyword_table.write().push((registered.clone(), words));
        action_table.write().push((registered, on_select));
    });
    let dropped = id.clone();
    use_drop(move || {
        if let (Ok(mut keywords), Ok(mut actions)) =
            (keyword_table.try_write(), action_table.try_write())
        {
            keywords.retain(|(item, _)| item != &dropped);
            actions.retain(|(item, _)| item != &dropped);
        }
    });
    let ranked = command.ranked();
    let Some(order) = ranked.iter().position(|item| item == &id) else {
        return rsx! {};
    };
    let selected = command.active.read().as_deref() == Some(id.as_str());
    let mut active = command.active;
    let hover = id.clone();
    let click = id.clone();
    rsx! {
        div {
            id: "{id}",
            role: "option",
            "aria-selected": selected,
            "aria-disabled": disabled,
            "data-slot": "command-item",
            "data-selected": selected,
            "data-disabled": disabled,
            "data-value": "{value}",
            style: "order: {order};",
            class: merge(
                "sh:relative sh:flex sh:cursor-default sh:items-center sh:gap-2 sh:rounded-sm sh:px-2 sh:py-1.5 sh:text-sm sh:outline-hidden sh:select-none sh:data-[disabled=true]:pointer-events-none sh:data-[disabled=true]:opacity-50 sh:data-[selected=true]:bg-accent sh:data-[selected=true]:text-accent-foreground sh:[&_svg]:pointer-events-none sh:[&_svg]:shrink-0 sh:[&_svg:not([class*='size-'])]:size-4 sh:[&_svg:not([class*='text-'])]:text-muted-foreground",
                &class,
            ),
            onmouseenter: move |_| active.set(Some(hover.clone())),
            onclick: move |_| command.run(&click),
            ..attributes,
            {children}
        }
    }
}

/// A keyboard shortcut at an item's end.
#[component]
pub fn CommandShortcut(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        span { "data-slot": "command-shortcut", class: merge("sh:ml-auto sh:text-xs sh:tracking-widest sh:text-muted-foreground", &class), ..attributes, {children} }
    }
}
