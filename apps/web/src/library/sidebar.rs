//! The library sidebar: a search that filters as you type, groups that open and
//! close, a rail that collapses, and the state a viewer left behind.
//!
//! The server renders the defaults (every group open, rail expanded), so the
//! links are in the HTML whatever the viewer's storage says.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use rv2_gallery::registry::{Entry, Group};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use super::icons::{Glyph, Icon, group_glyph};
use super::{RawButton, RawLink, RawSearch, grouped, matches, segments, sorted, terms};
use crate::dom;
use crate::router::{Route, component_href};

const STORAGE_KEY: &str = "rv2-library";

fn typing(target: Option<web_sys::EventTarget>) -> bool {
    let Some(el) = target.and_then(|target| target.dyn_into::<web_sys::Element>().ok()) else {
        return false;
    };
    matches!(el.tag_name().as_str(), "INPUT" | "TEXTAREA")
        || el
            .dyn_ref::<web_sys::HtmlElement>()
            .is_some_and(|el| el.is_content_editable())
}

fn focus_element(el: &web_sys::Element) {
    if let Some(el) = el.dyn_ref::<web_sys::HtmlElement>() {
        let _ = el.focus();
    }
}

/// Page-wide keys: ⌘K, Ctrl+K and `/` focus the search; with the mobile drawer
/// open, Escape closes it and Tab cycles inside it.
fn shortcut(event: web_sys::Event) {
    let Some(event) = event.dyn_ref::<web_sys::KeyboardEvent>() else {
        return;
    };
    let Some(search) =
        dom::element("lib-search").and_then(|el| el.dyn_into::<web_sys::HtmlInputElement>().ok())
    else {
        return;
    };
    let key = event.key();
    let command = event.meta_key() || event.ctrl_key();
    if command && key.to_lowercase() == "k" {
        event.prevent_default();
        let _ = search.focus();
        search.select();
        return;
    }
    if key == "/" && !command && !typing(event.target()) {
        event.prevent_default();
        let _ = search.focus();
        return;
    }
    let Some(document) = dom::document() else {
        return;
    };
    let Some(root) = document.query_selector(".lib").ok().flatten() else {
        return;
    };
    if root.get_attribute("data-drawer").as_deref() != Some("open") {
        return;
    }
    let active = document.active_element();
    if key == "Escape" {
        // A first Escape in a filled search clears the query (handle_key), not the drawer.
        if active.as_ref() == Some(search.as_ref()) && !search.value().is_empty() {
            return;
        }
        event.prevent_default();
        if let Some(close) = dom::element("lib-drawer-close")
            .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
        {
            close.click();
        }
        return;
    }
    if key == "Tab" {
        let Some(side) = root.query_selector(".lib-side").ok().flatten() else {
            return;
        };
        let Ok(stops) = side.query_selector_all("a[href], button, input") else {
            return;
        };
        let count = stops.length();
        let (Some(first), Some(last)) = (stops.item(0), stops.item(count.saturating_sub(1))) else {
            return;
        };
        let (Ok(first), Ok(last)) = (
            first.dyn_into::<web_sys::Element>(),
            last.dyn_into::<web_sys::Element>(),
        ) else {
            return;
        };
        if event.shift_key() && active.as_ref() == Some(&first) {
            event.prevent_default();
            focus_element(&last);
        } else if !event.shift_key() && active.as_ref() == Some(&last) {
            event.prevent_default();
            focus_element(&first);
        }
    }
}

/// One item as the sidebar draws it.
struct ItemView {
    entry: &'static Entry,
    current: bool,
    highlighted: bool,
    name: Vec<(String, bool)>,
}

/// One group as the sidebar draws it.
struct GroupView {
    group: Group,
    label: &'static str,
    count: usize,
    open: bool,
    items: Vec<ItemView>,
}

/// The groups that match `query`, with their items. Groups the viewer closed
/// are still returned, so their header keeps its count.
fn visible(query: &str) -> Vec<(Group, Vec<&'static Entry>)> {
    let words = terms(query);
    grouped(&sorted())
        .into_iter()
        .map(|(group, items)| {
            let items = items
                .into_iter()
                .filter(|entry| words.is_empty() || matches(entry, &words))
                .collect::<Vec<_>>();
            (group, items)
        })
        .filter(|(_, items)| !items.is_empty())
        .collect()
}

/// The items the arrow keys walk through: searching opens every group, otherwise
/// only the groups the viewer left open.
fn navigable(query: &str, closed: &[Group]) -> Vec<&'static Entry> {
    let searching = !terms(query).is_empty();
    visible(query)
        .into_iter()
        .filter(|(group, _)| searching || !closed.contains(group))
        .flat_map(|(_, items)| items)
        .collect()
}

fn group_from_label(label: &str) -> Option<Group> {
    Group::ALL.into_iter().find(|group| group.label() == label)
}

fn toggle_group(group: Group, mut closed: Signal<Vec<Group>>) {
    closed.with_mut(|list| match list.iter().position(|item| *item == group) {
        Some(index) => {
            list.remove(index);
        }
        None => list.push(group),
    });
}

/// A group icon on the collapsed rail expands the rail with that group open.
fn open_from_rail(group: Group, mut collapsed: Signal<bool>, mut closed: Signal<Vec<Group>>) {
    collapsed.set(false);
    closed.with_mut(|list| list.retain(|item| *item != group));
    let id = format!("lib-group-{}", group.label().to_ascii_lowercase());
    // Next frame: the group opened above has not rendered yet.
    let scroll = Closure::once_into_js(move || {
        if let (Some(scroller), Some(target)) = (dom::element("lib-results"), dom::element(&id)) {
            dom::scroll_to(&scroller, &target, 0.0);
        }
    });
    if let Some(window) = web_sys::window() {
        let _ = window.request_animation_frame(scroll.unchecked_ref());
    }
}

/// Arrow keys move the highlight, Enter opens it, Escape clears the query.
fn handle_key(
    event: KeyboardEvent,
    query: &str,
    closed: &[Group],
    mut query_signal: Signal<String>,
    mut highlight: Signal<usize>,
) {
    let entries = navigable(query, closed);
    let count = entries.len();
    let current = highlight().min(count.saturating_sub(1));
    match event.key() {
        Key::ArrowDown if count > 0 => {
            event.prevent_default();
            highlight.set((current + 1) % count);
        }
        Key::ArrowUp if count > 0 => {
            event.prevent_default();
            highlight.set((current + count - 1) % count);
        }
        Key::Enter if !query.is_empty() => {
            if let Some(entry) = entries.get(current) {
                event.prevent_default();
                dom::navigate(&component_href(entry.slug));
            }
        }
        Key::Escape if !query.is_empty() => {
            event.prevent_default();
            query_signal.set(String::new());
            highlight.set(0);
        }
        _ => {}
    }
}

#[component]
pub fn Sidebar(active: Option<String>, drawer: Signal<bool>, collapsed: Signal<bool>) -> Element {
    let mut query = use_signal(String::new);
    let mut highlight = use_signal(|| 0usize);
    let mut closed = use_signal(Vec::<Group>::new);
    let mut loaded = use_signal(|| false);
    // Filled by an effect, so the SSG build never touches the DOM; emptied on
    // unmount, which removes the listener.
    let keys = use_hook(|| Rc::new(RefCell::new(None::<dom::Listener>)));
    {
        let keys = keys.clone();
        use_drop(move || {
            keys.borrow_mut().take();
        });
    }

    // Client only: the viewer's saved state replaces the server's defaults once read.
    use_effect(move || {
        let saved = dom::storage()
            .and_then(|storage| storage.get_item(STORAGE_KEY).ok().flatten())
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
        if let Some(saved) = saved {
            collapsed.set(saved["collapsed"].as_bool().unwrap_or(false));
            let labels: Vec<Group> = saved["closed"]
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.as_str().and_then(group_from_label))
                        .collect()
                })
                .unwrap_or_default();
            closed.set(labels);
        }
        loaded.set(true);
    });

    // Writes only after the read above, so the defaults cannot overwrite a saved state.
    use_effect(move || {
        if !loaded() {
            return;
        }
        let labels: Vec<&str> = closed().iter().map(|group| group.label()).collect();
        let state = serde_json::json!({ "collapsed": collapsed(), "closed": labels }).to_string();
        if let Some(storage) = dom::storage() {
            let _ = storage.set_item(STORAGE_KEY, &state);
        }
    });

    use_effect(move || {
        let mut slot = keys.borrow_mut();
        if slot.is_none() {
            *slot = dom::document()
                .and_then(|document| dom::listen(document.into(), "keydown", shortcut));
        }
        drop(slot);
        if let Some(scroller) = dom::element("lib-results")
            && let Ok(Some(current)) = scroller.query_selector("[aria-current=\"page\"]")
        {
            let third = f64::from(scroller.client_height()) / 3.0;
            dom::scroll_to(&scroller, &current, third);
        }
    });

    use_effect(move || {
        if drawer() {
            dom::focus("lib-search");
        }
    });

    let text = query();
    let searching = !terms(&text).is_empty();
    let closed_now = closed();
    let flat = navigable(&text, &closed_now);
    let highlighted = highlight().min(flat.len().saturating_sub(1));
    let active_slug = active.clone();
    let groups: Vec<GroupView> = visible(&text)
        .into_iter()
        .map(|(group, items)| GroupView {
            group,
            label: group.label(),
            count: items.len(),
            open: searching || !closed_now.contains(&group),
            items: items
                .into_iter()
                .map(|entry| ItemView {
                    entry,
                    current: active_slug.as_deref() == Some(entry.slug),
                    highlighted: searching
                        && flat
                            .get(highlighted)
                            .is_some_and(|hit| hit.slug == entry.slug),
                    name: segments(entry.name, &terms(&text)),
                })
                .collect(),
        })
        .collect();
    let active_option = flat
        .get(highlighted)
        .filter(|_| searching)
        .map(|entry| format!("lib-opt-{}", entry.slug));
    let no_matches = searching && groups.is_empty();
    let all_count = sorted().len();
    let index = Route::ComponentsIndex {}.to_string();

    rsx! {
        aside { class: "lib-side", aria_label: "Component library",
            div { class: "lib-top",
                RawLink { href: index.clone(), class: "lib-brand",
                    span { class: "lib-mark", aria_hidden: "true", "rv2" }
                    span { class: "lib-brand-text", "Component library" }
                }
                RawButton {
                    id: "lib-rail",
                    class: "lib-rail-toggle",
                    expanded: Some(!collapsed()),
                    onclick: move |_| {
                        let mut collapsed = collapsed;
                        collapsed.set(!collapsed());
                    },
                    Icon { glyph: Glyph::PanelLeft }
                    span { class: "lib-sr", if collapsed() { "Expand sidebar" } else { "Collapse sidebar" } }
                }
                RawButton {
                    id: "lib-drawer-close",
                    class: "lib-drawer-close",
                    expanded: None,
                    onclick: move |_| {
                        let mut drawer = drawer;
                        drawer.set(false);
                    },
                    Icon { glyph: Glyph::Close }
                    span { class: "lib-sr", "Close" }
                }
            }
            div { class: "lib-search-wrap",
                label { class: "lib-sr", r#for: "lib-search", "Search components" }
                RawSearch {
                    value: text.clone(),
                    expanded: searching,
                    active_option,
                    oninput: move |event: FormEvent| {
                        query.set(event.value());
                        highlight.set(0);
                    },
                    onkeydown: move |event: KeyboardEvent| {
                        handle_key(event, &query(), &closed(), query, highlight);
                    },
                }
                span { class: "lib-search-icon", Icon { glyph: Glyph::Search } }
                span { class: "lib-hint", aria_hidden: "true", "⌘K" }
            }
            ul { class: "lib-rail-icons", aria_label: "Groups",
                li {
                    RawLink { href: index.clone(), class: "lib-rail-link",
                        Icon { glyph: Glyph::Grid, size: 18 }
                        span { class: "lib-sr", "Library index" }
                    }
                }
                for group in Group::ALL {
                    li { key: "{group.label()}",
                        RawButton {
                            id: format!("lib-rail-{}", group.label().to_ascii_lowercase()),
                            class: "lib-rail-link",
                            expanded: None,
                            onclick: move |_| open_from_rail(group, collapsed, closed),
                            Icon { glyph: group_glyph(group), size: 18 }
                            span { class: "lib-sr", "{group.label()}" }
                        }
                    }
                }
            }
            nav { class: "lib-nav", aria_label: "Components",
                ul { class: "lib-top-links",
                    li {
                        RawLink {
                            href: index,
                            class: "lib-link",
                            current: active.is_none() && !searching,
                            Icon { glyph: Glyph::Grid }
                            "Library index"
                        }
                    }
                    li {
                        RawLink { href: Route::Kit {}.to_string(), class: "lib-link",
                            Icon { glyph: Glyph::Package }
                            "Kit"
                        }
                    }
                    li {
                        RawLink { href: Route::Motion {}.to_string(), class: "lib-link",
                            Icon { glyph: Glyph::Wave }
                            "Motion"
                        }
                    }
                }
                div { class: "lib-results", id: "lib-results",
                    if no_matches {
                        p { class: "lib-empty", role: "status", "No matches" }
                    }
                    for group in groups {
                        section { class: "lib-group", key: "{group.label}",
                            RawButton {
                                id: format!("lib-group-{}", group.group.label().to_ascii_lowercase()),
                                class: "lib-group-toggle",
                                expanded: Some(group.open),
                                onclick: move |_| toggle_group(group.group, closed),
                                Icon { glyph: group_glyph(group.group) }
                                span { class: "lib-group-name", "{group.label}" }
                                span { class: "lib-count", "{group.count}" }
                            }
                            if group.open {
                                ul { class: "lib-items",
                                    for item in group.items {
                                        li { key: "{item.entry.slug}",
                                            RawLink {
                                                href: component_href(item.entry.slug),
                                                class: "lib-item",
                                                id: Some(format!("lib-opt-{}", item.entry.slug)),
                                                current: item.current,
                                                highlighted: item.highlighted,
                                                span { class: "lib-item-name",
                                                    for (text, hit) in item.name {
                                                        if hit {
                                                            mark { "{text}" }
                                                        } else {
                                                            "{text}"
                                                        }
                                                    }
                                                }
                                                if item.entry.new {
                                                    span { class: "lib-new", "New" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                p { class: "lib-sr", aria_live: "polite", {format!("{} of {all_count} shown", flat.len())} }
            }
        }
    }
}
