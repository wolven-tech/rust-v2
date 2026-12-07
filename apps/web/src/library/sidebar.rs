//! The library sidebar: a search that filters as you type, groups that open and
//! close, a rail that collapses, and the state a viewer left behind.
//!
//! The server renders the defaults (every group open, rail expanded), so the
//! links are in the HTML whatever the viewer's storage says.

use dioxus::prelude::*;
use rv2_gallery::registry::{Entry, Group};

use super::icons::{Glyph, Icon, group_glyph};
use super::{RawButton, RawLink, RawSearch, grouped, matches, segments, sorted, terms};

const STORAGE_KEY: &str = "rv2-library";

const READ_STATE: &str =
    "try { return localStorage.getItem('rv2-library'); } catch (e) { return null; }";

/// Installed once per page: the ⌘K, Ctrl+K and `/` shortcuts, and the focus trap
/// and Escape for the mobile drawer. Plain DOM code, so no Rust callback is needed.
const SHORTCUTS: &str = r#"
(function () {
  if (window.__rv2Library) { return; }
  window.__rv2Library = true;
  function typing(el) {
    return !!el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || el.isContentEditable);
  }
  document.addEventListener('keydown', function (e) {
    var search = document.getElementById('lib-search');
    if (!search) { return; }
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault(); search.focus(); search.select(); return;
    }
    if (e.key === '/' && !e.metaKey && !e.ctrlKey && !typing(e.target)) {
      e.preventDefault(); search.focus(); return;
    }
    var root = document.querySelector('.lib');
    if (!root || root.getAttribute('data-drawer') !== 'open') { return; }
    if (e.key === 'Escape') {
      if (document.activeElement === search && search.value) { return; }
      e.preventDefault();
      var close = document.getElementById('lib-drawer-close');
      if (close) { close.click(); }
      return;
    }
    if (e.key === 'Tab') {
      var side = root.querySelector('.lib-side');
      var stops = Array.prototype.slice.call(side.querySelectorAll('a[href], button, input'));
      if (stops.length === 0) { return; }
      var first = stops[0];
      var last = stops[stops.length - 1];
      if (e.shiftKey && document.activeElement === first) { e.preventDefault(); last.focus(); }
      else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first.focus(); }
    }
  });
})();
"#;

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
    let _ = document::eval(&format!(
        "requestAnimationFrame(() => {{ \
           const box = document.getElementById('lib-results'); \
           const el = document.getElementById('{id}'); \
           if (box && el) {{ box.scrollTop += el.getBoundingClientRect().top - box.getBoundingClientRect().top; }} \
         }});"
    ));
}

fn go_to(slug: &str) {
    let _ = document::eval(&format!("window.location.assign('/components/{slug}')"));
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
                go_to(entry.slug);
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

    // Client only: the viewer's saved state replaces the server's defaults once read.
    use_effect(move || {
        spawn(async move {
            let saved = document::eval(READ_STATE)
                .await
                .ok()
                .and_then(|value| value.as_str().map(str::to_string))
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
    });

    // Writes only after the read above, so the defaults cannot overwrite a saved state.
    use_effect(move || {
        if !loaded() {
            return;
        }
        let labels = closed()
            .iter()
            .map(|group| format!("\"{}\"", group.label()))
            .collect::<Vec<_>>()
            .join(",");
        let state = format!("{{\"collapsed\":{},\"closed\":[{labels}]}}", collapsed());
        let _ = document::eval(&format!(
            "try {{ localStorage.setItem('{STORAGE_KEY}', '{state}'); }} catch (e) {{}}"
        ));
    });

    use_effect(move || {
        let _ = document::eval(SHORTCUTS);
        let _ = document::eval(
            "const box = document.getElementById('lib-results'); \
             const el = box && box.querySelector('[aria-current=\"page\"]'); \
             if (el) { box.scrollTop += el.getBoundingClientRect().top - box.getBoundingClientRect().top - box.clientHeight / 3; }",
        );
    });

    use_effect(move || {
        if drawer() {
            let _ = document::eval("document.getElementById('lib-search')?.focus();");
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

    rsx! {
        aside { class: "lib-side", aria_label: "Component library",
            div { class: "lib-top",
                RawLink {
                    href: "/components",
                    class: "lib-brand",
                    id: None,
                    current: false,
                    highlighted: false,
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
                    RawLink { href: "/components", class: "lib-rail-link", id: None, current: false, highlighted: false,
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
                            href: "/components",
                            class: "lib-link",
                            id: None,
                            current: active.is_none() && !searching,
                            highlighted: false,
                            Icon { glyph: Glyph::Grid }
                            "Library index"
                        }
                    }
                    li {
                        RawLink { href: "/kit", class: "lib-link", id: None, current: false, highlighted: false,
                            Icon { glyph: Glyph::Package }
                            "Kit"
                        }
                    }
                    li {
                        RawLink { href: "/motion", class: "lib-link", id: None, current: false, highlighted: false,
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
                                                href: format!("/components/{}", item.entry.slug),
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
