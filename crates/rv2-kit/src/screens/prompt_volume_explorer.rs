//! Prompt volume explorer: a research screen for the questions people put to AI assistants.
//!
//! A calm gradient hero holds one prompt field. Completions come from `prompts`, each with its monthly volume and
//! movement; `on_analyse` measures what was typed. Below the hero, popular and trending keywords for the same brand.
//!
//! Design choice: the field is a combobox. Its relevant searches have two groups, Prompts (from `prompts`) and Page
//! (from the keyword lists). The spec's Left and Right rule names two groups and gives data for only one of them.
//! Design choice: without `on_analyse` the analysis uses deterministic sample numbers, so the screen works on its own.
//! Design choice: the analysis mode is `url` when every line reads as a web address, otherwise `keyword`. The spec
//! names no control for the mode.
//! Design choice: choosing a keyword fills the field and analyses it at once.
//! Design choice: the sidebar is drawn only with `show_sidebar`, so the component is the main column when a page
//! frame supplies the rest.
//! Not implemented: the onboarding progress footer of the sidebar. The spec gives no data for it.
//!
//! Browser checks: type a phrase, then Down, Enter and Escape; turn Bulk analysis on, type three lines and press
//! Cmd or Ctrl with Enter; move Rising to Falling with the arrow keys; set reduced motion and confirm the hero light
//! holds still and the panel does not slide; load at 390px and confirm no horizontal scroll and no zoom on focus; check
//! a long keyword ends in an ellipsis and shows in full on hover and focus; repeat both checks in dark theme.

use std::future::Future;
use std::pin::Pin;

use dioxus::prelude::*;
use rv2_affect::segmented_control::{
    SegmentKind, SegmentOption, SegmentSize, SegmentVariant, SegmentedControl,
};
use rv2_affect::switch::{Switch, SwitchSize};

use crate::internal::*;

const CSS: Asset = asset!("/assets/prompt-volume-explorer.css");

/// Sidebar entries, in order. The second is active until the person picks another.
pub const NAV_ITEMS: [&str; 5] = ["Home", "Prompts", "Pages", "Reports", "Settings"];

/// Most relevant searches listed at once.
pub const MAX_SUGGESTIONS: usize = 8;

/// Compact-number units, smallest first.
const UNITS: [(f64, &str); 3] = [(1e3, "k"), (1e6, "M"), (1e9, "B")];

/// One row of a list: a prompt, a popular keyword or a trending keyword.
#[derive(Clone, Debug, PartialEq)]
pub struct VolumeRow {
    pub id: String,
    pub text: String,
    /// Monthly asks.
    pub volume: f64,
    /// Percent movement since last month, signed.
    pub change: f64,
    /// Twelve monthly values for the sparkline; empty when unknown.
    pub trend: Vec<f64>,
}

/// One row of the analysis table.
#[derive(Clone, Debug, PartialEq)]
pub struct AnalysisResult {
    pub text: String,
    pub volume: f64,
    pub change: f64,
    pub trend: Vec<f64>,
    /// How often answers mention the brand, 0 to 1.
    pub share: f64,
}

/// What the analysis was run on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnalyseMode {
    #[default]
    Keyword,
    Url,
}

impl AnalyseMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Keyword => "Keyword analysis",
            Self::Url => "URL analysis",
        }
    }
}

pub type AnalyseFuture = Pin<Box<dyn Future<Output = Vec<AnalysisResult>>>>;

/// What `on_analyse` returns: the rows now, or a future that settles to them.
pub enum AnalyseReply {
    Ready(Vec<AnalysisResult>),
    Later(AnalyseFuture),
}

/// Direction of a change, or of a trend across twelve months.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Movement {
    Up,
    Down,
    Flat,
}

impl Movement {
    /// The printed word; a colour cue is never the only signal.
    pub fn word(self) -> &'static str {
        match self {
            Self::Up => "Up",
            Self::Down => "Down",
            Self::Flat => "Flat",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Flat => "flat",
        }
    }
}

/// The part of the field's relevant searches that is listed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SuggestGroup {
    #[default]
    Prompts,
    Page,
}

impl SuggestGroup {
    pub fn key(self) -> &'static str {
        match self {
            Self::Prompts => "prompts",
            Self::Page => "page",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Prompts => "Prompts",
            Self::Page => "Page",
        }
    }

    pub fn from_key(key: &str) -> Self {
        if key == "page" {
            Self::Page
        } else {
            Self::Prompts
        }
    }
}

/// Which trending set the right-hand list shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TrendView {
    #[default]
    Rising,
    Falling,
}

impl TrendView {
    pub fn key(self) -> &'static str {
        match self {
            Self::Rising => "rising",
            Self::Falling => "falling",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Rising => "Rising",
            Self::Falling => "Falling",
        }
    }

    pub fn from_key(key: &str) -> Self {
        if key == "falling" {
            Self::Falling
        } else {
            Self::Rising
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Analysis {
    mode: AnalyseMode,
    rows: Vec<AnalysisResult>,
}

/// Rounds to one decimal place.
pub fn round_tenth(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

/// `549.4k`, `1.2M`, `1.2B`; a whole number below one thousand. Rounding never shows `1000k`.
pub fn compact_volume(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_string();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    let magnitude = value.abs();
    if magnitude < 1_000.0 {
        return format!("{sign}{}", magnitude.round() as u64);
    }
    let mut index = 0;
    for (i, (scale, _)) in UNITS.iter().enumerate() {
        if magnitude >= *scale {
            index = i;
        }
    }
    let mut scaled = round_tenth(magnitude / UNITS[index].0);
    if scaled >= 1_000.0 && index + 1 < UNITS.len() {
        index += 1;
        scaled = round_tenth(magnitude / UNITS[index].0);
    }
    let digits = if scaled.fract() == 0.0 {
        format!("{scaled:.0}")
    } else {
        format!("{scaled:.1}")
    };
    format!("{sign}{digits}{}", UNITS[index].1)
}

/// Direction of a change. A change that rounds to zero at one decimal is flat.
pub fn movement(change: f64) -> Movement {
    let rounded = round_tenth(change);
    if !rounded.is_finite() || rounded == 0.0 {
        Movement::Flat
    } else if rounded > 0.0 {
        Movement::Up
    } else {
        Movement::Down
    }
}

/// The change as shown: `+3.2%`, `-1.4%`, or `No change`.
pub fn change_text(change: f64) -> String {
    match movement(change) {
        Movement::Flat => "No change".to_string(),
        _ => format!("{:+.1}%", round_tenth(change)),
    }
}

/// The change as a screen reader hears it: `up 3.2 percent`.
pub fn change_words(change: f64) -> String {
    match movement(change) {
        Movement::Flat => "no change".to_string(),
        Movement::Up => format!("up {:.1} percent", round_tenth(change)),
        Movement::Down => format!("down {:.1} percent", round_tenth(change.abs())),
    }
}

/// Whole-percent share of mentions, clamped to 0 to 100.
pub fn share_percent(share: f64) -> u32 {
    if share.is_finite() {
        (share.clamp(0.0, 1.0) * 100.0).round() as u32
    } else {
        0
    }
}

/// Direction across a twelve-month series, first value against last.
pub fn trend_movement(values: &[f64]) -> Movement {
    match (values.first(), values.last()) {
        (Some(first), Some(last)) => movement(last - first),
        _ => Movement::Flat,
    }
}

/// Points of a sparkline as `x,y` pairs in a `width` by `height` box; a flat line when the values are constant.
pub fn trend_points(values: &[f64], width: f64, height: f64) -> String {
    if values.is_empty() {
        return String::new();
    }
    let lo = values.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = hi - lo;
    let step = if values.len() > 1 {
        width / (values.len() - 1) as f64
    } else {
        0.0
    };
    values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let y = if span <= 0.0 {
                height / 2.0
            } else {
                height - (v - lo) / span * height
            };
            format!("{:.1},{:.1}", i as f64 * step, y)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Relevant searches for `query` in one group: case-insensitive containment, no repeats, at most
/// `MAX_SUGGESTIONS`. An empty query matches nothing.
pub fn suggestions(
    group: SuggestGroup,
    prompts: &[VolumeRow],
    popular: &[VolumeRow],
    rising: &[VolumeRow],
    falling: &[VolumeRow],
    query: &str,
) -> Vec<VolumeRow> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let source: Vec<&VolumeRow> = match group {
        SuggestGroup::Prompts => prompts.iter().collect(),
        SuggestGroup::Page => popular
            .iter()
            .chain(rising.iter())
            .chain(falling.iter())
            .collect(),
    };
    let mut out: Vec<VolumeRow> = Vec::new();
    for row in source {
        if out.len() == MAX_SUGGESTIONS {
            break;
        }
        let matches = row.text.to_lowercase().contains(&needle);
        if matches && !out.iter().any(|kept| kept.text == row.text) {
            out.push(row.clone());
        }
    }
    out
}

/// The highlighted index after one Down (`step > 0`) or Up (`step < 0`) press. Nothing is highlighted on open;
/// the first Down lands on the first item and the first Up on the last.
pub fn move_highlight(current: Option<usize>, len: usize, step: i32) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let last = len - 1;
    Some(match (current, step < 0) {
        (None, false) => 0,
        (None, true) => last,
        (Some(i), false) => (i + 1).min(last),
        (Some(i), true) => i.min(last).saturating_sub(1),
    })
}

/// The texts one analysis covers. Bulk analysis splits the field into non-blank lines; otherwise the whole
/// trimmed field is one text.
pub fn analysis_texts(text: &str, bulk: bool) -> Vec<String> {
    if bulk {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect()
    } else {
        let whole = text.trim();
        if whole.is_empty() {
            Vec::new()
        } else {
            vec![whole.to_string()]
        }
    }
}

/// The first line of the field, which is what remains when Bulk analysis turns off.
pub fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().to_string()
}

/// `url` when every text reads as a web address, otherwise `keyword`.
pub fn analyse_mode(texts: &[String]) -> AnalyseMode {
    if !texts.is_empty() && texts.iter().all(|text| looks_like_url(text)) {
        AnalyseMode::Url
    } else {
        AnalyseMode::Keyword
    }
}

fn looks_like_url(text: &str) -> bool {
    let t = text.trim();
    if t.is_empty() || t.chars().any(char::is_whitespace) {
        return false;
    }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("www.") {
        return true;
    }
    let host = lower.split(['/', '?', '#']).next().unwrap_or("");
    match host.rsplit_once('.') {
        Some((name, tld)) => {
            !name.is_empty()
                && (2..=24).contains(&tld.len())
                && tld.chars().all(|c| c.is_ascii_alphabetic())
        }
        None => false,
    }
}

fn text_hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Steady sample numbers for `texts`, used when the host gives no `on_analyse`. The same text always gives the
/// same row.
pub fn sample_results(texts: &[String], mode: AnalyseMode) -> Vec<AnalysisResult> {
    texts
        .iter()
        .map(|text| {
            let hash = text_hash(text);
            let volume = (300 + hash % 90_000) as f64;
            let change = round_tenth(((hash >> 8) % 241) as f64 / 10.0 - 12.0);
            let trend = (0..12_u64)
                .map(|month| {
                    let wobble = ((hash >> ((month % 8) * 4)) & 0x0f) as f64 / 100.0;
                    (volume * (0.8 + 0.02 * month as f64 + wobble)).round()
                })
                .collect();
            let share = match mode {
                AnalyseMode::Keyword => 0.05 + ((hash >> 16) % 55) as f64 / 100.0,
                AnalyseMode::Url => 0.20 + ((hash >> 16) % 70) as f64 / 100.0,
            };
            AnalysisResult {
                text: text.clone(),
                volume: volume.round(),
                change,
                trend,
                share,
            }
        })
        .collect()
}

fn keyword_label(row: &VolumeRow) -> String {
    format!(
        "{}, {} asks a month, {}",
        row.text,
        compact_volume(row.volume),
        change_words(row.change)
    )
}

fn trend_phrase(direction: Movement) -> &'static str {
    match direction {
        Movement::Up => "trending up",
        Movement::Down => "trending down",
        Movement::Flat => "flat",
    }
}

fn take_suggestion(
    mut text: Signal<String>,
    mut open: Signal<bool>,
    mut highlight: Signal<Option<usize>>,
    value: String,
) {
    text.set(value);
    open.set(false);
    highlight.set(None);
}

fn settle(
    mut analysis: Signal<Option<Analysis>>,
    mut pending: Signal<bool>,
    mut announce: Signal<String>,
    mode: AnalyseMode,
    rows: Vec<AnalysisResult>,
) {
    announce.set(format!("{}: {} rows.", mode.label(), rows.len()));
    analysis.set(Some(Analysis { mode, rows }));
    pending.set(false);
}

fn segment(value: &str, label: &str) -> SegmentOption {
    SegmentOption {
        value: value.to_string(),
        label: Some(rsx! { "{label}" }),
        ..Default::default()
    }
}

fn group_options() -> Vec<SegmentOption> {
    [SuggestGroup::Prompts, SuggestGroup::Page]
        .iter()
        .map(|group| segment(group.key(), group.label()))
        .collect()
}

fn trend_options() -> Vec<SegmentOption> {
    [TrendView::Rising, TrendView::Falling]
        .iter()
        .map(|view| segment(view.key(), view.label()))
        .collect()
}

/// One row of the analysis table. Hidden columns at phone width are the twelve-month trend and the share.
#[component]
pub fn ResultsTable(rows: Vec<AnalysisResult>) -> Element {
    rsx! {
        div { class: "kit-pve__table-wrap",
            table { class: "kit-pve__table",
                thead {
                    tr {
                        th { scope: "col", "Prompt" }
                        th { scope: "col", class: "kit-pve__num", "Prompts per month" }
                        th { scope: "col", class: "kit-pve__num", "Change" }
                        th { scope: "col", class: "kit-pve__col-trend", "Twelve-month trend" }
                        th { scope: "col", class: "kit-pve__col-share", "Mentions you" }
                    }
                }
                tbody {
                    for (i, row) in rows.iter().enumerate() {
                        ResultRow { key: "{i}", row: row.clone() }
                    }
                }
            }
        }
    }
}

#[component]
fn ResultRow(row: AnalysisResult) -> Element {
    let delta = movement(row.change);
    let direction = trend_movement(&row.trend);
    let trend_label = if row.trend.is_empty() {
        "No twelve-month data".to_string()
    } else {
        format!("Twelve months, {}", trend_phrase(direction))
    };
    let volume = compact_volume(row.volume);
    let change = change_text(row.change);
    let share = share_percent(row.share);
    let points = trend_points(&row.trend, 60.0, 18.0);
    rsx! {
        tr {
            th { scope: "row", class: "kit-pve__cell-text", "{row.text}" }
            td { class: "kit-pve__num", "{volume}" }
            td { class: "kit-pve__num kit-pve__change", "data-sign": delta.key(),
                span { class: "kit-pve__sign", "{delta.word()}" }
                " {change}"
            }
            td { class: "kit-pve__col-trend",
                svg { class: "kit-pve__spark", view_box: "0 0 60 18", "aria-hidden": "true", preserve_aspect_ratio: "none",
                    polyline { points: "{points}", "data-movement": direction.key() }
                }
                span { class: "kit-sr", " {trend_label}" }
            }
            td { class: "kit-pve__col-share",
                span { class: "kit-pve__share-num", "{share}%" }
                span { class: "kit-pve__track", "aria-hidden": "true",
                    span { class: "kit-pve__fill", style: "width: {share}%;" }
                }
            }
        }
    }
}

/// A keyword list card: heading, an optional control, then rows, placeholders while loading, or a message.
#[component]
pub fn KeywordCard(
    #[props(into)] heading: String,
    rows: Vec<VolumeRow>,
    #[props(default)] trend_lines: bool,
    #[props(default)] loading: bool,
    #[props(into)] empty_text: String,
    #[props(default)] control: Option<Element>,
    #[props(default)] on_pick: EventHandler<String>,
) -> Element {
    let base = use_hook(|| format!("kit-pve-card-{}", next_id()));
    let title_id = format!("{base}-title");
    rsx! {
        section { class: "kit-pve__card", "aria-labelledby": "{title_id}", "aria-busy": "{loading}",
            div { class: "kit-pve__card-head",
                h3 { id: "{title_id}", class: "kit-pve__card-title", "{heading}" }
                {control}
            }
            if loading {
                ul { class: "kit-pve__rows", "aria-hidden": "true",
                    for i in 0..5 {
                        li { key: "{i}", class: "kit-pve__row",
                            span { class: "kit-pve__ph kit-pve__ph--row" }
                        }
                    }
                }
            } else if rows.is_empty() {
                p { class: "kit-pve__none", "{empty_text}" }
            } else {
                ol { class: "kit-pve__rows",
                    for (i, row) in rows.iter().enumerate() {
                        KeywordRow { key: "{i}", row: row.clone(), trend_lines, on_pick }
                    }
                }
            }
        }
    }
}

#[component]
fn KeywordRow(row: VolumeRow, trend_lines: bool, on_pick: EventHandler<String>) -> Element {
    let delta = movement(row.change);
    let label = keyword_label(&row);
    let volume = compact_volume(row.volume);
    let change = change_text(row.change);
    let points = trend_points(&row.trend, 60.0, 18.0);
    let direction = trend_movement(&row.trend);
    let picked = row.text.clone();
    rsx! {
        li { class: "kit-pve__row",
            button { class: "kit-pve__kw", r#type: "button", "aria-label": "{label}", title: "{row.text}",
                onclick: move |_| on_pick.call(picked.clone()),
                span { class: "kit-pve__kw-name", "{row.text}" }
                span { class: "kit-pve__kw-volume", "{volume}" }
                span { class: "kit-pve__kw-change", "data-sign": delta.key(),
                    span { class: "kit-pve__sign", "{delta.word()}" }
                    " {change}"
                }
                if trend_lines && !row.trend.is_empty() {
                    svg { class: "kit-pve__spark", view_box: "0 0 60 18", "aria-hidden": "true", preserve_aspect_ratio: "none",
                        polyline { points: "{points}", "data-movement": direction.key() }
                    }
                }
            }
        }
    }
}

/// The relevant-searches listbox. Options are not focusable; the field keeps focus and reads the highlight through
/// `aria-activedescendant`.
#[component]
pub fn SuggestionList(
    #[props(into)] id: String,
    items: Vec<VolumeRow>,
    #[props(default)] highlight: Option<usize>,
    #[props(into)] label: String,
    #[props(default)] on_pick: EventHandler<String>,
) -> Element {
    rsx! {
        if items.is_empty() {
            p { class: "kit-pve__none", role: "status", "No matches in this group." }
        } else {
            ul { id: "{id}", class: "kit-pve__options", role: "listbox", "aria-label": "{label}",
                for (i, row) in items.iter().enumerate() {
                    SuggestionOption {
                        key: "{i}",
                        id: format!("{id}-{i}"),
                        text: row.text.clone(),
                        active: highlight == Some(i),
                        on_pick,
                    }
                }
            }
        }
    }
}

#[component]
fn SuggestionOption(
    id: String,
    text: String,
    active: bool,
    on_pick: EventHandler<String>,
) -> Element {
    let picked = text.clone();
    let selected = if active { "true" } else { "false" };
    rsx! {
        li { id: "{id}", role: "option", "aria-selected": "{selected}",
            class: if active { "kit-pve__option is-active" } else { "kit-pve__option" },
            onmousedown: move |event: MouseEvent| event.prevent_default(),
            onclick: move |_| on_pick.call(picked.clone()),
            "{text}"
        }
    }
}

/// Prompt volume explorer: the hero field with relevant searches and analysis, then popular and trending keywords.
#[component]
pub fn PromptVolumeExplorer(
    #[props(default = "Brightline".to_string(), into)] workspace: String,
    #[props(default = "What are people asking AI?".to_string(), into)] title: String,
    #[props(default)] prompts: Vec<VolumeRow>,
    #[props(default)] popular: Vec<VolumeRow>,
    #[props(default)] rising: Vec<VolumeRow>,
    #[props(default)] falling: Vec<VolumeRow>,
    #[props(default)] on_analyse: Option<Callback<(Vec<String>, AnalyseMode), AnalyseReply>>,
    #[props(default)] on_navigate: EventHandler<String>,
    #[props(default)] loading: bool,
    #[props(default)] empty: bool,
    #[props(default)] show_sidebar: bool,
    #[props(default, into)] class: String,
) -> Element {
    let base = use_hook(|| format!("kit-pve-{}", next_id()));
    let title_id = format!("{base}-title");
    let field_id = format!("{base}-field");
    let list_id = format!("{base}-suggest");
    let panel_id = format!("{base}-panel");
    let nav_id = format!("{base}-nav-search");

    let popular = if empty { Vec::new() } else { popular };
    let rising = if empty { Vec::new() } else { rising };
    let falling = if empty { Vec::new() } else { falling };

    let mut text = use_signal(String::new);
    let mut bulk = use_signal(|| false);
    let mut open = use_signal(|| false);
    let mut group = use_signal(SuggestGroup::default);
    let mut highlight = use_signal(|| None::<usize>);
    let mut trend_view = use_signal(TrendView::default);
    let mut analysis = use_signal(|| None::<Analysis>);
    let mut pending = use_signal(|| false);
    let mut request = use_signal(|| 0_u32);
    let mut nav_active = use_signal(|| 1_usize);
    let mut nav_query = use_signal(String::new);
    let mut announce = use_signal(String::new);

    let query = text();
    let active_items = suggestions(group(), &prompts, &popular, &rising, &falling, &query);
    let any_matches = !suggestions(
        SuggestGroup::Prompts,
        &prompts,
        &popular,
        &rising,
        &falling,
        &query,
    )
    .is_empty()
        || !suggestions(
            SuggestGroup::Page,
            &prompts,
            &popular,
            &rising,
            &falling,
            &query,
        )
        .is_empty();
    let visible = open() && any_matches;
    let active_len = active_items.len();
    let listed = visible && active_len > 0;
    let active_texts: Vec<String> = active_items.iter().map(|row| row.text.clone()).collect();
    let active_descendant = match highlight() {
        Some(i) if listed && i < active_len => Some(format!("{list_id}-{i}")),
        _ => None,
    };
    let trend_rows = if trend_view() == TrendView::Falling {
        falling.clone()
    } else {
        rising.clone()
    };
    let trend_empty = format!("No {} keywords yet.", trend_view().key());
    let nav_needle = nav_query().trim().to_lowercase();
    let nav_items: Vec<(usize, &str)> = NAV_ITEMS
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, item)| item.to_lowercase().contains(&nav_needle))
        .collect();
    let active_nav = nav_active();

    let mut run = move |texts: Vec<String>| {
        if texts.is_empty() {
            announce.set("Type a prompt to analyse.".to_string());
            return;
        }
        let mode = analyse_mode(&texts);
        let id = request() + 1;
        request.set(id);
        pending.set(true);
        let reply = match on_analyse {
            Some(callback) => callback.call((texts.clone(), mode)),
            None => AnalyseReply::Ready(sample_results(&texts, mode)),
        };
        match reply {
            AnalyseReply::Ready(rows) => settle(analysis, pending, announce, mode, rows),
            AnalyseReply::Later(future) => {
                spawn(async move {
                    let rows = future.await;
                    // A newer analysis has started: its reply is the one that counts.
                    if request() == id {
                        settle(analysis, pending, announce, mode, rows);
                    }
                });
            }
        }
    };

    let mut pick_keyword = move |value: String| {
        take_suggestion(text, open, highlight, value.clone());
        run(vec![value]);
    };

    let key_texts = active_texts.clone();
    let bulk_on = bulk();
    let pending_now = pending();
    let field_for_pick = field_id.clone();

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section { class: class_list("kit-pve", &class), "aria-labelledby": "{title_id}",
            div { class: if show_sidebar { "kit-pve__frame kit-pve__frame--nav" } else { "kit-pve__frame" },
                if show_sidebar {
                    nav { class: "kit-pve__nav", "aria-label": "Sidebar",
                        p { class: "kit-pve__ws", "{workspace}" }
                        label { class: "kit-sr", r#for: "{nav_id}", "Search sections" }
                        input { id: "{nav_id}", class: "kit-pve__nav-search", r#type: "search", value: "{nav_query()}",
                            oninput: move |event: FormEvent| nav_query.set(event.value()),
                        }
                        ul { class: "kit-pve__nav-list",
                            for (i, item) in nav_items.iter().copied() {
                                li { key: "{item}",
                                    button { class: "kit-pve__nav-item", r#type: "button",
                                        "aria-current": if i == active_nav { "page" } else { "false" },
                                        onclick: move |_| {
                                            nav_active.set(i);
                                            on_navigate.call(item.to_string());
                                        },
                                        "{item}"
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "kit-pve__main",
                    header { class: "kit-pve__hero",
                        div { class: "kit-pve__glow", "aria-hidden": "true",
                            span { class: "kit-pve__light kit-pve__light--a" }
                            span { class: "kit-pve__light kit-pve__light--b" }
                            span { class: "kit-pve__light kit-pve__light--c" }
                        }
                        h2 { id: "{title_id}", class: "kit-pve__title", "{title}" }
                        div { class: "kit-pve__field",
                            textarea {
                                id: "{field_id}",
                                class: "kit-pve__input",
                                role: "combobox",
                                rows: "3",
                                placeholder: "Type a prompt or keyword",
                                value: "{query}",
                                "aria-labelledby": "{title_id}",
                                "aria-autocomplete": "list",
                                "aria-expanded": "{listed}",
                                "aria-controls": listed.then(|| list_id.clone()),
                                "aria-activedescendant": active_descendant,
                                oninput: move |event: FormEvent| {
                                    text.set(event.value());
                                    open.set(true);
                                    highlight.set(None);
                                },
                                onkeydown: move |event: KeyboardEvent| {
                                    let key = event.key();
                                    let modified = event.modifiers().meta() || event.modifiers().ctrl();
                                    match key {
                                        Key::ArrowDown | Key::ArrowUp => {
                                            if !any_matches {
                                                return;
                                            }
                                            event.prevent_default();
                                            let step = if key == Key::ArrowDown { 1 } else { -1 };
                                            open.set(true);
                                            highlight.set(move_highlight(highlight(), active_len, step));
                                        }
                                        Key::Enter => {
                                            if listed {
                                                if let Some(value) = highlight().and_then(|i| key_texts.get(i).cloned()) {
                                                    event.prevent_default();
                                                    take_suggestion(text, open, highlight, value);
                                                    return;
                                                }
                                            }
                                            if bulk_on && !modified {
                                                return;
                                            }
                                            event.prevent_default();
                                            run(analysis_texts(&text(), bulk_on));
                                        }
                                        Key::Escape => {
                                            if visible {
                                                event.prevent_default();
                                                open.set(false);
                                                highlight.set(None);
                                            }
                                        }
                                        _ => {}
                                    }
                                },
                            }
                            div { class: "kit-pve__bar",
                                Switch {
                                    label: rsx! { "Bulk analysis" },
                                    checked: bulk_on,
                                    size: SwitchSize::Sm,
                                    onchange: move |event: FormEvent| {
                                        let on = event.checked();
                                        bulk.set(on);
                                        if !on {
                                            text.set(first_line(&text()));
                                        }
                                    },
                                }
                                button { class: "kit-pve__analyse", r#type: "button", "aria-busy": "{pending_now}",
                                    onclick: move |_| run(analysis_texts(&text(), bulk_on)),
                                    if pending_now { "Analysing…" } else { "Analyse" }
                                }
                            }
                            if visible {
                                div { class: "kit-pve__suggest",
                                    SegmentedControl {
                                        aria_label: "Search group",
                                        value: Some(group().key().to_string()),
                                        size: SegmentSize::Sm,
                                        variant: SegmentVariant::Tray,
                                        kind: SegmentKind::Radio,
                                        options: group_options(),
                                        on_change: move |key: String| {
                                            group.set(SuggestGroup::from_key(&key));
                                            highlight.set(None);
                                        },
                                    }
                                    SuggestionList {
                                        id: list_id.clone(),
                                        items: active_items.clone(),
                                        highlight: highlight(),
                                        label: format!("Relevant searches, {}", group().label()),
                                        on_pick: move |value: String| {
                                            take_suggestion(text, open, highlight, value);
                                            focus_after_frame(&field_for_pick);
                                        },
                                    }
                                }
                            }
                        }
                    }
                    if let Some(view) = analysis() {
                        section { class: "kit-pve__panel", "aria-labelledby": "{panel_id}",
                            div { class: "kit-pve__panel-head",
                                h3 { id: "{panel_id}", class: "kit-pve__panel-title", "{view.mode.label()}" }
                                button { class: "kit-pve__close", r#type: "button",
                                    onclick: move |_| analysis.set(None),
                                    "Close"
                                }
                            }
                            ResultsTable { rows: view.rows.clone() }
                        }
                    }
                    div { class: "kit-pve__lists",
                        KeywordCard {
                            heading: "Popular keywords",
                            rows: popular.clone(),
                            loading,
                            empty_text: "No popular keywords yet.",
                            on_pick: move |value: String| pick_keyword(value),
                        }
                        KeywordCard {
                            heading: "Trending keywords",
                            rows: trend_rows,
                            trend_lines: true,
                            loading,
                            empty_text: trend_empty,
                            control: Some(rsx! {
                                SegmentedControl {
                                    aria_label: "Trending view",
                                    value: Some(trend_view().key().to_string()),
                                    size: SegmentSize::Sm,
                                    variant: SegmentVariant::Tray,
                                    kind: SegmentKind::Radio,
                                    options: trend_options(),
                                    on_change: move |key: String| trend_view.set(TrendView::from_key(&key)),
                                }
                            }),
                            on_pick: move |value: String| pick_keyword(value),
                        }
                    }
                }
            }
            p { class: "kit-sr", role: "status", "aria-live": "polite", "{announce}" }
        }
    }
}
