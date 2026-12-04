//! Spend flow diagram: where an agent run's tokens and money went, as three columns of
//! cards joined by filled bands. Sources feed models, and models feed outcomes.
//!
//! Design choice: one scale serves cards and bands. A band's thickness and a card's
//! height are the amount in the current unit times the same factor, so every band ends
//! inside the slot of its card. A model is as tall as its larger side; the smaller side's
//! bands stop short of the card's edge.
//! Design choice: a link joins a source to a model, or a model to an outcome. Any other
//! pair is dropped, and a pair listed twice is summed.
//! Design choice: the sheen is drawn only while `streaming` is set. At rest the bands are still.
//! Design choice: the detail panel is rv2-affect's `Popover`, which takes focus on open,
//! closes on an outside press, on Escape and when focus leaves, and returns focus to the card.
//! Design choice: the unit switch is rv2-affect's radio `SegmentedControl`.
//! Design choice: compact content is chosen by a CSS container query, so the three columns
//! keep their place and only the card content is trimmed.
//! Not implemented: figures roll toward new values; they change at once.
//! Not implemented: a link without `cost` counts as zero dollars; no price-based estimate.
//! Not implemented: band easing uses CSS `d` transitions, which Safari does not run, so bands snap there.
//! Browser checks: the sheen and twinkle while streaming, bands easing on a unit change,
//! the detail panel beside a card at the body edge, Tab order across the switch and the
//! three columns, Arrow, Home and End movement, phone width with no page scroll, reduced motion.

mod flow;

pub use flow::*;

use std::rc::Rc;

use dioxus::prelude::*;
use rv2_affect::popover::{Popover, Side};
use rv2_affect::segmented_control::{SegmentKind, SegmentOption, SegmentedControl};

use crate::components::series_trend_chart::{SeriesTone, share, share_label};
use crate::internal::{KIT_CSS, class_list, focus_id, next_id};

const CSS: Asset = asset!("/assets/spend-flow-diagram.css");

/// Apps shown as overlapping tiles on a source card.
const TILES: usize = 3;

/// Unit of the band widths and figures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpendUnit {
    #[default]
    Tokens,
    Cost,
}

impl SpendUnit {
    fn key(self) -> &'static str {
        match self {
            Self::Tokens => "tokens",
            Self::Cost => "cost",
        }
    }

    fn from_key(key: &str) -> Self {
        if key == "cost" {
            Self::Cost
        } else {
            Self::Tokens
        }
    }
}

/// What filled the prompt. Picks the glyph and the name shown on a source card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SourceKind {
    #[default]
    System,
    User,
    Agent,
    Tool,
    File,
    Memory,
}

impl SourceKind {
    fn glyph(self) -> &'static str {
        match self {
            Self::System => "§",
            Self::User => "@",
            Self::Agent => "◆",
            Self::Tool => "▲",
            Self::File => "▤",
            Self::Memory => "◎",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::User => "User",
            Self::Agent => "Agent",
            Self::Tool => "Tool",
            Self::File => "File",
            Self::Memory => "Memory",
        }
    }
}

/// What came of the calls. An outcome without a tone draws a neutral mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutcomeTone {
    Delivered,
    Retried,
    Wasted,
}

impl OutcomeTone {
    fn mark(self) -> &'static str {
        match self {
            Self::Delivered => "✓",
            Self::Retried => "↻",
            Self::Wasted => "✕",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Delivered => "delivered",
            Self::Retried => "retried",
            Self::Wasted => "wasted",
        }
    }
}

/// An app shown as a tile on a source card.
#[derive(Clone, Debug, PartialEq)]
pub struct FlowApp {
    pub name: String,
    /// Tooltip of the tile.
    pub path: Option<String>,
    /// Image URL. Without it the tile shows its text.
    pub icon: Option<String>,
    pub color: Option<SeriesTone>,
    /// Text on the tile. Defaults to the first letter of `name`.
    pub tile: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlowSource {
    pub id: String,
    pub label: String,
    pub kind: SourceKind,
    pub color: Option<SeriesTone>,
    /// Image URL shown in place of the kind glyph.
    pub avatar: Option<String>,
    pub apps: Vec<FlowApp>,
    /// Apps in total. The `+N` overflow counts the apps past the tiles shown.
    pub total: Option<usize>,
    /// Extension printed on the card, e.g. "PDF".
    pub file: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlowModel {
    pub id: String,
    pub label: String,
    /// Image URL. Without it the card shows the first letter of the label.
    pub logo: Option<String>,
    /// Blended price per million tokens.
    pub price: Option<f64>,
    /// Shades the model's bands. `None` is a neutral hub.
    pub color: Option<SeriesTone>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlowOutcome {
    pub id: String,
    pub label: String,
    pub tone: Option<OutcomeTone>,
    pub color: Option<SeriesTone>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlowLink {
    pub from: String,
    pub to: String,
    pub tokens: f64,
    /// Dollars. Without it the link counts as zero dollars.
    pub cost: Option<f64>,
}

/// Totals of the previous run. The change badge reads the figure for the current unit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PreviousTotals {
    pub tokens: Option<f64>,
    pub cost: Option<f64>,
}

impl PreviousTotals {
    fn for_unit(self, unit: SpendUnit) -> Option<f64> {
        match unit {
            SpendUnit::Tokens => self.tokens,
            SpendUnit::Cost => self.cost,
        }
    }
}

fn move_focus(event: &KeyboardEvent, key: CardKey, geometry: &Layout, base: &str) {
    let movement = match event.key() {
        Key::ArrowUp => CardMove::Up,
        Key::ArrowDown => CardMove::Down,
        Key::ArrowLeft => CardMove::Left,
        Key::ArrowRight => CardMove::Right,
        Key::Home => CardMove::Home,
        Key::End => CardMove::End,
        _ => return,
    };
    event.prevent_default();
    if let Some(next) = next_card(geometry, key, movement) {
        focus_id(&card_id(base, next));
    }
}

/// Where the detail panel sits: beside a source or model card on its right, an outcome on its left.
fn panel_side(key: Option<CardKey>) -> Side {
    match key {
        Some(CardKey {
            column: Column::Outcome,
            ..
        }) => Side::Left,
        _ => Side::Right,
    }
}

/// Three-column flow of one agent run: sources, models and outcomes joined by bands,
/// with a unit switch, a change badge against the previous run, and a detail panel.
#[component]
pub fn SpendFlowDiagram(
    sources: Vec<FlowSource>,
    models: Vec<FlowModel>,
    outcomes: Vec<FlowOutcome>,
    links: Vec<FlowLink>,
    #[props(default)] previous: Option<PreviousTotals>,
    /// Controlled unit. Leave unset to let the switch manage its own.
    #[props(default)]
    unit: Option<SpendUnit>,
    #[props(default)] default_unit: SpendUnit,
    #[props(default)] on_unit_change: Option<EventHandler<SpendUnit>>,
    #[props(default)] streaming: bool,
    #[props(default = "Spend flow".to_string(), into)] title: String,
    #[props(default = 360.0)] height: f64,
    #[props(default, into)] class_name: String,
) -> Element {
    let base = use_hook(|| format!("kit-sfd-{}", next_id()));
    let mut unit_local = use_signal(|| default_unit);
    let mut hovered = use_signal(|| None::<CardKey>);
    let mut focused = use_signal(|| None::<CardKey>);
    let mut selected = use_signal(|| None::<CardKey>);

    let unit_now = unit.unwrap_or_else(|| unit_local());
    let drawn = draw_links(&sources, &models, &outcomes, &links);
    let geometry = layout(
        [sources.len(), models.len(), outcomes.len()],
        &drawn,
        unit_now,
        height,
    );
    let total = run_total(&drawn);
    let total_value = total.of(unit_now);
    let (headline_text, sub_text) = headline(unit_now, total);
    let badge = change_badge(total_value, previous.and_then(|p| p.for_unit(unit_now)));
    let open_key = selected();
    let lit_key = hovered().or(focused()).or(open_key);
    let (lit_bands, lit_cards) = match lit_key {
        Some(key) => lit_path(key, &geometry.bands),
        None => (Vec::new(), Vec::new()),
    };
    let dimmed = lit_key.is_some();
    let empty = sources.is_empty() && models.is_empty() && outcomes.is_empty();
    let class = class_list("kit-sfd", &class_name);
    let state = if streaming { "streaming" } else { "done" };
    let clip_id = format!("{base}-clip");
    let sheen_id = format!("{base}-sheen");
    let clip_ref = format!("url(#{clip_id})");
    let body_style = format!("height: {:.1}px", geometry.body_height);
    let body_h = format!("{:.1}", geometry.body_height);
    let view_box = format!("0 0 100 {body_h}");
    let marks: Vec<(String, String, String)> = geometry
        .bands
        .iter()
        .enumerate()
        .map(|(i, band)| {
            (
                format!("{:.2}", band.mark.0),
                format!("{:.1}", band.mark.1),
                format!("{:.2}s", (i % 7) as f64 * 0.23),
            )
        })
        .collect();
    let bands_view: Vec<(String, &'static str, bool)> = geometry
        .bands
        .iter()
        .enumerate()
        .map(|(i, band)| {
            (
                band.d.clone(),
                band_tone(band, &models),
                lit_bands.get(i).copied().unwrap_or(true),
            )
        })
        .collect();
    let navigable = Rc::new(geometry.clone());
    let panel_detail =
        open_key.map(|key| detail(key, &drawn, &sources, &models, &outcomes, unit_now, total));
    let panel_title = open_key
        .map(|key| label_of(key, &sources, &models, &outcomes))
        .unwrap_or_default();
    let anchor = open_key.map(|key| card_id(&base, key)).unwrap_or_default();
    let side = panel_side(open_key);
    let options = vec![
        SegmentOption {
            value: "tokens".to_string(),
            label: Some(rsx! { "Tokens" }),
            aria_label: Some("Tokens".to_string()),
            ..Default::default()
        },
        SegmentOption {
            value: "cost".to_string(),
            label: Some(rsx! { "Cost in dollars" }),
            aria_label: Some("Cost in dollars".to_string()),
            ..Default::default()
        },
    ];

    let mut source_cards: Vec<Element> = Vec::new();
    for (index, source) in sources.iter().enumerate() {
        let key = CardKey {
            column: Column::Source,
            index,
        };
        let Some(card) = geometry.cards.iter().find(|c| c.key == key).cloned() else {
            continue;
        };
        let amount = flow_amount(key, &drawn);
        let ratio = share(amount.of(unit_now), total_value);
        let routes = routes_for(key, &drawn, &sources, &models, &outcomes, unit_now);
        let aria = card_name(&source.label, amount, ratio, None, &routes);
        let id = card_id(&base, key);
        let style = format!(
            "left: {}%; top: {:.1}px; height: {:.1}px",
            Column::Source.left(),
            card.top,
            card.height
        );
        let open = open_key == Some(key);
        let dim = dimmed && !lit_cards.contains(&key);
        let label = source.label.clone();
        let kind = source.kind.label();
        let glyph = source.kind.glyph();
        let figure_text = figure(unit_now, amount);
        let share_text = share_label(ratio);
        let bar = format!("width: {:.1}%", (ratio * 100.0).clamp(0.0, 100.0));
        let tone = tone_key(source.color);
        let avatar = source.avatar.clone();
        let file = source.file.clone();
        let tiles: Vec<(String, Option<String>)> = source
            .apps
            .iter()
            .take(TILES)
            .map(|app| (tile_text(app), app.icon.clone()))
            .collect();
        let more = source
            .total
            .unwrap_or(source.apps.len())
            .saturating_sub(tiles.len());
        let overflow = card.overflow;
        let base_for = base.clone();
        let nav = Rc::clone(&navigable);
        source_cards.push(rsx! {
            button {
                r#type: "button",
                id: "{id}",
                class: "kit-sfd__card kit-sfd__card--source",
                style: "{style}",
                title: "{label}",
                "aria-label": "{aria}",
                "aria-haspopup": "dialog",
                "aria-expanded": if open { "true" } else { "false" },
                "data-kind": "{kind}",
                "data-tone": "{tone}",
                "data-open": open.then_some("true"),
                "data-dim": dim.then_some("true"),
                "data-overflow": overflow.then_some("true"),
                onclick: move |_| selected.set(if selected() == Some(key) { None } else { Some(key) }),
                onkeydown: move |event: KeyboardEvent| move_focus(&event, key, &nav, &base_for),
                onfocus: move |_| focused.set(Some(key)),
                onblur: move |_| focused.set(None),
                onmouseenter: move |_| hovered.set(Some(key)),
                onmouseleave: move |_| hovered.set(None),
                span { class: "kit-sfd__icon", "aria-hidden": "true",
                    if let Some(src) = avatar {
                        img { class: "kit-sfd__avatar", src: "{src}", alt: "" }
                    } else {
                        "{glyph}"
                    }
                }
                span { class: "kit-sfd__ident",
                    span { class: "kit-sfd__name", "{label}" }
                    span { class: "kit-sfd__meta",
                        "{kind}"
                        if let Some(ext) = file {
                            span { class: "kit-sfd__ext", " · {ext}" }
                        }
                    }
                }
                span { class: "kit-sfd__figure", "{figure_text}" }
                span { class: "kit-sfd__share", "{share_text} of all" }
                span { class: "kit-sfd__bar", "aria-hidden": "true",
                    span { style: "{bar}" }
                }
                if !tiles.is_empty() {
                    span { class: "kit-sfd__apps", "aria-hidden": "true",
                        for (text, icon) in tiles {
                            span { class: "kit-sfd__tile",
                                if let Some(src) = icon {
                                    img { class: "kit-sfd__tile-img", src: "{src}", alt: "" }
                                } else {
                                    "{text}"
                                }
                            }
                        }
                        if more > 0 {
                            span { class: "kit-sfd__more", "+{more}" }
                        }
                    }
                }
            }
        });
    }

    let mut model_cards: Vec<Element> = Vec::new();
    for (index, model) in models.iter().enumerate() {
        let key = CardKey {
            column: Column::Model,
            index,
        };
        let Some(card) = geometry.cards.iter().find(|c| c.key == key).cloned() else {
            continue;
        };
        let amount = flow_amount(key, &drawn);
        let ratio = share(amount.of(unit_now), total_value);
        let routes = routes_for(key, &drawn, &sources, &models, &outcomes, unit_now);
        let aria = card_name(&model.label, amount, ratio, model.price, &routes);
        let id = card_id(&base, key);
        let style = format!(
            "left: {}%; top: {:.1}px; height: {:.1}px",
            Column::Model.left(),
            card.top,
            card.height
        );
        let open = open_key == Some(key);
        let dim = dimmed && !lit_cards.contains(&key);
        let label = model.label.clone();
        let initial: String = label.chars().take(1).collect::<String>().to_uppercase();
        let logo = model.logo.clone();
        let price_text = model
            .price
            .map(|p| format!("{} per 1K", price_per_thousand(p)))
            .unwrap_or_default();
        let figure_text = figure(unit_now, amount);
        let share_text = share_label(ratio);
        let tone = tone_key(model.color);
        let overflow = card.overflow;
        let base_for = base.clone();
        let nav = Rc::clone(&navigable);
        model_cards.push(rsx! {
            button {
                r#type: "button",
                id: "{id}",
                class: "kit-sfd__card kit-sfd__card--model",
                style: "{style}",
                title: "{label}",
                "aria-label": "{aria}",
                "aria-haspopup": "dialog",
                "aria-expanded": if open { "true" } else { "false" },
                "data-tone": "{tone}",
                "data-open": open.then_some("true"),
                "data-dim": dim.then_some("true"),
                "data-overflow": overflow.then_some("true"),
                onclick: move |_| selected.set(if selected() == Some(key) { None } else { Some(key) }),
                onkeydown: move |event: KeyboardEvent| move_focus(&event, key, &nav, &base_for),
                onfocus: move |_| focused.set(Some(key)),
                onblur: move |_| focused.set(None),
                onmouseenter: move |_| hovered.set(Some(key)),
                onmouseleave: move |_| hovered.set(None),
                span { class: "kit-sfd__logo", "aria-hidden": "true",
                    if let Some(src) = logo {
                        img { class: "kit-sfd__logo-img", src: "{src}", alt: "" }
                    } else {
                        "{initial}"
                    }
                }
                span { class: "kit-sfd__ident",
                    span { class: "kit-sfd__name", "{label}" }
                    span { class: "kit-sfd__meta kit-sfd__extra", "{price_text}" }
                }
                span { class: "kit-sfd__figure", "{figure_text}" }
                span { class: "kit-sfd__share kit-sfd__extra", "{share_text} of all" }
            }
        });
    }

    let mut outcome_cards: Vec<Element> = Vec::new();
    for (index, outcome) in outcomes.iter().enumerate() {
        let key = CardKey {
            column: Column::Outcome,
            index,
        };
        let Some(card) = geometry.cards.iter().find(|c| c.key == key).cloned() else {
            continue;
        };
        let amount = flow_amount(key, &drawn);
        let ratio = share(amount.of(unit_now), total_value);
        let routes = routes_for(key, &drawn, &sources, &models, &outcomes, unit_now);
        let aria = card_name(&outcome.label, amount, ratio, None, &routes);
        let id = card_id(&base, key);
        let style = format!(
            "left: {}%; top: {:.1}px; height: {:.1}px",
            Column::Outcome.left(),
            card.top,
            card.height
        );
        let open = open_key == Some(key);
        let dim = dimmed && !lit_cards.contains(&key);
        let label = outcome.label.clone();
        let mark = outcome.tone.map_or("•", |t| t.mark());
        let outcome_name = outcome.tone.map_or("neutral", |t| t.name());
        let figure_text = figure(unit_now, amount);
        let share_text = share_label(ratio);
        let tone = tone_key(outcome.color);
        let overflow = card.overflow;
        let base_for = base.clone();
        let nav = Rc::clone(&navigable);
        outcome_cards.push(rsx! {
            button {
                r#type: "button",
                id: "{id}",
                class: "kit-sfd__card kit-sfd__card--outcome",
                style: "{style}",
                title: "{label}",
                "aria-label": "{aria}",
                "aria-haspopup": "dialog",
                "aria-expanded": if open { "true" } else { "false" },
                "data-outcome": "{outcome_name}",
                "data-tone": "{tone}",
                "data-open": open.then_some("true"),
                "data-dim": dim.then_some("true"),
                "data-overflow": overflow.then_some("true"),
                onclick: move |_| selected.set(if selected() == Some(key) { None } else { Some(key) }),
                onkeydown: move |event: KeyboardEvent| move_focus(&event, key, &nav, &base_for),
                onfocus: move |_| focused.set(Some(key)),
                onblur: move |_| focused.set(None),
                onmouseenter: move |_| hovered.set(Some(key)),
                onmouseleave: move |_| hovered.set(None),
                span { class: "kit-sfd__icon kit-sfd__mark-glyph", "aria-hidden": "true", "{mark}" }
                span { class: "kit-sfd__ident",
                    span { class: "kit-sfd__name", "{label}" }
                    span { class: "kit-sfd__meta kit-sfd__extra", "{outcome_name}" }
                }
                span { class: "kit-sfd__figure", "{figure_text}" }
                span { class: "kit-sfd__share kit-sfd__extra", "{share_text} of all" }
            }
        });
    }

    let panel_body: Element = match panel_detail {
        Some(detail) => rsx! {
            dl { class: "kit-sfd__facts",
                for (term, value) in detail.facts {
                    dt { "{term}" }
                    dd { "{value}" }
                }
            }
            for (heading, rows) in detail.sections {
                section { class: "kit-sfd__section",
                    h4 { class: "kit-sfd__section-title", "{heading}" }
                    ul { class: "kit-sfd__list",
                        for (name, text) in rows {
                            li { "{name}: {text}" }
                        }
                    }
                }
            }
        },
        None => rsx! {},
    };

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class: "{class}",
            "aria-label": "{title}",
            "data-state": state,
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape {
                    selected.set(None);
                }
            },
            header { class: "kit-sfd__head",
                div { class: "kit-sfd__titles",
                    h3 { class: "kit-sfd__title", "{title}" }
                    div { class: "kit-sfd__figures",
                        span {
                            class: "kit-sfd__headline",
                            role: "status",
                            "aria-live": if streaming { "off" } else { "polite" },
                            "{headline_text}"
                        }
                        span { class: "kit-sfd__sub", "{sub_text}" }
                        if let Some((tone, text)) = badge.clone() {
                            span {
                                class: "kit-sfd__change",
                                "data-tone": change_tone_name(tone),
                                "{text}"
                            }
                        }
                    }
                }
                SegmentedControl {
                    options: options,
                    value: Some(unit_now.key().to_string()),
                    kind: SegmentKind::Radio,
                    aria_label: "Spend unit",
                    on_change: move |value: String| {
                        let next = SpendUnit::from_key(&value);
                        if unit.is_none() {
                            unit_local.set(next);
                        }
                        if let Some(handler) = on_unit_change {
                            handler.call(next);
                        }
                    },
                }
            }
            if empty {
                p { class: "kit-sfd__empty", "No spend recorded yet" }
            } else {
                div {
                    class: "kit-sfd__body",
                    style: "{body_style}",
                    "data-streaming": streaming.then_some("true"),
                    "data-focus": dimmed.then_some("true"),
                    h4 { class: "kit-sr", "Sources" }
                    h4 { class: "kit-sr", "Models" }
                    h4 { class: "kit-sr", "Outcomes" }
                    svg {
                        class: "kit-sfd__bands",
                        view_box: "{view_box}",
                        preserve_aspect_ratio: "none",
                        "aria-hidden": "true",
                        "focusable": "false",
                        defs {
                            clipPath { id: "{clip_id}",
                                for (d, _, _) in bands_view.iter() {
                                    path { d: "{d}" }
                                }
                            }
                            linearGradient { id: "{sheen_id}", x1: "0", x2: "1", y1: "0", y2: "0",
                                stop { class: "kit-sfd__stop", offset: "0" }
                                stop { class: "kit-sfd__stop kit-sfd__stop--peak", offset: "0.5" }
                                stop { class: "kit-sfd__stop", offset: "1" }
                            }
                        }
                        for (d, tone, lit) in bands_view {
                            path {
                                class: "kit-sfd__band",
                                d: "{d}",
                                "data-tone": "{tone}",
                                "data-lit": if lit { "true" } else { "false" },
                            }
                        }
                        if streaming {
                            g { "clip-path": "{clip_ref}",
                                rect {
                                    class: "kit-sfd__sheen",
                                    x: "0",
                                    y: "0",
                                    width: "30",
                                    height: "{body_h}",
                                    fill: "url(#{sheen_id})",
                                }
                            }
                        }
                        for (x, y, delay) in marks {
                            rect {
                                class: "kit-sfd__mark",
                                x: "{x}",
                                y: "{y}",
                                width: "0.6",
                                height: "3",
                                style: "animation-delay: {delay}",
                            }
                        }
                    }
                    {source_cards.into_iter()}
                    {model_cards.into_iter()}
                    {outcome_cards.into_iter()}
                }
            }
            Popover {
                open: open_key.is_some(),
                onclose: move |_| selected.set(None),
                side: side,
                anchor_id: anchor,
                unstyled: true,
                class: "kit-sfd__panel".to_string(),
                width: "17rem",
                title: Some(rsx! { "{panel_title}" }),
                {panel_body}
            }
        }
    }
}
