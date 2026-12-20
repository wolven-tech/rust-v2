//! Product scene card: a portfolio entry with a framed 3D scene above the audience it
//! serves, its name, its promise, an availability label and its links. A grid lays the
//! cards out two to a row.
//!
//! Design choice: one scene image can hold many tiles. `SceneArt` names the tile by
//! column and row and the image is scaled and offset so only that tile shows, so a
//! portfolio ships one cached sprite instead of one file per product.
//! Design choice: hover and keyboard focus lift the card and lean the scene back with
//! CSS alone, so the effect survives a host that strips scripts from its static pages.
//! The lean lives inside `prefers-reduced-motion: no-preference`.
//! Design choice: the scene is decorative when it has no label; with a label it is an
//! `img` role carrying that label, and the image inside stays empty-alt either way.
//! Design choice: an external link opens a new tab with `noopener noreferrer`.
//!
//! Browser checks: the tile crop matches the named column and row at every width; hover
//! and focus within lift the card and lean the scene; reduced motion keeps both still;
//! two columns become one at phone width; dark theme keeps the scene frame readable.

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list};

const CSS: Asset = asset!("/assets/product-scene-card.css");

/// One tile of a scene image laid out as an even grid of `columns` by `rows`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneArt {
    pub src: String,
    pub columns: u32,
    pub rows: u32,
    /// Zero-based column of the tile.
    pub column: u32,
    /// Zero-based row of the tile.
    pub row: u32,
}

impl SceneArt {
    /// A whole image, not a sprite.
    pub fn single(src: impl Into<String>) -> Self {
        Self {
            src: src.into(),
            columns: 1,
            rows: 1,
            column: 0,
            row: 0,
        }
    }

    /// One tile of a sprite.
    pub fn tile(src: impl Into<String>, columns: u32, rows: u32, column: u32, row: u32) -> Self {
        Self {
            src: src.into(),
            columns,
            rows,
            column,
            row,
        }
    }
}

/// Inline style that scales the image to the grid and offsets it to the tile. A tile
/// outside the grid is clamped to the last column or row.
pub fn sprite_style(art: &SceneArt) -> String {
    let columns = art.columns.max(1);
    let rows = art.rows.max(1);
    let column = art.column.min(columns - 1);
    let row = art.row.min(rows - 1);
    format!(
        "width: {}%; height: {}%; left: -{}%; top: -{}%;",
        columns * 100,
        rows * 100,
        column * 100,
        row * 100,
    )
}

/// How far along the product is. Each maps to its own tone, none of them a fault colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
    Live,
    Pilot,
    InReview,
    InDevelopment,
}

impl Availability {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Pilot => "pilot",
            Self::InReview => "review",
            Self::InDevelopment => "building",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardLink {
    pub label: String,
    pub href: String,
    pub external: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeadingLevel {
    H2,
    #[default]
    H3,
}

/// The portfolio grid: two cards to a row, one at phone width.
#[component]
pub fn ProductSceneGrid(
    #[props(into)] label: String,
    #[props(default, into)] class: String,
    children: Element,
) -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section { class: class_list("kit-psc-grid", &class), "aria-label": label, {children} }
    }
}

/// One product. `status` pairs the availability with the words shown for it, so hosts
/// keep their own wording.
#[component]
pub fn ProductSceneCard(
    #[props(into)] name: String,
    #[props(into)] promise: String,
    #[props(default)] scene: Option<SceneArt>,
    #[props(default)] scene_label: Option<String>,
    #[props(default)] audience: Option<String>,
    #[props(default)] status: Option<(Availability, String)>,
    #[props(default)] primary: Option<CardLink>,
    #[props(default)] secondary: Vec<CardLink>,
    #[props(default)] footnote: Option<String>,
    #[props(default)] heading: HeadingLevel,
    #[props(default, into)] class: String,
) -> Element {
    let links: Vec<(CardLink, bool)> = primary
        .into_iter()
        .map(|link| (link, true))
        .chain(secondary.into_iter().map(|link| (link, false)))
        .collect();

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        article { class: class_list("kit-psc", &class),
            if let Some(art) = scene {
                div {
                    class: "kit-psc__scene",
                    role: scene_label.as_ref().map(|_| "img"),
                    "aria-label": scene_label.clone(),
                    "aria-hidden": scene_label.is_none().then_some("true"),
                    img {
                        class: "kit-psc__art",
                        src: art.src.clone(),
                        alt: "",
                        loading: "lazy",
                        decoding: "async",
                        style: sprite_style(&art),
                    }
                }
            }
            div { class: "kit-psc__body",
                div { class: "kit-psc__meta",
                    if let Some(audience) = audience {
                        p { class: "kit-psc__audience", "{audience}" }
                    }
                    if let Some((availability, words)) = status {
                        span { class: "kit-psc__status", "data-availability": availability.as_str(), "{words}" }
                    }
                }
                match heading {
                    HeadingLevel::H2 => rsx! { h2 { class: "kit-psc__name", "{name}" } },
                    HeadingLevel::H3 => rsx! { h3 { class: "kit-psc__name", "{name}" } },
                }
                p { class: "kit-psc__promise", "{promise}" }
                if !links.is_empty() {
                    div { class: "kit-psc__links",
                        for (link, is_primary) in links {
                            a {
                                class: if is_primary { "kit-psc__link kit-psc__link--primary" } else { "kit-psc__link" },
                                href: link.href,
                                target: link.external.then_some("_blank"),
                                rel: link.external.then_some("noopener noreferrer"),
                                "{link.label}"
                                span { class: "kit-psc__arrow", "aria-hidden": "true",
                                    if link.external { "↗" } else { "→" }
                                }
                            }
                        }
                    }
                }
                if let Some(note) = footnote {
                    p { class: "kit-psc__footnote", "{note}" }
                }
            }
        }
    }
}
