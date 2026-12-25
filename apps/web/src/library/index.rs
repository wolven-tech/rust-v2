//! `/components`: every item as a card, with chips that narrow the grid to one group.
//! The grid is in the HTML unfiltered, so a crawler reads every card.

use dioxus::prelude::*;
use rv2_gallery::registry::{Entry, Group, Source, crate_list};
use rv2_ui::{Chip, ChipGroup, Eyebrow, Heading, Text, Tone};

use super::icons::{Glyph, Icon, group_glyph};
use super::{LibraryPage, RawLink, sorted};
use crate::PUBLIC_PRODUCT_NAME;
use crate::router::component_href;

#[component]
pub fn ComponentsIndex() -> Element {
    let mut filter = use_signal(|| None::<Group>);
    let mut from = use_signal(|| None::<Source>);
    let crates = crate_list();
    let entries = sorted();
    let total = entries.len();
    let selected = filter();
    let selected_source = from();
    let shown: Vec<&'static Entry> = entries
        .iter()
        .copied()
        .filter(|entry| selected.is_none_or(|group| entry.group == group))
        .filter(|entry| selected_source.is_none_or(|source| entry.source == source))
        .collect();
    let source_counts: Vec<(Source, usize)> = Source::ALL
        .into_iter()
        .map(|source| {
            (
                source,
                entries
                    .iter()
                    .filter(|entry| entry.source == source)
                    .count(),
            )
        })
        .filter(|(_, count)| *count > 0)
        .collect();
    let counts: Vec<(Group, usize)> = Group::ALL
        .into_iter()
        .map(|group| {
            (
                group,
                entries.iter().filter(|entry| entry.group == group).count(),
            )
        })
        .collect();

    rsx! {
        LibraryPage {
            title: format!("Component library | {PUBLIC_PRODUCT_NAME}"),
            description: format!(
                "{total} components from {crates} with a live preview: agent, screen, block, illustration and motion items, each with its import path and spec."
            ),
            active: None::<String>,
            div { class: "lib-page",
                header { class: "lib-head",
                    Eyebrow { "{crates}" }
                    Heading { level: 1, class: "lib-title", "Component library" }
                    Text { class: "lib-summary", tone: Tone::Muted,
                        "{total} items. Pick one to see it running, switch its theme and width, and copy its import path."
                    }
                }
                ChipGroup { label: "Filter by group", class: "lib-chips",
                    Chip {
                        active: selected.is_none(),
                        onclick: move |_| filter.set(None),
                        Icon { glyph: Glyph::Grid, size: 14 }
                        "All {total}"
                    }
                    for (group, count) in counts {
                        Chip {
                            active: selected == Some(group),
                            onclick: move |_| filter.set(Some(group)),
                            Icon { glyph: group_glyph(group), size: 14 }
                            {format!("{} {}", group.label(), count)}
                        }
                    }
                }
                ChipGroup { label: "Filter by crate", class: "lib-chips",
                    Chip {
                        active: selected_source.is_none(),
                        onclick: move |_| from.set(None),
                        "Every crate"
                    }
                    for (source, count) in source_counts {
                        Chip {
                            active: selected_source == Some(source),
                            onclick: move |_| from.set(Some(source)),
                            {format!("{} {}", source.label(), count)}
                        }
                    }
                }
                ul { class: "lib-grid",
                    for entry in shown {
                        li { key: "{entry.slug}",
                            RawLink { href: component_href(entry.slug), class: "lib-card",
                                span { class: "lib-card-top",
                                    span { class: "lib-card-mark", Icon { glyph: group_glyph(entry.group), size: 18 } }
                                    span { class: "lib-card-group", {entry.group.label()} }
                                    if entry.new {
                                        span { class: "lib-new", "New" }
                                    }
                                }
                                span { class: "lib-card-name", "{entry.name}" }
                                span { class: "lib-card-summary", "{entry.summary}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
