//! `/components`: every item as a card, with chips that narrow the grid to one group.
//! The grid is in the HTML unfiltered, so a crawler reads every card.

use dioxus::prelude::*;
use rv2_gallery::registry::{Entry, Group};
use rv2_ui::{Chip, ChipGroup, Eyebrow, Heading, Text, Tone};

use super::icons::{Glyph, Icon, group_glyph};
use super::{Library, RawLink, sorted};
use crate::PUBLIC_PRODUCT_NAME;
use crate::head::DiscoveryHead;
use crate::shell::Shell;

#[component]
pub fn ComponentsIndex() -> Element {
    let mut filter = use_signal(|| None::<Group>);
    let entries = sorted();
    let total = entries.len();
    let selected = filter();
    let shown: Vec<&'static Entry> = entries
        .iter()
        .copied()
        .filter(|entry| selected.is_none_or(|group| entry.group == group))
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
        DiscoveryHead {
            title: format!("Component library | {PUBLIC_PRODUCT_NAME}"),
            description: format!(
                "{total} rv2 components with a live preview: agent, screen, block, illustration and motion items, each with its import path and spec."
            ),
            path: "/components".to_string(),
        }
        Shell { current: "components",
            Library { active: None::<String>,
                div { class: "lib-page",
                    header { class: "lib-head",
                        Eyebrow { "rv2-kit and rv2-affect" }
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
                    ul { class: "lib-grid",
                        for entry in shown {
                            li { key: "{entry.slug}",
                                RawLink {
                                    href: format!("/components/{}", entry.slug),
                                    class: "lib-card",
                                    id: None,
                                    current: false,
                                    highlighted: false,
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
}
