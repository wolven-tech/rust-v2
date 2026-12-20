use dioxus::prelude::*;

pub mod agents;
pub mod blocks;
pub mod components;
pub mod illustrations;
pub mod motion;
pub mod screens;

#[component]
pub fn Item(slug: &'static str, name: &'static str, children: Element) -> Element {
    let only_item = use_context::<Signal<Option<String>>>();
    let mounted = only_item().is_none_or(|only| only == slug);
    rsx! {
        article { class: "gl-item", "data-gl": "{slug}",
            h3 { "{name}" }
            if mounted { {children} }
        }
    }
}

/// Epoch milliseconds at 2026-11-21T00:00Z. Demo data is written relative to
/// it, and demos pass it as `clock_ms` so elapsed times agree across demos.
pub const NOW_MS: u64 = 1_795_219_200_000;
