//! One item's page. The main column holds the breadcrumb, title, the live demo
//! with its theme, width and replay tools, and prev and next. A details column
//! beside it, below it on narrow screens, holds the import line, the crate,
//! group and spec, neighbours in the same group, and the keyboard shortcuts.

use dioxus::prelude::*;
use rv2_gallery::registry::{Entry, Source};
use rv2_ui::{ArrowLink, Badge, BadgeFill, Heading, Text, Tone};

use super::icons::{Glyph, Icon, group_glyph};
use super::{LibraryPage, RawIconButton, RawLink, sorted};
use crate::PUBLIC_PRODUCT_NAME;
use crate::router::{Route, component_href};

/// Neighbours listed in the details column.
const NEIGHBOURS: usize = 8;

/// A registry entry as a prop. Entries are equal when their slugs are: `Entry`
/// holds a `fn` pointer, and comparing those is not reliable.
#[derive(Clone, Copy)]
struct Item(&'static Entry);

impl PartialEq for Item {
    fn eq(&self, other: &Self) -> bool {
        self.0.slug == other.0.slug
    }
}

/// Renders the demo under the viewer's theme and width. Keyed by the replay
/// counter, so a replay remounts the demo from its initial state.
#[component]
fn Preview(item: Item, dark: bool, phone: bool) -> Element {
    let Item(entry) = item;
    use_context_provider(|| Signal::new(Some(entry.slug.to_string())));
    let theme = if dark { "dark" } else { "light" };
    let width = if phone { "phone" } else { "full" };
    rsx! {
        div { class: "gl lib-preview", "data-theme": "{theme}", "data-width": "{width}",
            {(entry.demo)()}
        }
    }
}

fn source_label(entry: &Entry) -> &'static str {
    entry.source.label()
}

fn import_line(entry: &Entry) -> String {
    match entry.source {
        Source::Kit => format!("use {}::{};", entry.module_path, entry.name),
        Source::Affect => format!("use {};", entry.module_path),
        Source::Shadcn => format!("use {}::{};", entry.module_path, entry.name),
    }
}

/// Up to `NEIGHBOURS` items of `entry`'s group around it, in library order.
fn neighbours(all: &[&'static Entry], entry: &Entry) -> Vec<&'static Entry> {
    let group: Vec<&'static Entry> = all
        .iter()
        .copied()
        .filter(|other| other.group == entry.group)
        .collect();
    let at = group
        .iter()
        .position(|other| other.slug == entry.slug)
        .unwrap_or(0);
    let start = at
        .saturating_sub(NEIGHBOURS / 2)
        .min(group.len().saturating_sub(NEIGHBOURS));
    group.into_iter().skip(start).take(NEIGHBOURS).collect()
}

/// The import line, the crate, group and spec, with a copy button for the import.
#[component]
fn Details(item: Item) -> Element {
    let Item(entry) = item;
    let mut copied = use_signal(|| false);
    let import = import_line(entry);
    let copy = import.clone();
    rsx! {
        section { class: "lib-panel", aria_labelledby: "lib-use-title",
            Heading { class: "lib-panel-title", span { id: "lib-use-title", "Use it" } }
            div { class: "lib-import",
                code { "{import}" }
                RawIconButton {
                    label: if copied() { "Copied" } else { "Copy import" },
                    pressed: None,
                    onclick: move |_| {
                        rv2_affect::dom::copy_to_clipboard(&copy);
                        copied.set(true);
                    },
                    Icon { glyph: if copied() { Glyph::Check } else { Glyph::Copy } }
                }
            }
            dl { class: "lib-facts",
                div {
                    dt { Icon { glyph: Glyph::Package } "Crate" }
                    dd { code { {source_label(entry)} } }
                }
                div {
                    dt { Icon { glyph: group_glyph(entry.group) } "Group" }
                    dd { {entry.group.label()} }
                }
                div {
                    dt { Icon { glyph: Glyph::File } "Spec" }
                    dd {
                        if let Some(spec) = entry.spec {
                            code { "{spec}" }
                        } else if let Some(provenance) = entry.source.provenance() {
                            Text { tone: Tone::Muted, "None. {provenance}" }
                            if let Some(upstream) = entry.upstream_path() {
                                code { "{upstream}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ComponentDetail(slug: String) -> Element {
    let mut dark = use_signal(|| false);
    let mut phone = use_signal(|| false);
    let mut replay = use_signal(|| 0u32);

    let all = sorted();
    let Some(position) = all.iter().position(|entry| entry.slug == slug) else {
        let index = Route::ComponentsIndex {}.to_string();
        return rsx! {
            LibraryPage {
                title: format!("Component not found | {PUBLIC_PRODUCT_NAME}"),
                description: "No component library item has this address.",
                active: None::<String>,
                div { class: "lib-page",
                    p { "No component has the address {component_href(&slug)}." }
                    ArrowLink { href: index, "Back to the library" }
                }
            }
        };
    };
    let entry = all[position];
    let prev = position.checked_sub(1).map(|index| all[index]);
    let next = all.get(position + 1).copied();
    let nearby = neighbours(&all, entry);
    let heading = format!("{} | Component library | {PUBLIC_PRODUCT_NAME}", entry.name);
    // rv2-shadcn's responsive classes are viewport media queries, so a
    // 390 px stage narrows the block but leaves its breakpoints on the window.
    let width_label = match (phone(), entry.source) {
        (true, Source::Shadcn) => "Phone width only: breakpoints follow the window",
        (true, _) => "Phone, 390px",
        (false, _) => "Full width",
    };

    rsx! {
        LibraryPage {
            title: heading,
            description: entry.summary,
            active: Some(entry.slug.to_string()),
            div { class: "lib-page lib-detail",
                div { class: "lib-detail-main",
                    nav { class: "lib-crumbs", aria_label: "Breadcrumb",
                        ol {
                            li {
                                RawLink { href: Route::ComponentsIndex {}.to_string(), class: "lib-crumb",
                                    Icon { glyph: Glyph::Grid, size: 14 }
                                    "Library"
                                }
                            }
                            li { aria_hidden: "true", Icon { glyph: Glyph::Chevron, size: 12 } }
                            li { Icon { glyph: group_glyph(entry.group), size: 14 } {entry.group.label()} }
                            li { aria_hidden: "true", Icon { glyph: Glyph::Chevron, size: 12 } }
                            li { span { aria_current: "page", "{entry.name}" } }
                        }
                    }
                    header { class: "lib-head",
                        div { class: "lib-title-row",
                            span { class: "lib-title-mark", aria_hidden: "true",
                                Icon { glyph: group_glyph(entry.group), size: 22 }
                            }
                            Heading { level: 1, class: "lib-title", "{entry.name}" }
                        }
                        p { class: "lib-summary", "{entry.summary}" }
                        div { class: "lib-badges",
                            Badge { fill: BadgeFill::Tint, {source_label(entry)} }
                            if entry.new {
                                Badge { fill: BadgeFill::Tint, "New" }
                            }
                        }
                    }
                    section { class: "lib-stage", aria_label: "Live preview",
                        div { class: "lib-stage-bar",
                            span { class: "lib-stage-label",
                                span { class: "lib-live", aria_hidden: "true" }
                                "Live preview"
                                span { class: "lib-stage-meta", "{width_label}" }
                            }
                            div { class: "lib-stage-tools", role: "toolbar", aria_label: "Preview options",
                                div { class: "lib-seg", role: "group", aria_label: "Theme",
                                    RawIconButton { label: "Light theme", pressed: Some(!dark()), onclick: move |_| dark.set(false),
                                        Icon { glyph: Glyph::Sun }
                                    }
                                    RawIconButton { label: "Dark theme", pressed: Some(dark()), onclick: move |_| dark.set(true),
                                        Icon { glyph: Glyph::Moon }
                                    }
                                }
                                div { class: "lib-seg", role: "group", aria_label: "Width",
                                    RawIconButton { label: "Full width", pressed: Some(!phone()), onclick: move |_| phone.set(false),
                                        Icon { glyph: Glyph::Laptop }
                                    }
                                    RawIconButton { label: "Phone width, 390px", pressed: Some(phone()), onclick: move |_| phone.set(true),
                                        Icon { glyph: Glyph::Phone }
                                    }
                                }
                                RawIconButton { label: "Replay", pressed: None, onclick: move |_| replay += 1,
                                    Icon { glyph: Glyph::Replay }
                                }
                            }
                        }
                        div { class: "lib-stage-body", "data-theme": if dark() { "dark" } else { "light" },
                            Preview {
                                key: "{replay()}",
                                item: Item(entry),
                                dark: dark(),
                                phone: phone(),
                            }
                        }
                    }
                    nav { class: "lib-pager", aria_label: "Previous and next component",
                        if let Some(prev) = prev {
                            RawLink { href: component_href(prev.slug), class: "lib-pager-link",
                                span { class: "lib-pager-dir", "Previous" }
                                span { class: "lib-pager-name", "{prev.name}" }
                            }
                        }
                        if let Some(next) = next {
                            RawLink { href: component_href(next.slug), class: "lib-pager-link lib-pager-next",
                                span { class: "lib-pager-dir", "Next" }
                                span { class: "lib-pager-name", "{next.name}" }
                            }
                        }
                    }
                }
                aside { class: "lib-detail-side", aria_label: "About {entry.name}",
                    Details { key: "{entry.slug}", item: Item(entry) }
                    section { class: "lib-panel", aria_labelledby: "lib-near-title",
                        Heading { class: "lib-panel-title",
                            span { id: "lib-near-title",
                                Icon { glyph: group_glyph(entry.group) }
                                "More in {entry.group.label()}"
                            }
                        }
                        ul { class: "lib-near",
                            for other in nearby {
                                li { key: "{other.slug}",
                                    RawLink {
                                        href: component_href(other.slug),
                                        class: "lib-near-link",
                                        current: other.slug == entry.slug,
                                        span { class: "lib-near-name", "{other.name}" }
                                        Icon { glyph: Glyph::Chevron, size: 14 }
                                    }
                                }
                            }
                        }
                    }
                    section { class: "lib-panel", aria_labelledby: "lib-keys-title",
                        Heading { class: "lib-panel-title", span { id: "lib-keys-title", "Keyboard" } }
                        dl { class: "lib-keys",
                            div { dt { kbd { "⌘K" } kbd { "/" } } dd { "Search" } }
                            div { dt { kbd { "↑" } kbd { "↓" } } dd { "Move through results" } }
                            div { dt { kbd { "↵" } } dd { "Open the highlighted item" } }
                            div { dt { kbd { "Esc" } } dd { "Clear the search" } }
                        }
                    }
                }
            }
        }
    }
}
