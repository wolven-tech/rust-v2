use dioxus::prelude::*;

pub mod content;
pub mod illustrations;
pub mod inputs;
pub mod navigation;
pub mod overlays;
pub mod primitives;
pub mod visuals;

#[component]
pub fn Section(id: &'static str, title: &'static str, children: Element) -> Element {
    rsx! {
        section { id: "{id}", class: "gl-sec",
            h2 { "{title}" }
            {children}
        }
    }
}

/// Affect items have no slug of their own; the page slug is derived from the name
/// (`AlertDialog` becomes `alert-dialog`), so the registry and the gallery agree.
pub fn slug_of(name: &str) -> String {
    let mut slug = String::new();
    let mut previous_lower = false;
    for ch in name.chars() {
        if ch.is_alphanumeric() {
            if ch.is_uppercase() && previous_lower {
                slug.push('-');
            }
            slug.extend(ch.to_lowercase());
            previous_lower = ch.is_lowercase() || ch.is_ascii_digit();
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
            previous_lower = false;
        }
    }
    slug.trim_end_matches('-').to_string()
}

/// With a page-level `only_item` signal set, an item that is not the page's
/// renders nothing, so a registry page mounts exactly one demo.
#[component]
pub fn Item(name: &'static str, #[props(default)] wide: bool, children: Element) -> Element {
    if let Some(only) = try_consume_context::<Signal<Option<String>>>()
        && only().is_some_and(|slug| slug != slug_of(name))
    {
        return rsx! {};
    }
    let card = if wide {
        "gl-card gl-card-wide"
    } else {
        "gl-card"
    };
    rsx! {
        article { class: "gl-item",
            h3 { "{name}" }
            div { class: "gl-stage",
                div { class: "{card}", {children} }
            }
        }
    }
}

#[component]
pub fn Ex(label: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "gl-ex",
            p { class: "gl-ex-label", "{label}" }
            div { class: "gl-ex-body", {children} }
        }
    }
}

pub fn glyph(path: &'static str) -> Element {
    rsx! {
        svg {
            view_box: "0 0 16 16",
            width: "16",
            height: "16",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.6",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: path }
        }
    }
}
