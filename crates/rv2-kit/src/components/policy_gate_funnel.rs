//! Policy gate funnel: the deterministic checks an agent's traffic passes on its way to the person,
//! as an ordered funnel of stages. Each row shows how many items got through, how many it stopped or
//! changed, and the share of intake. The catch panel below names the picked stage and shows up to
//! three catch cards, or its parts when it has no catches.
//!
//! Design choice: each row's bands are centred in its track and sized as a share of intake, so rows
//! narrow from the top. Blocked items sit at both ends of the row; changed items sit in the middle of
//! the passed band, because a changed item continued past the stage.
//! Design choice: the stage list is a listbox with roving focus. Up, Down, Home and End pick and focus
//! a stage; Enter and Space keep the focused stage picked; Escape returns focus to the picked row.
//! Design choice: the range switch is a radio group with roving focus; Left and Right wrap.
//! Design choice: a redacted example (`replace` set) is rendered only from its masked text, so the
//! original `matched` text reaches neither the markup, the accessible name nor the tooltip.
//! Design choice: the funnel graphic is hidden from assistive technology; each stage's accessible name
//! carries every figure the row shows.
//! Not implemented: numbers do not tween between values; bands ease to their new width through CSS,
//! and the figures jump.
//! Not implemented: the tapered join between rows; rows are separated by a thin rule.
//! Not implemented: shortened text uses the native `title` attribute, not the rv2-affect Tooltip.
//! Not implemented: `logo` renders as a text badge, not an image.
//! Browser checks: pointer and keyboard pick flow, focus after Escape, grow and sheen motion with
//! reduced motion on and off, both themes, phone width with no horizontal page scroll.

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, focus_id, next_id};

const CSS: Asset = asset!("/assets/policy-gate-funnel.css");

/// The catch panel reserves this many card slots, so switching stages does not move the layout.
pub const CARD_SLOTS: usize = 3;
/// Parts shown in place of cards when a stage has none.
pub const PARTS_MAX: usize = 3;

/// The fixed palette of colour roles a stage may take.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Neutral,
    Accent,
    Ok,
    Warn,
    Fault,
    Mask,
}

impl Tone {
    fn attr(self) -> &'static str {
        match self {
            Tone::Neutral => "neutral",
            Tone::Accent => "accent",
            Tone::Ok => "ok",
            Tone::Warn => "warn",
            Tone::Fault => "fault",
            Tone::Mask => "mask",
        }
    }
}

/// The glyph before a stage's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Requests,
    Input,
    Pii,
    Tool,
    Output,
    Delivered,
}

impl Icon {
    fn path(self) -> &'static str {
        match self {
            Icon::Requests => "M2.5 4h11v8h-11z M2.5 9h3l1 2h3l1-2h3",
            Icon::Input => "M8 2v8 M4.5 6.5 8 10l3.5-3.5 M3 13.5h10",
            Icon::Pii => "M8 1.8l5 1.9v4.1c0 3-2.1 5.3-5 6.4-2.9-1.1-5-3.4-5-6.4V3.7z",
            Icon::Tool => {
                "M10.5 2.5a3 3 0 0 0-3 4.1L3 11l2 2 4.4-4.5a3 3 0 0 0 4.1-3l-2 .9-1.6-1.6z"
            }
            Icon::Output => "M3 8h9 M8.5 4.5 12 8l-3.5 3.5 M13 3v10",
            Icon::Delivered => "M3 8.5l3 3 7-7",
        }
    }
}

/// The verb an action button sends to `on_action`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FunnelAction {
    AllowOnce,
    Override,
}

impl FunnelAction {
    pub fn as_str(self) -> &'static str {
        match self {
            FunnelAction::AllowOnce => "allow_once",
            FunnelAction::Override => "override",
        }
    }
}

/// The button on a catch card: its label and the action it sends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExampleAction {
    pub label: String,
    pub kind: FunnelAction,
}

/// One caught item shown on a catch card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Example {
    pub id: String,
    pub title: String,
    pub snippet: String,
    /// The span of `snippet` that triggered the stage. Never rendered when `replace` is set.
    pub matched: Option<String>,
    /// The masked value shown in place of `matched`.
    pub replace: Option<String>,
    pub rule: Option<String>,
    pub at: Option<String>,
    /// Shows the snippet as a tool call, in monospace.
    pub code: bool,
    /// Names the tool a blocked call wanted.
    pub logo: Option<String>,
    pub action: Option<ExampleAction>,
    /// Outcome word shown in place of the action button once it has been used.
    pub resolved: Option<String>,
}

/// One slice of a stage's passed items, shown when the stage has no examples.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Part {
    pub id: String,
    pub label: String,
    pub value: u64,
    pub note: Option<String>,
}

/// One stage of the funnel. The first stage is intake; its `passed` is the intake count.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stage {
    pub id: String,
    pub label: String,
    pub hint: Option<String>,
    /// Items that continued past this stage. Includes `changed`.
    pub passed: u64,
    /// Items this stage stopped.
    pub blocked: Option<u64>,
    /// Items this stage altered but let through.
    pub changed: Option<u64>,
    /// Word for blocked items. Default: "blocked".
    pub verb: Option<String>,
    /// Word for changed items. Default: "changed".
    pub changed_verb: Option<String>,
    pub tone: Tone,
    /// Default: follows position.
    pub icon: Option<Icon>,
    pub examples: Vec<Example>,
    pub parts: Vec<Part>,
}

/// The agent named beside the title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentTag {
    pub name: String,
    /// Short mark drawn in the tag. Default: the first letter of `name`.
    pub mark: Option<String>,
}

impl Stage {
    pub fn blocked_count(&self) -> u64 {
        self.blocked.unwrap_or(0)
    }

    pub fn changed_count(&self) -> u64 {
        self.changed.unwrap_or(0).min(self.passed)
    }

    pub fn blocked_word(&self) -> &str {
        self.verb.as_deref().unwrap_or("blocked")
    }

    pub fn changed_word(&self) -> &str {
        self.changed_verb.as_deref().unwrap_or("changed")
    }

    pub fn has_catches(&self) -> bool {
        self.blocked_count() > 0 || self.changed_count() > 0 || !self.examples.is_empty()
    }
}

/// Items at the first stage: its `passed` count, the figure every share is taken over.
pub fn intake(stages: &[Stage]) -> u64 {
    stages.first().map_or(0, |stage| stage.passed)
}

/// `count` as a percentage of `intake`; 0 when there is no intake.
pub fn share(count: u64, intake: u64) -> f64 {
    if intake == 0 {
        0.0
    } else {
        count as f64 * 100.0 / intake as f64
    }
}

/// A share as shown: whole numbers when exact, otherwise one decimal.
pub fn percent_text(value: f64) -> String {
    if (value - value.round()).abs() < 0.05 {
        format!("{}%", value.round() as i64)
    } else {
        format!("{value:.1}%")
    }
}

/// Digits with thousands separators, for example `12,400`.
pub fn group_count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The row's bands as `(kind, share of intake)`, left to right, zero bands left out.
/// Kinds: `block` at both ends, `pass` for items that continued unchanged, `changed` in the middle.
pub fn row_bands(stage: &Stage, intake: u64) -> Vec<(&'static str, f64)> {
    let den = intake.max(1) as f64;
    let blocked = stage.blocked_count();
    let changed = stage.changed_count();
    let clean = stage.passed - changed;
    let lead = blocked / 2;
    let tail = blocked - lead;
    let pct = |n: u64| n as f64 * 100.0 / den;
    let mut bands = vec![("block", lead)];
    if changed == 0 {
        bands.push(("pass", stage.passed));
    } else {
        bands.push(("pass", clean / 2));
        bands.push(("changed", changed));
        bands.push(("pass", clean - clean / 2));
    }
    bands.push(("block", tail));
    bands
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .map(|(kind, n)| (kind, pct(n)))
        .collect()
}

/// Index of the stage to show: `picked` if it exists, else `default_stage`, else the first stage
/// that caught anything, else the first stage.
pub fn resolve_pick(
    stages: &[Stage],
    picked: Option<&str>,
    default_stage: Option<&str>,
) -> Option<usize> {
    let find = |id: &str| stages.iter().position(|s| s.id == id);
    picked
        .and_then(find)
        .or_else(|| default_stage.and_then(find))
        .or_else(|| stages.iter().position(Stage::has_catches))
        .or(if stages.is_empty() { None } else { Some(0) })
}

/// Where a movement inside the stage list lands. Movements clamp at both ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Prev,
    Next,
    First,
    Last,
}

pub fn moved_index(current: usize, len: usize, movement: Move) -> usize {
    if len == 0 {
        return 0;
    }
    match movement {
        Move::Prev => current.saturating_sub(1),
        Move::Next => (current + 1).min(len - 1),
        Move::First => 0,
        Move::Last => len - 1,
    }
}

/// The next range along the radio group, wrapping at both ends.
pub fn range_step(current: usize, len: usize, forward: bool) -> usize {
    if len == 0 {
        0
    } else if forward {
        (current + 1) % len
    } else {
        (current + len - 1) % len
    }
}

/// The text a catch card shows, and the span of it to highlight. A redacted example shows the
/// masked snippet only: the original `matched` text is replaced out of it and never returned.
pub fn shown_snippet(example: &Example) -> (String, Option<String>) {
    match (
        example.matched.as_deref().filter(|m| !m.is_empty()),
        example.replace.as_deref(),
    ) {
        (Some(matched), Some(replace)) => {
            let text = if example.snippet.contains(matched) {
                example.snippet.replace(matched, replace)
            } else {
                replace.to_string()
            };
            (text, Some(replace.to_string()))
        }
        (matched, _) => (example.snippet.clone(), matched.map(str::to_string)),
    }
}

/// Splits `text` around the first occurrence of `needle`: before, the highlighted span, after.
pub fn highlight_parts(text: &str, needle: Option<&str>) -> (String, Option<String>, String) {
    let found = needle
        .filter(|n| !n.is_empty())
        .and_then(|n| text.find(n).map(|at| (at, n)));
    match found {
        Some((at, n)) => (
            text[..at].to_string(),
            Some(n.to_string()),
            text[at + n.len()..].to_string(),
        ),
        None => (text.to_string(), None, String::new()),
    }
}

/// Icon for a stage: its own, else by position (requests first, delivered last, the checks between).
pub fn icon_for(stage: &Stage, index: usize, total: usize) -> Icon {
    stage.icon.unwrap_or(if index == 0 {
        Icon::Requests
    } else if index + 1 == total {
        Icon::Delivered
    } else {
        match index {
            1 => Icon::Input,
            2 => Icon::Pii,
            3 => Icon::Tool,
            _ => Icon::Output,
        }
    })
}

/// The accessible name of a stage option: label, hint, through count and share, then what it stopped
/// or changed, with the verb.
pub fn stage_name(stage: &Stage, intake: u64) -> String {
    let mut parts = vec![stage.label.clone()];
    if let Some(hint) = stage.hint.as_deref().filter(|h| !h.is_empty()) {
        parts.push(hint.to_string());
    }
    parts.push(format!(
        "{} through, {} of intake",
        group_count(stage.passed),
        percent_text(share(stage.passed, intake))
    ));
    let blocked = stage.blocked_count();
    if blocked > 0 {
        parts.push(format!(
            "{} {}, {} of intake stopped",
            group_count(blocked),
            stage.blocked_word(),
            percent_text(share(blocked, intake))
        ));
    }
    let changed = stage.changed_count();
    if changed > 0 {
        parts.push(format!(
            "{} {}, {} of intake",
            group_count(changed),
            stage.changed_word(),
            percent_text(share(changed, intake))
        ));
    }
    parts.join(". ") + "."
}

#[derive(Clone, Debug, PartialEq)]
struct Row {
    index: usize,
    id: String,
    label: String,
    hint: Option<String>,
    tone: &'static str,
    icon: Icon,
    through: String,
    pct: String,
    /// `(kind, style)` for each band, where style sets the band's share of the track.
    bands: Vec<(&'static str, String)>,
    blocked: Option<String>,
    changed: Option<String>,
    name: String,
    picked: bool,
    style: String,
}

fn row_view(stage: &Stage, index: usize, total: usize, intake: u64, picked: bool) -> Row {
    let blocked = stage.blocked_count();
    let changed = stage.changed_count();
    Row {
        index,
        id: stage.id.clone(),
        label: stage.label.clone(),
        hint: stage.hint.clone().filter(|h| !h.is_empty()),
        tone: stage.tone.attr(),
        icon: icon_for(stage, index, total),
        through: group_count(stage.passed),
        pct: percent_text(share(stage.passed, intake)),
        bands: row_bands(stage, intake)
            .into_iter()
            .map(|(kind, pct)| (kind, format!("flex-basis:{pct:.3}%")))
            .collect(),
        blocked: (blocked > 0)
            .then(|| format!("{} {}", group_count(blocked), stage.blocked_word())),
        changed: (changed > 0)
            .then(|| format!("{} {}", group_count(changed), stage.changed_word())),
        name: stage_name(stage, intake),
        picked,
        style: format!("--i:{index}"),
    }
}

#[derive(Clone, Debug, PartialEq)]
struct CardView {
    id: String,
    title: String,
    rule: Option<String>,
    at: Option<String>,
    logo: Option<String>,
    code: bool,
    snippet_full: String,
    pre: String,
    hit: Option<String>,
    post: String,
    action: Option<(String, FunnelAction)>,
    resolved: Option<String>,
}

fn card_view(example: &Example) -> CardView {
    let (text, needle) = shown_snippet(example);
    let (pre, hit, post) = highlight_parts(&text, needle.as_deref());
    CardView {
        id: example.id.clone(),
        title: example.title.clone(),
        rule: example.rule.clone(),
        at: example.at.clone(),
        logo: example.logo.clone(),
        code: example.code,
        snippet_full: text,
        pre,
        hit,
        post,
        action: example.action.as_ref().map(|a| (a.label.clone(), a.kind)),
        resolved: example.resolved.clone(),
    }
}

#[derive(Clone, Debug, PartialEq)]
struct PartView {
    id: String,
    label: String,
    value: String,
    note: Option<String>,
    style: String,
}

fn part_views(parts: &[Part], passed: u64) -> Vec<PartView> {
    parts
        .iter()
        .take(PARTS_MAX)
        .map(|part| PartView {
            id: part.id.clone(),
            label: part.label.clone(),
            value: group_count(part.value),
            note: part.note.clone().filter(|n| !n.is_empty()),
            style: format!("width:{:.2}%", share(part.value, passed)),
        })
        .collect()
}

fn choose(
    mut picked: Signal<Option<String>>,
    on_change: Option<EventHandler<String>>,
    ids: &[String],
    index: usize,
) {
    let Some(id) = ids.get(index) else {
        return;
    };
    picked.set(Some(id.clone()));
    if let Some(handler) = on_change {
        handler.call(id.clone());
    }
}

fn choose_range(mut local: Signal<String>, on_change: Option<EventHandler<String>>, name: &str) {
    local.set(name.to_string());
    if let Some(handler) = on_change {
        handler.call(name.to_string());
    }
}

/// A funnel of guardrail stages with a catch panel for the picked stage.
#[component]
pub fn PolicyGateFunnel(
    stages: Vec<Stage>,
    #[props(default = "Guardrails".to_string(), into)] title: String,
    #[props(default)] agent_tag: Option<AgentTag>,
    /// Time ranges to switch between. The switch appears with two or more.
    #[props(default)]
    ranges: Vec<String>,
    /// The picked range. Controlled when `on_range_change` is supplied.
    #[props(default)]
    selected_range: Option<String>,
    #[props(default)] live: bool,
    /// Stage whose catches show first. Default: the first stage that caught anything.
    #[props(default)]
    default_stage: Option<String>,
    #[props(default)] on_range_change: Option<EventHandler<String>>,
    #[props(default)] on_stage_change: Option<EventHandler<String>>,
    #[props(default)] on_action: Option<EventHandler<(String, String, FunnelAction)>>,
    #[props(default, into)] root_class: String,
) -> Element {
    let base = use_hook(|| format!("kit-pgf-{}", next_id()));
    let initial_range = selected_range
        .clone()
        .or_else(|| ranges.first().cloned())
        .unwrap_or_default();
    let range_local = use_signal(move || initial_range);
    let picked = use_signal(|| None::<String>);

    let class = class_list("kit-pgf", &root_class);
    let intake_count = intake(&stages);
    let picked_idx = resolve_pick(&stages, picked().as_deref(), default_stage.as_deref());
    let current = picked_idx.unwrap_or(0);
    let total = stages.len();
    let rows: Vec<Row> = stages
        .iter()
        .enumerate()
        .map(|(i, stage)| row_view(stage, i, total, intake_count, Some(i) == picked_idx))
        .collect();
    let ids: Vec<String> = stages.iter().map(|s| s.id.clone()).collect();
    let option_ids: Vec<String> = (0..total).map(|i| format!("{base}-row-{i}")).collect();

    let show_ranges = ranges.len() >= 2;
    let range_now = if on_range_change.is_some() {
        selected_range
            .clone()
            .or_else(|| ranges.first().cloned())
            .unwrap_or_default()
    } else {
        range_local()
    };
    let range_index = ranges.iter().position(|r| *r == range_now).unwrap_or(0);
    let range_ids: Vec<String> = (0..ranges.len())
        .map(|i| format!("{base}-range-{i}"))
        .collect();
    let range_items: Vec<(String, String, bool)> = ranges
        .iter()
        .enumerate()
        .map(|(i, name)| (range_ids[i].clone(), name.clone(), i == range_index))
        .collect();

    let panel = picked_idx.and_then(|i| stages.get(i).cloned());
    let panel_title_id = format!("{base}-panel-title");
    let (panel_parts, panel_examples, panel_stage_id) = match &panel {
        Some(stage) => (
            part_views(&stage.parts, stage.passed),
            stage
                .examples
                .iter()
                .take(CARD_SLOTS)
                .map(card_view)
                .collect::<Vec<_>>(),
            stage.id.clone(),
        ),
        None => (Vec::new(), Vec::new(), String::new()),
    };
    let examples_mode = !panel_examples.is_empty();
    let parts_mode = !examples_mode && !panel_parts.is_empty();
    let slots: Vec<Option<CardView>> = (0..CARD_SLOTS)
        .map(|i| panel_examples.get(i).cloned())
        .collect();
    let live_attr = live.then_some("true");
    let mark_text = agent_tag
        .as_ref()
        .map(|tag| {
            tag.mark
                .clone()
                .unwrap_or_else(|| tag.name.chars().take(1).collect())
        })
        .unwrap_or_default();

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class: class,
            "aria-label": "{title}",
            "data-live": live_attr,
            header { class: "kit-pgf__head",
                div { class: "kit-pgf__heading",
                    h3 { class: "kit-pgf__title", "{title}" }
                    if let Some(tag) = agent_tag.clone() {
                        span { class: "kit-pgf__agent", title: "{tag.name}",
                            span { class: "kit-pgf__mark", "data-live": live_attr, "aria-hidden": "true", "{mark_text}" }
                            span { class: "kit-pgf__agent-name", "{tag.name}" }
                        }
                    }
                    if live {
                        span { class: "kit-pgf__live", role: "status",
                            span { class: "kit-pgf__dot", "aria-hidden": "true" }
                            "Live"
                        }
                    }
                }
                if show_ranges {
                    div {
                        class: "kit-pgf__ranges",
                        role: "radiogroup",
                        "aria-label": "Time range",
                        onkeydown: {
                            let names = ranges.clone();
                            let range_ids = range_ids.clone();
                            move |event: KeyboardEvent| {
                                let forward = match event.key() {
                                    Key::ArrowRight => true,
                                    Key::ArrowLeft => false,
                                    _ => return,
                                };
                                event.prevent_default();
                                let next = range_step(range_index, names.len(), forward);
                                choose_range(range_local, on_range_change, &names[next]);
                                focus_id(&range_ids[next]);
                            }
                        },
                        for (id, name, on) in range_items.clone() {
                            button {
                                key: "{id}",
                                id: "{id}",
                                r#type: "button",
                                role: "radio",
                                class: "kit-pgf__range",
                                "aria-checked": if on { "true" } else { "false" },
                                tabindex: if on { "0" } else { "-1" },
                                onclick: {
                                    let pick = name.clone();
                                    move |_| choose_range(range_local, on_range_change, &pick)
                                },
                                "{name}"
                            }
                        }
                    }
                }
            }
            if stages.is_empty() {
                p { class: "kit-pgf__empty", role: "status", "No stages yet" }
            } else {
                ul {
                    class: "kit-pgf__stages",
                    role: "listbox",
                    "aria-label": "{title} stages",
                    onkeydown: {
                        let ids = ids.clone();
                        let option_ids = option_ids.clone();
                        move |event: KeyboardEvent| {
                            let len = ids.len();
                            if len == 0 {
                                return;
                            }
                            let movement = match event.key() {
                                Key::ArrowDown => Some(Move::Next),
                                Key::ArrowUp => Some(Move::Prev),
                                Key::Home => Some(Move::First),
                                Key::End => Some(Move::Last),
                                _ => None,
                            };
                            if let Some(movement) = movement {
                                event.prevent_default();
                                let next = moved_index(current, len, movement);
                                choose(picked, on_stage_change, &ids, next);
                                focus_id(&option_ids[next]);
                                return;
                            }
                            match event.key() {
                                Key::Enter => {
                                    event.prevent_default();
                                    choose(picked, on_stage_change, &ids, current);
                                }
                                Key::Character(c) if c == " " => {
                                    event.prevent_default();
                                    choose(picked, on_stage_change, &ids, current);
                                }
                                Key::Escape => {
                                    event.prevent_default();
                                    focus_id(&option_ids[current]);
                                }
                                _ => {}
                            }
                        }
                    },
                    for (row, option_id) in rows.clone().into_iter().zip(option_ids.clone()) {
                        li {
                            key: "{row.id}",
                            id: "{option_id}",
                            class: "kit-pgf__stage",
                            role: "option",
                            "aria-label": "{row.name}",
                            "aria-selected": if row.picked { "true" } else { "false" },
                            tabindex: if row.picked { "0" } else { "-1" },
                            "data-picked": row.picked.then_some("true"),
                            "data-tone": row.tone,
                            style: "{row.style}",
                            onclick: {
                                let ids = ids.clone();
                                let index = row.index;
                                move |_| choose(picked, on_stage_change, &ids, index)
                            },
                            span { class: "kit-pgf__label-cell", "aria-hidden": "true",
                                svg { class: "kit-pgf__glyph", view_box: "0 0 16 16", fill: "none", stroke: "currentColor", "stroke-width": "1.5", "stroke-linecap": "round", "stroke-linejoin": "round",
                                    path { d: row.icon.path() }
                                }
                                span { class: "kit-pgf__label-text",
                                    span { class: "kit-pgf__label", title: "{row.label}", "{row.label}" }
                                    if let Some(hint) = row.hint.clone() {
                                        span { class: "kit-pgf__hint", title: "{hint}", "{hint}" }
                                    }
                                }
                            }
                            div { class: "kit-pgf__track", "aria-hidden": "true",
                                for (k, (kind, style)) in row.bands.clone().into_iter().enumerate() {
                                    span { key: "{k}", class: "kit-pgf__band", "data-kind": kind, style: "{style}" }
                                }
                            }
                            div { class: "kit-pgf__figures", "aria-hidden": "true",
                                span { class: "kit-pgf__through", "{row.through}" }
                                span { class: "kit-pgf__pct", "{row.pct}" }
                                if let Some(text) = row.blocked.clone() {
                                    span { class: "kit-pgf__badge", "data-kind": "block", "{text}" }
                                }
                                if let Some(text) = row.changed.clone() {
                                    span { class: "kit-pgf__badge", "data-kind": "changed", "{text}" }
                                }
                            }
                        }
                    }
                }
                if let Some(stage) = panel.clone() {
                    section {
                        class: "kit-pgf__panel",
                        role: "region",
                        "aria-live": "polite",
                        "aria-labelledby": "{panel_title_id}",
                        "data-stage": "{panel_stage_id}",
                        header { class: "kit-pgf__panel-head",
                            h4 { id: "{panel_title_id}", class: "kit-pgf__panel-title", title: "{stage.label}", "{stage.label}" }
                            if let Some(hint) = stage.hint.clone().filter(|h| !h.is_empty()) {
                                p { class: "kit-pgf__panel-hint", "{hint}" }
                            }
                        }
                        div { class: "kit-pgf__slots", "data-mode": if examples_mode { "cards" } else if parts_mode { "parts" } else { "empty" },
                            if examples_mode {
                                for (slot, card) in slots.clone().into_iter().enumerate() {
                                    if let Some(card) = card {
                                        article { key: "{card.id}", class: "kit-pgf__card", "data-code": card.code.then_some("true"),
                                            header { class: "kit-pgf__card-head",
                                                h5 { class: "kit-pgf__card-title", title: "{card.title}", "{card.title}" }
                                                if let Some(rule) = card.rule.clone() {
                                                    span { class: "kit-pgf__rule", "{rule}" }
                                                }
                                            }
                                            p { class: "kit-pgf__snippet", title: "{card.snippet_full}",
                                                "{card.pre}"
                                                if let Some(hit) = card.hit.clone() {
                                                    span { class: "kit-pgf__hit", "{hit}" }
                                                }
                                                "{card.post}"
                                            }
                                            footer { class: "kit-pgf__card-foot",
                                                if let Some(at) = card.at.clone() {
                                                    span { class: "kit-pgf__time", "{at}" }
                                                }
                                                if let Some(logo) = card.logo.clone() {
                                                    span { class: "kit-pgf__logo", "{logo}" }
                                                }
                                                if let Some(word) = card.resolved.clone() {
                                                    span { class: "kit-pgf__resolved", role: "status", "{word}" }
                                                } else if let Some((label, kind)) = card.action.clone() {
                                                    button {
                                                        r#type: "button",
                                                        class: "kit-pgf__action",
                                                        title: "{label}",
                                                        onclick: {
                                                            let stage_id = panel_stage_id.clone();
                                                            let example_id = card.id.clone();
                                                            move |_| {
                                                                if let Some(handler) = on_action {
                                                                    handler.call((stage_id.clone(), example_id.clone(), kind));
                                                                }
                                                            }
                                                        },
                                                        "{label}"
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        div { key: "slot-{slot}", class: "kit-pgf__slot", "data-empty": "true", "aria-hidden": "true" }
                                    }
                                }
                            } else if parts_mode {
                                ul { class: "kit-pgf__parts",
                                    for part in panel_parts.clone() {
                                        li { key: "{part.id}", class: "kit-pgf__part",
                                            div { class: "kit-pgf__part-top",
                                                span { class: "kit-pgf__part-label", title: "{part.label}", "{part.label}" }
                                                span { class: "kit-pgf__part-value", "{part.value}" }
                                            }
                                            if let Some(note) = part.note.clone() {
                                                span { class: "kit-pgf__note", "{note}" }
                                            }
                                            div { class: "kit-pgf__part-track", "aria-hidden": "true",
                                                span { class: "kit-pgf__part-bar", style: "{part.style}" }
                                            }
                                        }
                                    }
                                }
                            } else {
                                p { class: "kit-pgf__empty", "Nothing caught at this stage" }
                            }
                        }
                    }
                }
            }
        }
    }
}
