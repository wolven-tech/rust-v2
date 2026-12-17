//! One item's page. The main column holds the breadcrumb, title, the live demo
//! with its theme, width and replay tools, and prev and next. A details column
//! beside it, below it on narrow screens, holds the import line, the crate,
//! group and spec, neighbours in the same group, and the keyboard shortcuts.

use dioxus::prelude::*;
use rv2_gallery::registry::{Entry, Source};
use rv2_ui::{ArrowLink, Badge, BadgeFill, Heading, Text, Tone};

use super::icons::{Glyph, Icon, group_glyph};
use super::{Library, RawIconButton, RawLink, sorted};
use crate::PUBLIC_PRODUCT_NAME;
use crate::head::DiscoveryHead;
use crate::shell::Shell;

/// Neighbours listed in the details column.
const NEIGHBOURS: usize = 8;

/// Renders the demo under the viewer's theme and width. Keyed by the replay
/// counter, so a replay remounts the demo from its initial state.
#[component]
fn Preview(slug: String, dark: bool, phone: bool) -> Element {
    use_context_provider(|| Signal::new(Some(slug.clone())));
    let Some(entry) = rv2_gallery::registry::find(&slug) else {
        return rsx! {};
    };
    let theme = if dark { "dark" } else { "light" };
    let width = if phone { "phone" } else { "full" };
    rsx! {
        div { class: "gl lib-preview", "data-theme": "{theme}", "data-width": "{width}",
            {(entry.demo)()}
        }
    }
}

fn source_label(entry: &Entry) -> &'static str {
    match entry.source {
        Source::Kit => "rv2-kit",
        Source::Affect => "rv2-affect",
    }
}

fn import_line(entry: &Entry) -> String {
    match entry.source {
        Source::Kit => format!("use {}::{};", entry.module_path, entry.name),
        Source::Affect => format!("use {};", entry.module_path),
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
fn Details(slug: String) -> Element {
    let mut copied = use_signal(|| false);
    let Some(entry) = rv2_gallery::registry::find(&slug) else {
        return rsx! {};
    };
    let import = import_line(entry);
    let quoted = serde_json::to_string(&import).unwrap_or_default();
    rsx! {
        section { class: "lib-panel", aria_labelledby: "lib-use-title",
            Heading { class: "lib-panel-title", span { id: "lib-use-title", "Use it" } }
            div { class: "lib-import",
                code { "{import}" }
                RawIconButton {
                    label: if copied() { "Copied" } else { "Copy import" },
                    pressed: None,
                    onclick: move |_| {
                        let _ = document::eval(&format!(
                            "navigator.clipboard && navigator.clipboard.writeText({quoted});"
                        ));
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
                        } else {
                            Text { tone: Tone::Muted, "None. rv2-affect ports the affectUI components." }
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
        return rsx! {
            DiscoveryHead {
                title: format!("Component not found | {PUBLIC_PRODUCT_NAME}"),
                description: "No component library item has this address.".to_string(),
                path: format!("/components/{slug}"),
            }
            Shell { current: "components",
                Library { active: None::<String>,
                    div { class: "lib-page",
                        p { "No component has the address /components/{slug}." }
                        ArrowLink { href: "/components", "Back to the library" }
                    }
                }
            }
        };
    };
    let entry = all[position];
    let prev = position.checked_sub(1).map(|index| all[index]);
    let next = all.get(position + 1).copied();
    let nearby = neighbours(&all, entry);
    let heading = format!("{} | Component library | {PUBLIC_PRODUCT_NAME}", entry.name);
    let width_label = if phone() {
        "Phone, 390px"
    } else {
        "Full width"
    };

    rsx! {
        DiscoveryHead {
            title: heading,
            description: entry.summary.to_string(),
            path: format!("/components/{}", entry.slug),
        }
        Shell { current: "components",
            Library { active: Some(entry.slug.to_string()),
                div { class: "lib-page lib-detail",
                    div { class: "lib-detail-main",
                        nav { class: "lib-crumbs", aria_label: "Breadcrumb",
                            ol {
                                li {
                                    RawLink { href: "/components", class: "lib-crumb", id: None, current: false, highlighted: false,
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
                                    slug: entry.slug.to_string(),
                                    dark: dark(),
                                    phone: phone(),
                                }
                            }
                        }
                        nav { class: "lib-pager", aria_label: "Previous and next component",
                            if let Some(prev) = prev {
                                RawLink { href: format!("/components/{}", prev.slug), class: "lib-pager-link", id: None, current: false, highlighted: false,
                                    span { class: "lib-pager-dir", "Previous" }
                                    span { class: "lib-pager-name", "{prev.name}" }
                                }
                            }
                            if let Some(next) = next {
                                RawLink { href: format!("/components/{}", next.slug), class: "lib-pager-link lib-pager-next", id: None, current: false, highlighted: false,
                                    span { class: "lib-pager-dir", "Next" }
                                    span { class: "lib-pager-name", "{next.name}" }
                                }
                            }
                        }
                    }
                    aside { class: "lib-detail-side", aria_label: "About {entry.name}",
                        Details { key: "{entry.slug}", slug: entry.slug.to_string() }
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
                                            href: format!("/components/{}", other.slug),
                                            class: "lib-near-link",
                                            id: None,
                                            current: other.slug == entry.slug,
                                            highlighted: false,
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
}
