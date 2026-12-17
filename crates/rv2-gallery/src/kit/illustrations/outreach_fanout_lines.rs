use crate::kit::Item;
use dioxus::prelude::*;

/// Generic kit icons standing in for the caller's destination marks.
fn icon_envelope() -> Element {
    rsx! {
        svg { class: "gl-glyph", "viewBox": "0 0 16 16", width: "18", height: "18", "aria-hidden": "true",
            fill: "none", stroke: "currentColor", "stroke-width": "1.3",
            rect { x: "2", y: "3.5", width: "12", height: "9", rx: "1.5" }
            path { d: "M2.5 4.5 8 9l5.5-4.5" }
        }
    }
}

fn icon_bubble() -> Element {
    rsx! {
        svg { class: "gl-glyph", "viewBox": "0 0 16 16", width: "18", height: "18", "aria-hidden": "true",
            fill: "none", stroke: "currentColor", "stroke-width": "1.3",
            path { d: "M3 3.5h10a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1H7l-3 2.5V10.5H3a1 1 0 0 1-1-1v-5a1 1 0 0 1 1-1z" }
        }
    }
}

fn icon_document() -> Element {
    rsx! {
        svg { class: "gl-glyph", "viewBox": "0 0 16 16", width: "18", height: "18", "aria-hidden": "true",
            fill: "none", stroke: "currentColor", "stroke-width": "1.3",
            path { d: "M4 2.5h5l3 3v8H4z" }
            path { d: "M6.5 8.5h3M6.5 11h3" }
        }
    }
}

#[component]
pub fn FanoutDemo() -> Element {
    use rv2_kit::illustrations::outreach_fanout_lines::{Endpoint, OutreachFanoutLines};
    let mut active = use_signal(|| None::<String>);
    let mut picked = use_signal(String::new);
    let destinations = vec![
        Endpoint {
            id: "mail".into(),
            label: "Email".into(),
            icon: Some(icon_envelope()),
        },
        Endpoint {
            id: "chat".into(),
            label: "Chat".into(),
            icon: Some(icon_bubble()),
        },
        Endpoint {
            id: "docs".into(),
            label: "Documents".into(),
            icon: Some(icon_document()),
        },
    ];
    rsx! {
        Item { slug: "outreach-fanout-lines", name: "OutreachFanoutLines",
            OutreachFanoutLines {
                destinations: destinations.clone(),
                active_destination_id: active(),
                on_select: move |id: String| {
                    picked.set(id.clone());
                    active.set(Some(id));
                },
            }
            div { class: "gl-out", "data-out": "outreach-fanout-lines", {picked()} }
        }
    }
}
