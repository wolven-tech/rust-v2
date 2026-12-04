//! Context folding meter: how full an agent's context window is, as one bar of slices sized by
//! tokens and the same entries as a list. Folding replaces chosen entries with one summary row
//! and the bar shrinks to match.
//!
//! Design choice: the list is one tab stop with roving focus. Up and Down move the active row and
//! focus it, Home and End go to the first and newest entry, and Tab leaves for the compact action.
//! Design choice: a summary takes the place of the first entry it folds. The folded entries leave
//! the bar, the list and the total, so the host keeps them in `items` and the summary card can
//! size them.
//! Design choice: a row with sources or a summary opens its card on hover, on arrow-key focus, or
//! pinned by click, Enter or Space. A pinned card closes on Escape or a press outside, through the
//! rv2-affect popover, whose focus-out rule also closes it when focus leaves the row.
//! Design choice: the auto-compaction point is always in the figures row. At or above
//! `auto_fold_share` the percentage and that line take the warning tone and say compaction is
//! automatic, so the state does not rest on colour.
//! Design choice: the compact action sits in its own row under the legend, after every other
//! control.
//! Design choice: the narrow layout keys off the viewport width, not a container query, because a
//! container with layout containment would also trap the popover cards.
//! Not implemented: the per-frame tween of the figures during a fold; the figures jump to their
//! final values. Folded rows do not slide out before the summary arrives; the summary fades in.
//! Browser checks: the fold and compacting motion in both themes, card placement at the bottom
//! edge of the list, Tab and arrow order, the list scroll at phone width, and the fold
//! announcement in a screen reader.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use rv2_affect::popover::Popover;

use crate::components::series_trend_chart::{non_negative, share, share_label};
use crate::internal::{KIT_CSS, class_list, focus_id, next_id};

const CSS: Asset = asset!("/assets/context-folding-meter.css");

/// Source marks drawn on a row before the "+N" count.
const SOURCE_MARKS: usize = 3;

/// What an entry is. The declaration order is the legend order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ItemKind {
    System,
    Tools,
    User,
    Assistant,
    Tool,
    File,
    Summary,
}

impl ItemKind {
    /// Name shown in the legend, on rows and in announcements.
    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Tools => "Tools",
            Self::User => "User",
            Self::Assistant => "Assistant",
            Self::Tool => "Tool",
            Self::File => "File",
            Self::Summary => "Summary",
        }
    }

    /// The `data-kind` value that CSS colours by.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Tools => "tools",
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::Tool => "tool",
            Self::File => "file",
            Self::Summary => "summary",
        }
    }
}

/// A tool or service an entry brings in. `glyph` is any node and wins over `mark`, a
/// single-colour logo; without either, a neutral initial is shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    pub name: String,
    pub mark: Option<Element>,
    pub glyph: Option<Element>,
}

/// One entry in the window. Lists the spec calls optional default to empty.
#[derive(Clone, Debug, PartialEq)]
pub struct ContextItem {
    /// Stable across updates; a summary refers to entries by this id.
    pub id: String,
    pub kind: ItemKind,
    pub label: String,
    pub tokens: f64,
    /// For a summary: the ids of the entries it replaces.
    pub folds: Vec<String>,
    /// For a summary: the size of the folded entries before folding.
    pub tokens_before: Option<f64>,
    /// For a summary: the number of entries it holds. Defaults to `folds.len()`.
    pub folded_count: Option<usize>,
    pub sources: Vec<Source>,
    /// Total sources when it exceeds the ones drawn. Drives the "+N" count.
    pub sources_total: Option<usize>,
}

impl ContextItem {
    /// An entry with no folds and no sources.
    pub fn new(id: &str, kind: ItemKind, label: &str, tokens: f64) -> Self {
        Self {
            id: id.into(),
            kind,
            label: label.into(),
            tokens,
            folds: Vec::new(),
            tokens_before: None,
            folded_count: None,
            sources: Vec::new(),
            sources_total: None,
        }
    }
}

/// Token figure from the default formatter: `400`, `9.8K`, `200K`.
pub fn default_token_text(tokens: f64) -> String {
    let tokens = non_negative(tokens);
    if tokens < 1_000.0 {
        return format!("{tokens:.0}");
    }
    let thousands = format!("{:.1}", tokens / 1_000.0);
    format!(
        "{}K",
        thousands.strip_suffix(".0").unwrap_or(thousands.as_str())
    )
}

/// Whether a usage share has reached the auto-fold point.
pub fn over_auto_fold(used_share: f64, auto_fold_share: f64) -> bool {
    used_share >= auto_fold_share
}

/// Indices into `items` in display order. Entries a summary folds leave the display; the summary
/// takes the place of the first of them, or of its own position when none is present.
pub fn display_order(items: &[ContextItem]) -> Vec<usize> {
    let folded: BTreeSet<&str> = items
        .iter()
        .flat_map(|item| item.folds.iter().map(String::as_str))
        .collect();
    let mut keyed: Vec<((usize, u8), usize)> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        if item.kind == ItemKind::Summary {
            let anchor = items
                .iter()
                .position(|other| item.folds.contains(&other.id))
                .unwrap_or(index);
            keyed.push(((anchor, 0), index));
        } else if !folded.contains(item.id.as_str()) {
            keyed.push(((index, 1), index));
        }
    }
    keyed.sort();
    keyed.into_iter().map(|(_, index)| index).collect()
}

/// Entries a summary holds: `folded_count` when given, else the length of its `folds`.
pub fn folded_count(summary: &ContextItem) -> usize {
    summary.folded_count.unwrap_or(summary.folds.len())
}

/// Tokens of the entries a summary folds, counting only the ones present in `items`.
pub fn folded_tokens(summary: &ContextItem, items: &[ContextItem]) -> f64 {
    items
        .iter()
        .filter(|item| summary.folds.contains(&item.id))
        .map(|item| non_negative(item.tokens))
        .sum()
}

/// Size of the folded entries before folding: `tokens_before` when given, else the entries present.
pub fn size_before(summary: &ContextItem, items: &[ContextItem]) -> f64 {
    summary
        .tokens_before
        .map_or_else(|| folded_tokens(summary, items), non_negative)
}

/// The polite announcement for a fold, e.g. "Folded 4 entries, from 34.3K to 2.4K tokens".
pub fn fold_message(
    summary: &ContextItem,
    items: &[ContextItem],
    format: impl Fn(f64) -> String,
) -> String {
    format!(
        "Folded {} entries, from {} to {} tokens",
        folded_count(summary),
        format(size_before(summary, items)),
        format(non_negative(summary.tokens)),
    )
}

/// Source marks a row draws: up to `SOURCE_MARKS`.
pub fn mark_count(item: &ContextItem) -> usize {
    item.sources.len().min(SOURCE_MARKS)
}

/// Sources a row represents beyond the marks it draws; the "+N" count.
pub fn extra_source_count(item: &ContextItem) -> usize {
    item.sources_total
        .unwrap_or(item.sources.len())
        .saturating_sub(mark_count(item))
}

/// Sources a row represents that `sources` does not name.
pub fn unnamed_source_count(item: &ContextItem) -> usize {
    item.sources_total
        .unwrap_or(item.sources.len())
        .saturating_sub(item.sources.len())
}

/// Whether a row opens a card: it has sources, or it is a summary.
pub fn has_card(item: &ContextItem) -> bool {
    !item.sources.is_empty() || item.kind == ItemKind::Summary
}

/// Each slice's share of the window in percent. Slices are clipped in order, so the bar never
/// draws past the window. `window` must be positive.
pub fn slice_widths(tokens: &[f64], window: f64) -> Vec<f64> {
    let mut room = window;
    tokens
        .iter()
        .map(|tokens| {
            let width = non_negative(*tokens).min(room);
            room -= width;
            width / window * 100.0
        })
        .collect()
}

/// Accessible name of one list row: kind, label and tokens, and for a summary what it replaced.
pub fn row_label(item: &ContextItem, tokens: &str, before: Option<&str>) -> String {
    let mut label = format!("{}: {}, {tokens} tokens", item.kind.label(), item.label);
    if item.kind == ItemKind::Summary {
        label = format!("{label}, replaces {} entries", folded_count(item));
        if let Some(before) = before {
            label = format!("{label}, was {before} tokens");
        }
    }
    label
}

/// Kinds present in `items`, in legend order.
pub fn kinds_present(items: &[ContextItem]) -> Vec<ItemKind> {
    let mut kinds: Vec<ItemKind> = items.iter().map(|item| item.kind).collect();
    kinds.sort();
    kinds.dedup();
    kinds
}

/// What a row's card lists.
#[derive(Clone)]
struct CardView {
    title: &'static str,
    sources: Vec<Source>,
    entries: Vec<(ItemKind, String, String)>,
    note: String,
    more: Option<String>,
}

fn source_card(item: &ContextItem, tokens: &str) -> CardView {
    let total = item.sources_total.unwrap_or(item.sources.len());
    let unnamed = unnamed_source_count(item);
    CardView {
        title: "Sources",
        sources: item.sources.clone(),
        entries: Vec::new(),
        note: format!("{tokens} tokens across {total} sources"),
        more: (unnamed > 0).then(|| format!("and {unnamed} more")),
    }
}

fn summary_card(
    item: &ContextItem,
    items: &[ContextItem],
    size: impl Fn(f64) -> String,
) -> CardView {
    let entries: Vec<(ItemKind, String, String)> = items
        .iter()
        .filter(|entry| item.folds.contains(&entry.id))
        .map(|entry| {
            (
                entry.kind,
                entry.label.clone(),
                size(non_negative(entry.tokens)),
            )
        })
        .collect();
    let missing = folded_count(item).saturating_sub(entries.len());
    CardView {
        title: "Folded entries",
        sources: Vec::new(),
        entries,
        note: format!(
            "{} before, {} now",
            size(size_before(item, items)),
            size(non_negative(item.tokens)),
        ),
        more: (missing > 0).then(|| format!("and {missing} not in this list")),
    }
}

/// One source mark: its glyph, else its logo, else the first letter of its name.
fn source_face(source: &Source) -> Element {
    let initial = source
        .name
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    let content = source.glyph.clone().or_else(|| source.mark.clone());
    rsx! {
        span { class: "kit-cfm__face", "aria-hidden": "true",
            if let Some(content) = content {
                {content}
            } else {
                {initial}
            }
        }
    }
}

/// The kind icon: one outline glyph per kind, drawn in the kind's tone.
fn kind_icon(kind: ItemKind) -> Element {
    let d = match kind {
        ItemKind::System => "M3 3h10v10H3z M5.5 6.5h5 M5.5 9.5h3",
        ItemKind::Tools => "M10.5 2.5a3 3 0 0 0-3.8 3.8L2.5 12l1.5 1.5 5.7-4.2a3 3 0 0 0 3.8-3.8",
        ItemKind::User => {
            "M8 8a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5zM3 14c0-2.8 2.2-4.5 5-4.5s5 1.7 5 4.5"
        }
        ItemKind::Assistant => "M8 2l1.4 3.6L13 7l-3.6 1.4L8 12 6.6 8.4 3 7l3.6-1.4z",
        ItemKind::Tool => "M7 2.5a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9zM10.5 10.5l3.5 3.5",
        ItemKind::File => "M4 1.5h5l3.5 3.5v9.5H4z M9 1.5V5h3.5",
        ItemKind::Summary => "M2 4.5l6-3 6 3-6 3zM2 8l6 3 6-3M2 11.5l6 3 6-3",
    };
    rsx! {
        svg { class: "kit-cfm__icon", view_box: "0 0 16 16", "aria-hidden": "true",
            path { d: d, fill: "none", stroke: "currentColor", "stroke-width": "1.5", "stroke-linecap": "round", "stroke-linejoin": "round" }
        }
    }
}

/// Pins or unpins the card of `id`.
fn toggle_pin(mut pinned: Signal<Option<String>>, id: &str) {
    let next = if pinned().as_deref() == Some(id) {
        None
    } else {
        Some(id.to_string())
    };
    pinned.set(next);
}

/// One list row, computed before the markup so the markup only reads values.
struct RowView {
    id: String,
    dom: String,
    tab: &'static str,
    kind: ItemKind,
    label: String,
    aria: String,
    tokens: String,
    before: Option<String>,
    folded: Option<String>,
    marks: Vec<Source>,
    extra: Option<String>,
    compacting: bool,
    lit: bool,
    expanded: Option<&'static str>,
    open: bool,
    carded: bool,
    card: Option<CardView>,
}

/// A context window as one bar of slices and a list of the same entries, with folding.
#[component]
pub fn ContextFoldingMeter(
    items: Vec<ContextItem>,
    window_size: f64,
    #[props(default = 0.8)] auto_fold_share: f64,
    /// Ids being compacted right now. Controlled by the host.
    #[props(default)]
    compacting_ids: Vec<String>,
    #[props(default = "Context".to_string(), into)] title: String,
    /// Small tag beside the title, for example the model name. Empty for none.
    #[props(default, into)]
    model_tag: String,
    /// When given, the action row shows the compact action.
    #[props(default)]
    on_compact: Option<EventHandler<()>>,
    #[props(default = 7)] visible_rows: usize,
    /// Formats every token figure. The default writes `9.8K`, `200K`.
    #[props(default)]
    format_tokens: Option<Callback<f64, String>>,
    #[props(default, into)] root_class: String,
) -> Element {
    let base = use_hook(|| format!("kit-cfm-{}", next_id()));
    let mut pointer_lit = use_signal(|| None::<String>);
    let mut hovered = use_signal(|| None::<String>);
    let mut pinned = use_signal(|| None::<String>);
    let mut keyboard_card = use_signal(|| None::<String>);
    let mut cursor = use_signal(|| None::<String>);
    let mut announcement = use_signal(String::new);
    let mut seen_folds = use_signal(|| None::<BTreeSet<String>>);
    let mut seen_compacting = use_signal(|| None::<usize>);

    let text = move |tokens: f64| match format_tokens {
        Some(formatter) => formatter.call(tokens),
        None => default_token_text(tokens),
    };

    let window = non_negative(window_size).max(f64::EPSILON);
    let order = display_order(&items);
    let shown: Vec<&ContextItem> = order.iter().map(|&index| &items[index]).collect();
    let used: f64 = shown.iter().map(|item| non_negative(item.tokens)).sum();
    let ratio = share(used, window);
    let over = over_auto_fold(ratio, auto_fold_share);
    let level = if over { "warn" } else { "normal" };
    let percent = share_label(ratio);
    let used_text = text(used);
    let window_text = text(non_negative(window_size));
    let figure = format!("{used_text} of {window_text}");
    let value_text = format!("{figure} tokens");
    let left_text = text((window - used).max(0.0));
    let point_text = text(window * non_negative(auto_fold_share));
    let auto_text = if over {
        format!("Compacts automatically at {point_text}")
    } else {
        format!("Auto-compacts at {point_text}")
    };
    let fold_style = format!(
        "left:{:.3}%",
        (non_negative(auto_fold_share) * 100.0).min(100.0)
    );
    let compacting_count = compacting_ids.len();
    let compacting_status = format!("Compacting {compacting_count}");
    let empty = shown.is_empty();
    let class = class_list("kit-cfm", &root_class);
    let title_text = title.clone();
    let rows_style = format!("--kit-cfm-rows:{}", visible_rows.max(1));

    let token_list: Vec<f64> = shown.iter().map(|item| item.tokens).collect();
    let widths = slice_widths(&token_list, window);
    let slices: Vec<(String, &'static str, String, bool)> = shown
        .iter()
        .zip(widths.iter())
        .filter(|(item, _)| item.tokens > 0.0)
        .map(|(item, width)| {
            (
                item.id.clone(),
                item.kind.as_str(),
                format!("{width:.3}"),
                compacting_ids.contains(&item.id),
            )
        })
        .collect();

    let lit_now = pointer_lit().or_else(|| cursor());
    let pinned_now = pinned();
    let hovered_now = hovered();
    let keyboard_now = keyboard_card();
    let active = cursor()
        .filter(|id| shown.iter().any(|item| item.id == *id))
        .or_else(|| shown.first().map(|item| item.id.clone()));
    let caption = pointer_lit().and_then(|id| {
        shown
            .iter()
            .find(|item| item.id == id)
            .map(|item| format!("{} · {}", item.label, text(non_negative(item.tokens))))
    });

    let rows: Vec<RowView> = shown
        .iter()
        .enumerate()
        .map(|(pos, item)| {
            let id = item.id.clone();
            let is_summary = item.kind == ItemKind::Summary;
            let is_open = |slot: &Option<String>| slot.as_deref() == Some(id.as_str());
            let carded = has_card(item);
            let tokens = text(non_negative(item.tokens));
            let before = if is_summary {
                item.tokens_before.map(|b| text(non_negative(b)))
            } else {
                None
            };
            let folded = is_summary.then(|| format!("{} folded", folded_count(item)));
            let compacting = compacting_ids.contains(&id);
            let open =
                carded && (is_open(&pinned_now) || is_open(&hovered_now) || is_open(&keyboard_now));
            let card = if !carded {
                None
            } else if is_summary {
                Some(summary_card(item, &items, text))
            } else {
                Some(source_card(item, &tokens))
            };
            let extra = match extra_source_count(item) {
                0 => None,
                n => Some(format!("+{n}")),
            };
            let mut aria = row_label(item, &tokens, before.as_deref());
            if compacting {
                aria = format!("{aria}, compacting");
            }
            RowView {
                dom: format!("{base}-row-{pos}"),
                tab: if active.as_deref() == Some(id.as_str()) {
                    "0"
                } else {
                    "-1"
                },
                kind: item.kind,
                label: item.label.clone(),
                aria,
                tokens,
                before,
                folded,
                marks: item.sources.iter().take(SOURCE_MARKS).cloned().collect(),
                extra,
                compacting,
                lit: lit_now.as_deref() == Some(id.as_str()),
                expanded: carded.then_some(if open { "true" } else { "false" }),
                open,
                carded,
                card,
                id,
            }
        })
        .collect();

    let nav: Vec<(String, String, bool)> = rows
        .iter()
        .map(|row| (row.id.clone(), row.dom.clone(), row.carded))
        .collect();

    let kinds = kinds_present(&items);

    // Summaries are announced once, when they first appear. The first run only records them.
    let notes: Vec<(String, String)> = items
        .iter()
        .filter(|item| item.kind == ItemKind::Summary)
        .map(|item| (item.id.clone(), fold_message(item, &items, text)))
        .collect();
    use_effect(use_reactive((&notes,), move |(notes,)| {
        let known = seen_folds();
        let ids: BTreeSet<String> = notes.iter().map(|(id, _)| id.clone()).collect();
        if let Some(known) = known {
            if let Some((_, message)) = notes.iter().find(|(id, _)| !known.contains(id)) {
                announcement.set(message.clone());
            }
        }
        seen_folds.set(Some(ids));
    }));

    use_effect(use_reactive((&compacting_count,), move |(count,)| {
        if let Some(previous) = seen_compacting() {
            if previous == 0 && count > 0 {
                announcement.set(format!("Compacting {count} entries"));
            } else if previous > 0 && count == 0 {
                announcement.set("Compacting finished".to_string());
            }
        }
        seen_compacting.set(Some(count));
    }));

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class: class,
            "aria-label": title_text.clone(),
            "data-level": level,
            "data-empty": empty.then_some("true"),
            header { class: "kit-cfm__head",
                h3 { class: "kit-cfm__title", {title_text.clone()} }
                if !model_tag.is_empty() {
                    span { class: "kit-cfm__model", {model_tag.clone()} }
                }
                div { class: "kit-cfm__status",
                    if compacting_count > 0 {
                        span { class: "kit-cfm__compacting", {compacting_status} }
                    }
                    span { class: "kit-cfm__pct", "data-level": level, {percent} }
                }
            }
            div {
                class: "kit-cfm__meter",
                role: "meter",
                "aria-label": "Context window",
                "aria-valuemin": "0",
                "aria-valuemax": format!("{window:.0}"),
                "aria-valuenow": format!("{used:.0}"),
                "aria-valuetext": value_text.clone(),
                for (id, kind, width, in_progress) in slices {
                    span {
                        key: "{id}",
                        class: "kit-cfm__slice",
                        "data-kind": kind,
                        "data-lit": (lit_now.as_deref() == Some(id.as_str())).then_some("true"),
                        "data-compacting": in_progress.then_some("true"),
                        style: "width:{width}%",
                        onmouseenter: {
                            let id = id.clone();
                            move |_| pointer_lit.set(Some(id.clone()))
                        },
                        onmouseleave: move |_| pointer_lit.set(None),
                    }
                }
                span { class: "kit-cfm__fold-mark", "aria-hidden": "true", style: fold_style }
            }
            p { class: "kit-cfm__caption", "aria-hidden": "true", {caption.unwrap_or_default()} }
            div { class: "kit-cfm__figures",
                p { class: "kit-cfm__used", span { class: "kit-cfm__figure", {figure} } }
                p { class: "kit-cfm__left", "data-level": level,
                    span { {format!("{left_text} left")} }
                    span { class: "kit-cfm__auto", "data-level": level, {auto_text} }
                }
            }
            div { class: "kit-cfm__scroll", style: rows_style,
                ul { class: "kit-cfm__list", role: "list", "aria-label": "Context entries",
                    onkeydown: move |event: KeyboardEvent| {
                        let count = nav.len();
                        if count == 0 {
                            return;
                        }
                        let current = cursor().and_then(|c| nav.iter().position(|(id, _, _)| *id == c));
                        let key = event.key();
                        if matches!(key, Key::Enter) || matches!(&key, Key::Character(c) if c.as_str() == " ") {
                            event.prevent_default();
                            if let Some(index) = current {
                                if nav[index].2 {
                                    toggle_pin(pinned, &nav[index].0);
                                }
                            }
                            return;
                        }
                        let target = match key {
                            Key::ArrowDown => Some(current.map_or(0, |index| (index + 1).min(count - 1))),
                            Key::ArrowUp => Some(current.map_or(count - 1, |index| index.saturating_sub(1))),
                            Key::Home => Some(0),
                            Key::End => Some(count - 1),
                            _ => None,
                        };
                        if let Some(index) = target {
                            event.prevent_default();
                            let (id, dom, carded) = nav[index].clone();
                            cursor.set(Some(id.clone()));
                            keyboard_card.set(carded.then_some(id));
                            focus_id(&dom);
                        }
                    },
                    for RowView {
                        id, dom, tab, kind, label, aria, tokens, before, folded, marks, extra,
                        compacting, lit, expanded, open, carded, card,
                    } in rows
                    {
                        li {
                            key: "{id}",
                            class: "kit-cfm__item",
                            "data-kind": kind.as_str(),
                            "data-lit": lit.then_some("true"),
                            "data-compacting": compacting.then_some("true"),
                            onmouseenter: {
                                let id = id.clone();
                                move |_| {
                                    hovered.set(Some(id.clone()));
                                    pointer_lit.set(Some(id.clone()));
                                }
                            },
                            onmouseleave: move |_| {
                                hovered.set(None);
                                pointer_lit.set(None);
                            },
                            div {
                                id: "{dom}",
                                class: "kit-cfm__row",
                                role: "button",
                                tabindex: tab,
                                "aria-label": aria,
                                "aria-expanded": expanded,
                                onfocus: {
                                    let id = id.clone();
                                    move |_| cursor.set(Some(id.clone()))
                                },
                                onclick: {
                                    let id = id.clone();
                                    move |_| {
                                        cursor.set(Some(id.clone()));
                                        if carded {
                                            toggle_pin(pinned, &id);
                                        }
                                    }
                                },
                                {kind_icon(kind)}
                                span { class: "kit-cfm__name", {label} }
                                if let Some(folded) = folded {
                                    span { class: "kit-cfm__folded", {folded} }
                                }
                                if compacting {
                                    span { class: "kit-cfm__tag", "Compacting" }
                                }
                                if !marks.is_empty() {
                                    span { class: "kit-cfm__marks", "aria-hidden": "true",
                                        for source in marks {
                                            {source_face(&source)}
                                        }
                                    }
                                }
                                if let Some(extra) = extra {
                                    span { class: "kit-cfm__more", "aria-hidden": "true", {extra} }
                                }
                                if let Some(before) = before {
                                    s { class: "kit-cfm__before", {before} }
                                }
                                span { class: "kit-cfm__tokens", {tokens} }
                            }
                            if let Some(card) = card {
                                Popover {
                                    open: open,
                                    onclose: move |_| {
                                        pinned.set(None);
                                        keyboard_card.set(None);
                                        hovered.set(None);
                                    },
                                    class: "kit-cfm__card".to_string(),
                                    focus_on_open: false,
                                    title: rsx! { {card.title} },
                                    if !card.sources.is_empty() {
                                        ul { class: "kit-cfm__cards",
                                            for source in card.sources.clone() {
                                                li { class: "kit-cfm__card-item",
                                                    {source_face(&source)}
                                                    span { class: "kit-cfm__card-name", {source.name.clone()} }
                                                }
                                            }
                                        }
                                    }
                                    if !card.entries.is_empty() {
                                        ul { class: "kit-cfm__cards kit-cfm__cards--list",
                                            for (entry_kind, name, size) in card.entries.clone() {
                                                li { class: "kit-cfm__card-item", "data-kind": entry_kind.as_str(),
                                                    {kind_icon(entry_kind)}
                                                    span { class: "kit-cfm__card-name", {name} }
                                                    span { class: "kit-cfm__card-size", {size} }
                                                }
                                            }
                                        }
                                    }
                                    if let Some(more) = card.more.clone() {
                                        p { class: "kit-cfm__card-more", {more} }
                                    }
                                    p { class: "kit-cfm__card-foot", {card.note.clone()} }
                                }
                            }
                        }
                    }
                }
                if empty {
                    p { class: "kit-cfm__empty", "No entries in the window yet" }
                }
            }
            p { class: "kit-sr", role: "status", "aria-live": "polite", {announcement()} }
            ul { class: "kit-cfm__legend", "aria-label": "Entry kinds",
                for kind in kinds {
                    li { class: "kit-cfm__legend-item", "data-kind": kind.as_str(),
                        span { class: "kit-cfm__swatch", "aria-hidden": "true" }
                        {kind.label()}
                    }
                }
            }
            if let Some(on_compact) = on_compact {
                div { class: "kit-cfm__actions",
                    button {
                        r#type: "button",
                        class: "kit-cfm__compact",
                        "aria-busy": (compacting_count > 0).then_some("true"),
                        onclick: move |_| on_compact.call(()),
                        "Compact now"
                    }
                }
            }
        }
    }
}
