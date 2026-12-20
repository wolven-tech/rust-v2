//! The component library at `/components`: a sidebar that finds any kit or affect
//! item, a card index, and one page per item with a live preview.
//!
//! Everything renders to static HTML, so every item is a real link for a crawler.
//! Search, the remembered sidebar state and the keyboard shortcuts hydrate after.

mod icons;
mod index;
mod page;
mod sidebar;

use dioxus::prelude::*;
use icons::{Glyph, Icon};
use rv2_gallery::Rv2Theme;
use rv2_gallery::registry::{ENTRIES, Entry, Group};
use sidebar::Sidebar;

use crate::shell::Page;

pub use index::ComponentsIndex;
pub use page::ComponentDetail;

/// Every item, by name. The sidebar, the index and prev/next all read this order.
pub fn sorted() -> Vec<&'static Entry> {
    let mut entries: Vec<&'static Entry> = ENTRIES.iter().collect();
    entries.sort_by_key(|entry| entry.name.to_ascii_lowercase());
    entries
}

/// The non-empty groups in their fixed order, each with its items by name.
pub fn grouped(entries: &[&'static Entry]) -> Vec<(Group, Vec<&'static Entry>)> {
    Group::ALL
        .into_iter()
        .map(|group| {
            let items = entries
                .iter()
                .copied()
                .filter(|entry| entry.group == group)
                .collect::<Vec<_>>();
            (group, items)
        })
        .filter(|(_, items)| !items.is_empty())
        .collect()
}

/// Lower-cased search words.
pub fn terms(query: &str) -> Vec<String> {
    query
        .split_whitespace()
        .map(str::to_ascii_lowercase)
        .collect()
}

/// An item matches when every word appears in its name, summary or group.
pub fn matches(entry: &Entry, terms: &[String]) -> bool {
    let haystack =
        format!("{} {} {}", entry.name, entry.summary, entry.group.label()).to_ascii_lowercase();
    terms.iter().all(|term| haystack.contains(term.as_str()))
}

/// Splits `text` into runs, flagging the ones a search word matches. Matching is
/// ASCII-case-insensitive, which keeps every byte offset valid for `text`.
pub fn segments(text: &str, terms: &[String]) -> Vec<(String, bool)> {
    let lower = text.to_ascii_lowercase();
    let mut hit = vec![false; text.len()];
    for term in terms.iter().filter(|term| !term.is_empty()) {
        let mut from = 0;
        while let Some(offset) = lower[from..].find(term.as_str()) {
            let start = from + offset;
            let end = start + term.len();
            hit[start..end].iter_mut().for_each(|flag| *flag = true);
            from = end;
        }
    }
    let mut runs: Vec<(String, bool)> = Vec::new();
    let mut start = 0;
    for index in 1..=text.len() {
        let boundary =
            index == text.len() || (hit[index] != hit[start] && text.is_char_boundary(index));
        if boundary && index > start {
            runs.push((text[start..index].to_string(), hit[start]));
            start = index;
        }
    }
    runs
}

/// A link to another page. Plain URLs on purpose: the library is static HTML, and
/// a full navigation to a pre-rendered page is what a crawler and a back button expect.
#[component]
pub fn RawLink(
    href: String,
    class: String,
    #[props(default)] id: Option<String>,
    #[props(default)] current: bool,
    #[props(default)] highlighted: bool,
    children: Element,
) -> Element {
    rsx! {
        // isa-raw-ok: the kit's links cannot carry aria-current or a keyboard-highlight state.
        a {
            href: "{href}",
            class: "{class}",
            id: id,
            aria_current: current.then_some("page"),
            "data-hl": highlighted.then_some("true"),
            {children}
        }
    }
}

/// A button that announces whether the region it opens is expanded.
#[component]
pub fn RawButton(
    id: String,
    class: String,
    expanded: Option<bool>,
    onclick: EventHandler<MouseEvent>,
    children: Element,
) -> Element {
    rsx! {
        // isa-raw-ok: the kit's Button has no aria-expanded, and the group and drawer toggles need it.
        button {
            r#type: "button",
            id: "{id}",
            class: "{class}",
            aria_expanded: expanded.map(|open| if open { "true" } else { "false" }),
            onclick: move |event| onclick.call(event),
            {children}
        }
    }
}

/// An icon-only button. `label` is its accessible name and its tooltip;
/// `pressed` makes it a toggle.
#[component]
pub fn RawIconButton(
    label: String,
    pressed: Option<bool>,
    onclick: EventHandler<MouseEvent>,
    children: Element,
) -> Element {
    rsx! {
        // isa-raw-ok: the kit's Button has no aria-pressed or icon-only form with a name.
        button {
            r#type: "button",
            class: "lib-tool",
            title: "{label}",
            aria_label: "{label}",
            aria_pressed: pressed.map(|on| if on { "true" } else { "false" }),
            onclick: move |event| onclick.call(event),
            {children}
        }
    }
}

/// The sidebar's search field, a combobox driven by the keyboard.
#[component]
pub fn RawSearch(
    value: String,
    expanded: bool,
    active_option: Option<String>,
    oninput: EventHandler<FormEvent>,
    onkeydown: EventHandler<KeyboardEvent>,
) -> Element {
    rsx! {
        // isa-raw-ok: a combobox needs aria-activedescendant and raw key handling, which TextField does not expose.
        input {
            id: "lib-search",
            r#type: "search",
            role: "combobox",
            autocomplete: "off",
            aria_label: "Search components",
            aria_autocomplete: "list",
            aria_expanded: if expanded { "true" } else { "false" },
            aria_controls: "lib-results",
            aria_activedescendant: active_option,
            placeholder: "Search components",
            value: "{value}",
            oninput: move |event| oninput.call(event),
            onkeydown: move |event| onkeydown.call(event),
        }
    }
}

/// One library page: `Page` with the Components nav item current, around `Library`.
#[component]
pub fn LibraryPage(
    title: String,
    description: String,
    active: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        Page { title, description, current: "components",
            Library { active, {children} }
        }
    }
}

/// The page frame for every library route: sidebar on the left, content on the
/// right, and the drawer and rail state the sidebar owns.
#[component]
pub fn Library(active: Option<String>, children: Element) -> Element {
    let drawer = use_signal(|| false);
    let collapsed = use_signal(|| false);
    let drawer_state = if drawer() { "open" } else { "closed" };
    let rail_state = if collapsed() { "collapsed" } else { "expanded" };
    rsx! {
        document::Stylesheet { href: rv2_gallery::STYLESHEET }
        Rv2Theme {}
        div { class: "lib", "data-drawer": drawer_state, "data-collapsed": rail_state,
            Sidebar { active, drawer, collapsed }
            div { class: "lib-main",
                RawButton {
                    id: "lib-menu",
                    class: "lib-menu",
                    expanded: drawer(),
                    onclick: move |_| {
                        let mut drawer = drawer;
                        drawer.set(true);
                    },
                    Icon { glyph: Glyph::Menu }
                    "Browse components"
                }
                {children}
            }
        }
    }
}
