//! One item's page: breadcrumb, title and summary, a toolbar for the preview
//! (Preview or Usage, theme, width, replay), the live demo, the usage notes, and
//! prev and next.

use dioxus::prelude::*;
use rv2_gallery::registry::{Entry, Source};
use rv2_ui::{ArrowLink, Badge, BadgeFill, Button, Heading, SegmentedControl, Size, Text, Tone};

use super::{Library, RawLink, sorted};
use crate::{DiscoveryHead, PUBLIC_PRODUCT_NAME, Shell};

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

/// The lines a developer copies: the import, the crate and the spec.
#[component]
fn Usage(slug: String) -> Element {
    let Some(entry) = rv2_gallery::registry::find(&slug) else {
        return rsx! {};
    };
    let import = match entry.source {
        Source::Kit => format!("use {}::{};", entry.module_path, entry.name),
        Source::Affect => format!("use {};", entry.module_path),
    };
    rsx! {
        dl { class: "lib-usage",
            dt { "Import" }
            dd { code { "{import}" } }
            dt { "Crate" }
            dd { code { {source_label(entry)} } }
            dt { "Group" }
            dd { {entry.group.label()} }
            dt { "Spec" }
            dd {
                if let Some(spec) = entry.spec {
                    code { "{spec}" }
                } else {
                    Text { tone: Tone::Muted, "No functional spec. rv2-affect is a port of the affectUI components." }
                }
            }
        }
    }
}

#[component]
pub fn ComponentDetail(slug: String) -> Element {
    let mut view = use_signal(|| "preview".to_string());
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
    let heading = format!("{} | Component library | {PUBLIC_PRODUCT_NAME}", entry.name);
    let theme_value = if dark() { "dark" } else { "light" }.to_string();
    let width_value = if phone() { "phone" } else { "full" }.to_string();
    let previewing = view() == "preview";

    rsx! {
        DiscoveryHead {
            title: heading,
            description: entry.summary.to_string(),
            path: format!("/components/{}", entry.slug),
        }
        Shell { current: "components",
            Library { active: Some(entry.slug.to_string()),
                div { class: "lib-page",
                    nav { class: "lib-crumbs", aria_label: "Breadcrumb",
                        ol {
                            li { RawLink { href: "/components", class: "lib-crumb", id: None, current: false, highlighted: false, "Library" } }
                            li { aria_hidden: "true", "›" }
                            li { {entry.group.label()} }
                            li { aria_hidden: "true", "›" }
                            li { span { aria_current: "page", "{entry.name}" } }
                        }
                    }
                    header { class: "lib-head",
                        Heading { class: "lib-title", "{entry.name}" }
                        p { class: "lib-summary", "{entry.summary}" }
                        div { class: "lib-badges",
                            Badge { fill: BadgeFill::Tint, {source_label(entry)} }
                            if entry.new {
                                Badge { fill: BadgeFill::Tint, "New" }
                            }
                        }
                    }
                    div { class: "lib-toolbar",
                        SegmentedControl {
                            label: "View",
                            options: vec![("preview".to_string(), "Preview".to_string()), ("usage".to_string(), "Usage".to_string())],
                            value: view(),
                            onchange: move |next: String| view.set(next),
                        }
                        if previewing {
                            SegmentedControl {
                                label: "Theme",
                                options: vec![("light".to_string(), "Light".to_string()), ("dark".to_string(), "Dark".to_string())],
                                value: theme_value,
                                onchange: move |next: String| dark.set(next == "dark"),
                            }
                            SegmentedControl {
                                label: "Width",
                                options: vec![("full".to_string(), "Full".to_string()), ("phone".to_string(), "Phone 390px".to_string())],
                                value: width_value,
                                onchange: move |next: String| phone.set(next == "phone"),
                            }
                            Button {
                                size: Size::Small,
                                onclick: move |_| replay += 1,
                                "Replay"
                            }
                        }
                    }
                    if previewing {
                        section { class: "lib-stage", aria_label: "Live preview",
                            Preview {
                                key: "{replay()}",
                                slug: entry.slug.to_string(),
                                dark: dark(),
                                phone: phone(),
                            }
                        }
                    } else {
                        Usage { slug: entry.slug.to_string() }
                    }
                    nav { class: "lib-pager", aria_label: "Previous and next component",
                        if let Some(prev) = prev {
                            ArrowLink { href: format!("/components/{}", prev.slug), "{prev.name}" }
                        }
                        if let Some(next) = next {
                            ArrowLink { href: format!("/components/{}", next.slug), "{next.name}" }
                        }
                    }
                }
            }
        }
    }
}
