//! Tool call network: agents, the tools they invoke and the person they report to, as
//! one live graph. Each invocation travels down its link; its reply travels back.
//!
//! Design choice: links are straight lines, not right-angle bends; parallel-link
//! ordering is not drawn.
//! Design choice: pulses are positioned spans animated by CSS from the request's
//! endpoints, so the component schedules no loop of its own. The clock reads only
//! `clock_now_ms` (the host's time); absent, per-minute counts read as zero.
//! Design choice: the visually hidden list is the text equivalent and is always present.
//! Browser checks: centre agent first on first draw, then agents, then outer tools; pulses
//! and return pulses; the error flash; node card focus and Escape; the neighbourhood
//! highlight on focus; the waiting and error ripple; reduced motion lights links instead.

use dioxus::prelude::*;

use crate::agents::delegation_card_tree::accent_hue;
use crate::agents::single_run_status_card::{format_usd, initial_of};
use crate::internal::{KIT_CSS, focus_after_frame, next_id};

const CSS: Asset = asset!("/assets/tool-call-network.css");

/// Ring radii per axis in the 0..1000 space every position uses, and the phase of each ring in
/// degrees. The outer radius leaves room for a node's half-width at the canvas edge.
struct Rings {
    inner: (f64, f64),
    outer: (f64, f64),
    inner_phase: f64,
    outer_phase: f64,
}

const WIDE: Rings = Rings {
    inner: (230.0, 230.0),
    outer: (400.0, 400.0),
    inner_phase: 0.0,
    outer_phase: 0.0,
};

/// Narrow canvas: 1 wide by 1.44 tall, so the y radii are in units of its height. The values
/// keep 80 x 68 px node boxes apart at a 324 px canvas width; a different node size or aspect
/// needs the same derivation again.
const NARROW: Rings = Rings {
    inner: (379.6, 177.9),
    outer: (361.1, 409.3),
    inner_phase: 10.0,
    outer_phase: 30.0,
};

const CENTRE: f64 = 500.0;
const MINUTE_MS: u64 = 60_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeRole {
    Agent,
    Tool,
    User,
}

impl NodeRole {
    fn word(self) -> &'static str {
        match self {
            Self::Agent => "Agent",
            Self::Tool => "Tool",
            Self::User => "Person",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Condition {
    #[default]
    Idle,
    Working,
    Waiting,
    Error,
    Done,
}

impl Condition {
    pub fn word(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Working => "Working",
            Self::Waiting => "Needs you",
            Self::Error => "Failed",
            Self::Done => "Done",
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Working => "working",
            Self::Waiting => "waiting",
            Self::Error => "error",
            Self::Done => "done",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ExchangeResult {
    #[default]
    Pending,
    Ok,
    Error,
}

impl ExchangeResult {
    fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Ok => "ok",
            Self::Error => "error",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Entity {
    pub id: String,
    pub name: String,
    pub node_role: NodeRole,
    pub compact_label: Option<String>,
    pub glyph: Option<String>,
    pub summary_line: Option<String>,
    pub condition: Condition,
    pub activity: Option<String>,
    pub spend: Option<f64>,
    pub is_centre: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Exchange {
    pub id: String,
    pub from_id: String,
    pub to_id: String,
    pub sent_at_ms: u64,
    pub result: ExchangeResult,
    pub caption: Option<String>,
    pub latency_ms: Option<u64>,
}

/// Position of each entity in the 0..1000 square. The centre agent sits in the middle, other
/// agents on the inner ring, and tools and people on the outer ring facing their first linked agent.
pub fn layout(entities: &[Entity], links: &[(String, String)]) -> Vec<(String, f64, f64)> {
    ring_layout(entities, links, &WIDE)
}

fn narrow_layout(entities: &[Entity], links: &[(String, String)]) -> Vec<(String, f64, f64)> {
    ring_layout(entities, links, &NARROW)
}

fn ring_layout(
    entities: &[Entity],
    links: &[(String, String)],
    rings: &Rings,
) -> Vec<(String, f64, f64)> {
    let centre_index = entities
        .iter()
        .position(|e| e.node_role == NodeRole::Agent && e.is_centre)
        .or_else(|| entities.iter().position(|e| e.node_role == NodeRole::Agent));
    let inner: Vec<usize> = entities
        .iter()
        .enumerate()
        .filter(|(i, e)| e.node_role == NodeRole::Agent && Some(*i) != centre_index)
        .map(|(i, _)| i)
        .collect();
    let mut placed: Vec<(String, f64, f64)> = Vec::with_capacity(entities.len());
    let mut angle_of: Vec<(String, f64)> = Vec::new();
    if let Some(c) = centre_index {
        placed.push((entities[c].id.clone(), CENTRE, CENTRE));
    }
    let count = inner.len().max(1) as f64;
    for (slot, &i) in inner.iter().enumerate() {
        let angle = -std::f64::consts::FRAC_PI_2 + std::f64::consts::TAU * slot as f64 / count;
        let drawn = angle + rings.inner_phase.to_radians();
        placed.push((
            entities[i].id.clone(),
            CENTRE + rings.inner.0 * drawn.cos(),
            CENTRE + rings.inner.1 * drawn.sin(),
        ));
        angle_of.push((entities[i].id.clone(), angle));
    }
    let outer: Vec<usize> = entities
        .iter()
        .enumerate()
        .filter(|(_, e)| e.node_role != NodeRole::Agent)
        .map(|(i, _)| i)
        .collect();
    let outer_count = outer.len().max(1) as f64;
    let mut ranked: Vec<(usize, f64)> = outer
        .iter()
        .enumerate()
        .map(|(slot, &i)| {
            let id = &entities[i].id;
            let facing = links.iter().find_map(|(a, b)| {
                if a == id {
                    Some(b)
                } else if b == id {
                    Some(a)
                } else {
                    None
                }
            });
            let angle = facing
                .and_then(|partner| angle_of.iter().find(|(pid, _)| pid == partner))
                .map(|(_, angle)| *angle)
                .unwrap_or(
                    -std::f64::consts::FRAC_PI_2
                        + std::f64::consts::TAU * slot as f64 / outer_count,
                );
            (i, angle)
        })
        .collect();
    ranked.sort_by(|a, b| a.1.total_cmp(&b.1));
    let start = ranked.first().map_or(0.0, |r| r.1);
    let step = std::f64::consts::TAU / outer_count;
    for (k, &(i, _)) in ranked.iter().enumerate() {
        let angle = start + step * k as f64 + rings.outer_phase.to_radians();
        placed.push((
            entities[i].id.clone(),
            CENTRE + rings.outer.0 * angle.cos(),
            CENTRE + rings.outer.1 * angle.sin(),
        ));
    }
    placed
}

/// Exchanges with this entity as either end, in the minute ending at `now_ms`.
pub fn exchanges_last_minute(exchanges: &[Exchange], id: &str, now_ms: u64) -> usize {
    let since = now_ms.saturating_sub(MINUTE_MS);
    exchanges
        .iter()
        .filter(|x| {
            (x.from_id == id || x.to_id == id) && x.sent_at_ms >= since && x.sent_at_ms <= now_ms
        })
        .count()
}

/// Entities linked to `id`, directly or by any exchange.
pub fn neighbourhood(links: &[(String, String)], exchanges: &[Exchange], id: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let pairs = links.iter().map(|(a, b)| (a.as_str(), b.as_str())).chain(
        exchanges
            .iter()
            .map(|x| (x.from_id.as_str(), x.to_id.as_str())),
    );
    for (a, b) in pairs {
        let other = if a == id {
            b
        } else if b == id {
            a
        } else {
            continue;
        };
        if !out.iter().any(|known| known == other) {
            out.push(other.to_string());
        }
    }
    out
}

/// Stroke width for a link: thicker as its recent exchange count rises.
pub fn link_width(recent: usize) -> f64 {
    1.0 + recent.min(6) as f64 * 0.5
}

/// Text equivalent: one line per entity with its condition, its exchanges in the last minute,
/// the entities it contacted and its spend.
pub fn text_summary(entities: &[Entity], exchanges: &[Exchange], now_ms: u64) -> Vec<String> {
    entities
        .iter()
        .map(|e| {
            let count = exchanges_last_minute(exchanges, &e.id, now_ms);
            let mut line = format!(
                "{}: {}, {} in the last minute",
                e.name,
                e.condition.word(),
                exchange_phrase(count)
            );
            let contacts = contacts_last_minute(entities, exchanges, &e.id, now_ms);
            if !contacts.is_empty() {
                line.push_str(&format!("; contacted {contacts}"));
            }
            if let Some(spend) = e.spend {
                line.push_str(&format!("; spend {}", format_usd(spend)));
            }
            line
        })
        .collect()
}

/// Entities `id` exchanged with in the last minute, with counts: `Researcher (2), You (1)`.
fn contacts_last_minute(
    entities: &[Entity],
    exchanges: &[Exchange],
    id: &str,
    now_ms: u64,
) -> String {
    let since = now_ms.saturating_sub(MINUTE_MS);
    let mut counts: Vec<(String, usize)> = Vec::new();
    for x in exchanges
        .iter()
        .filter(|x| x.sent_at_ms >= since && x.sent_at_ms <= now_ms)
    {
        let other = if x.from_id == id {
            &x.to_id
        } else if x.to_id == id {
            &x.from_id
        } else {
            continue;
        };
        let name = entities
            .iter()
            .find(|e| &e.id == other)
            .map_or_else(|| other.clone(), |e| e.name.clone());
        match counts.iter_mut().find(|(known, _)| *known == name) {
            Some((_, count)) => *count += 1,
            None => counts.push((name, 1)),
        }
    }
    counts
        .into_iter()
        .map(|(name, count)| format!("{name} ({count})"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The entity a chip opens: the first one in `condition`.
pub fn first_in_condition(entities: &[Entity], condition: Condition) -> Option<String> {
    entities
        .iter()
        .find(|e| e.condition == condition)
        .map(|e| e.id.clone())
}

/// An entity's latest exchanges, newest first: (exchange id, target name, duration).
pub fn recent_exchanges(
    entities: &[Entity],
    exchanges: &[Exchange],
    id: &str,
    limit: usize,
) -> Vec<(String, String, String)> {
    exchanges
        .iter()
        .rev()
        .filter(|x| x.from_id == id || x.to_id == id)
        .take(limit)
        .map(|x| {
            let other = if x.from_id == id {
                &x.to_id
            } else {
                &x.from_id
            };
            let target = entities
                .iter()
                .find(|e| &e.id == other)
                .map_or_else(|| other.clone(), |e| e.name.clone());
            let duration = match (x.latency_ms, x.result) {
                (Some(ms), _) => format!("{:.1} s", ms as f64 / 1000.0),
                (None, ExchangeResult::Pending) => "pending".to_string(),
                (None, _) => "no reply".to_string(),
            };
            (x.id.clone(), target, duration)
        })
        .collect()
}

/// `1 exchange` or `n exchanges`.
pub fn exchange_phrase(count: usize) -> String {
    if count == 1 {
        "1 exchange".to_string()
    } else {
        format!("{count} exchanges")
    }
}

/// Counts of entities that need the person and that have failed.
pub fn attention_counts(entities: &[Entity]) -> (usize, usize) {
    let waiting = entities
        .iter()
        .filter(|e| e.condition == Condition::Waiting)
        .count();
    let failed = entities
        .iter()
        .filter(|e| e.condition == Condition::Error)
        .count();
    (waiting, failed)
}

/// Accessible name of a node.
pub fn node_name(entity: &Entity, recent: usize) -> String {
    let mut parts = vec![
        entity.name.clone(),
        entity.node_role.word().to_string(),
        entity.condition.word().to_string(),
    ];
    if let Some(activity) = &entity.activity {
        parts.push(activity.clone());
    }
    parts.push(format!("{} in the last minute", exchange_phrase(recent)));
    parts.join(", ")
}

fn percent(v: f64) -> String {
    format!("{:.2}%", v / 10.0)
}

#[derive(Clone, PartialEq, Debug)]
struct NodeView {
    id: String,
    name: String,
    role: &'static str,
    condition: &'static str,
    condition_word: &'static str,
    glyph: String,
    summary: Option<String>,
    style: String,
    aria: String,
    neighbour: bool,
    expanded: bool,
    badge: bool,
}

#[derive(Clone, PartialEq, Debug)]
struct LinkView {
    key: String,
    x1: String,
    y1: String,
    x2: String,
    y2: String,
    nx1: String,
    ny1: String,
    nx2: String,
    ny2: String,
    width: String,
    busy: bool,
    flash: bool,
}

#[derive(Clone, PartialEq, Debug)]
struct PulseView {
    key: String,
    style: String,
    result: &'static str,
    kind: &'static str,
    phase: &'static str,
}

/// Travel endpoints of a pulse as custom properties: `--fx`/`--fy` and `--tx`/`--ty` for the wide
/// canvas, `--nfx`/`--nfy` and `--ntx`/`--nty` for the narrow one.
fn pulse_style(
    from: (f64, f64),
    to: (f64, f64),
    narrow_from: (f64, f64),
    narrow_to: (f64, f64),
) -> String {
    format!(
        "--fx: {}; --fy: {}; --tx: {}; --ty: {}; --nfx: {}; --nfy: {}; --ntx: {}; --nty: {}",
        percent(from.0),
        percent(from.1),
        percent(to.0),
        percent(to.1),
        percent(narrow_from.0),
        percent(narrow_from.1),
        percent(narrow_to.0),
        percent(narrow_to.1),
    )
}

#[component]
pub fn ToolCallNetwork(
    entities: Vec<Entity>,
    #[props(default)] links: Vec<(String, String)>,
    #[props(default)] exchanges: Vec<Exchange>,
    #[props(default)] clock_now_ms: Option<u64>,
    #[props(default)] on_focus_node: Option<EventHandler<Option<Entity>>>,
    #[props(default = "Agent graph".to_string(), into)] heading: String,
    #[props(default)] format_spend: Option<Callback<f64, String>>,
    #[props(default)] class_name: String,
) -> Element {
    let id = use_hook(|| format!("kit-tcn-{}", next_id()));
    let mut selected = use_signal(|| None::<String>);
    let mut focused = use_signal(|| None::<String>);
    let now = clock_now_ms.unwrap_or(0);

    let placed = layout(&entities, &links);
    let narrow_placed = narrow_layout(&entities, &links);
    let position = |key: &str| {
        placed
            .iter()
            .find(|(pid, _, _)| pid == key)
            .map(|(_, x, y)| (*x, *y))
    };
    let narrow_position = |key: &str| {
        narrow_placed
            .iter()
            .find(|(pid, _, _)| pid == key)
            .map(|(_, x, y)| (*x, *y))
    };
    let agents = entities
        .iter()
        .filter(|e| e.node_role == NodeRole::Agent)
        .count();
    let tools = entities
        .iter()
        .filter(|e| e.node_role == NodeRole::Tool)
        .count();
    let per_minute = exchanges
        .iter()
        .filter(|x| x.sent_at_ms + MINUTE_MS >= now && x.sent_at_ms <= now)
        .count();
    let spend_total: f64 = entities.iter().filter_map(|e| e.spend).sum();
    let spend_text = match format_spend {
        Some(format) => format.call(spend_total),
        None => format_usd(spend_total),
    };
    let (waiting, failed) = attention_counts(&entities);
    let focus_ref = focused();
    let highlight: Vec<String> = focus_ref
        .as_deref()
        .map(|f| neighbourhood(&links, &exchanges, f))
        .unwrap_or_default();

    let nodes: Vec<(String, NodeView)> = entities
        .iter()
        .map(|e| {
            let (x, y) = position(&e.id).unwrap_or((CENTRE, CENTRE));
            let (nx, ny) = narrow_position(&e.id).unwrap_or((CENTRE, CENTRE));
            let recent = exchanges_last_minute(&exchanges, &e.id, now);
            (
                e.id.clone(),
                NodeView {
                    id: e.id.clone(),
                    name: e.compact_label.clone().unwrap_or_else(|| e.name.clone()),
                    role: e.node_role.word(),
                    condition: e.condition.as_str(),
                    condition_word: e.condition.word(),
                    glyph: e.glyph.clone().unwrap_or_else(|| initial_of(&e.name)),
                    summary: e.summary_line.clone(),
                    style: format!(
                        "--kit-tcn-x: {}; --kit-tcn-y: {}; --kit-tcn-nx: {}; --kit-tcn-ny: {}; --kit-tcn-hue: {}",
                        percent(x),
                        percent(y),
                        percent(nx),
                        percent(ny),
                        accent_hue(&e.id)
                    ),
                    aria: node_name(e, recent),
                    neighbour: highlight.contains(&e.id),
                    expanded: selected().as_deref() == Some(e.id.as_str()),
                    badge: matches!(
                        e.condition,
                        Condition::Waiting | Condition::Error | Condition::Done
                    ),
                },
            )
        })
        .collect();

    let mut link_pairs: Vec<(String, String)> = links.clone();
    for x in &exchanges {
        let known = link_pairs
            .iter()
            .any(|(a, b)| (a == &x.from_id && b == &x.to_id) || (a == &x.to_id && b == &x.from_id));
        if !known {
            link_pairs.push((x.from_id.clone(), x.to_id.clone()));
        }
    }
    let line_views: Vec<(String, LinkView)> = link_pairs
        .iter()
        .filter_map(|(a, b)| {
            let (x1, y1) = position(a)?;
            let (x2, y2) = position(b)?;
            let (nx1, ny1) = narrow_position(a)?;
            let (nx2, ny2) = narrow_position(b)?;
            let recent = exchanges
                .iter()
                .filter(|x| {
                    (x.from_id == *a && x.to_id == *b) || (x.from_id == *b && x.to_id == *a)
                })
                .filter(|x| x.sent_at_ms + MINUTE_MS >= now)
                .count();
            let key = format!("{a}|{b}");
            Some((
                key.clone(),
                LinkView {
                    key,
                    x1: format!("{x1:.1}"),
                    y1: format!("{y1:.1}"),
                    x2: format!("{x2:.1}"),
                    y2: format!("{y2:.1}"),
                    nx1: format!("{nx1:.1}"),
                    ny1: format!("{ny1:.1}"),
                    nx2: format!("{nx2:.1}"),
                    ny2: format!("{ny2:.1}"),
                    width: format!("{:.1}", link_width(recent)),
                    busy: recent > 0,
                    flash: exchanges.iter().any(|x| {
                        ((x.from_id == *a && x.to_id == *b) || (x.from_id == *b && x.to_id == *a))
                            && x.result == ExchangeResult::Error
                            && x.sent_at_ms + MINUTE_MS >= now
                    }),
                },
            ))
        })
        .collect();

    let mut pulses: Vec<(String, PulseView)> = Vec::new();
    for x in &exchanges {
        let (Some(from), Some(to), Some(narrow_from), Some(narrow_to)) = (
            position(&x.from_id),
            position(&x.to_id),
            narrow_position(&x.from_id),
            narrow_position(&x.to_id),
        ) else {
            continue;
        };
        let to_person = entities
            .iter()
            .any(|e| e.id == x.to_id && e.node_role == NodeRole::User);
        let outbound_kind = if x.result == ExchangeResult::Pending && to_person {
            "waiting"
        } else {
            "request"
        };
        let inbound_kind = if x.result == ExchangeResult::Error {
            "error"
        } else {
            "reply"
        };
        pulses.push((
            format!("{}-out", x.id),
            PulseView {
                key: format!("{}-out", x.id),
                style: pulse_style(from, to, narrow_from, narrow_to),
                result: x.result.as_str(),
                kind: outbound_kind,
                phase: "out",
            },
        ));
        if x.result != ExchangeResult::Pending {
            pulses.push((
                format!("{}-back", x.id),
                PulseView {
                    key: format!("{}-back", x.id),
                    style: pulse_style(to, from, narrow_to, narrow_from),
                    result: x.result.as_str(),
                    kind: inbound_kind,
                    phase: "back",
                },
            ));
        }
    }

    let selected_entity = selected().and_then(|key| entities.iter().find(|e| e.id == key).cloned());
    let card_recent: Vec<(String, String, String)> = selected_entity
        .as_ref()
        .map(|entity| recent_exchanges(&entities, &exchanges, &entity.id, 3))
        .unwrap_or_default();
    let card_spend = selected_entity
        .as_ref()
        .and_then(|e| e.spend)
        .map(|amount| format_usd(amount))
        .unwrap_or_default();
    let card_name = selected_entity
        .as_ref()
        .map(|e| e.name.clone())
        .unwrap_or_default();
    let card_activity = selected_entity.as_ref().and_then(|e| e.activity.clone());
    let card_condition = selected_entity
        .as_ref()
        .map(|e| e.condition.word())
        .unwrap_or_default();
    let card_id = format!("{id}-card");
    let close_id = format!("{id}-close");
    let text_lines = text_summary(&entities, &exchanges, now);
    let agent_count = format!("{agents} agents");
    let tool_count = format!("{tools} tools");
    let minute_count = format!("{per_minute} exchanges / min");
    let attention_text = format!("{waiting} needs you · {failed} failed");
    let live_text = attention_text.clone();
    let class = format!("kit-tcn {class_name}");
    let heading_id = format!("{id}-heading");
    let on_focus = on_focus_node;
    let entities_by_key = entities.clone();
    let notify = Callback::new(move |next: Option<String>| {
        if let Some(handler) = &on_focus {
            let entity = next.and_then(|k| entities_by_key.iter().find(|e| e.id == k).cloned());
            handler.call(entity);
        }
    });
    let entity_for_close = selected_entity.clone();
    let first_waiting = first_in_condition(&entities, Condition::Waiting);
    let first_failed = first_in_condition(&entities, Condition::Error);
    let open_node = Callback::new(move |target: Option<String>| {
        selected.set(target.clone());
        notify.call(target);
    });

    let narrow_lines = line_views.clone();
    let legend = [
        ("request", "Request"),
        ("reply", "Reply"),
        ("waiting", Condition::Waiting.word()),
        ("error", Condition::Error.word()),
    ];
    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section { class: "{class}", "aria-labelledby": "{heading_id}",
            header { class: "kit-tcn__head",
                h3 { id: "{heading_id}", class: "kit-tcn__heading", {heading} }
                span { class: "kit-tcn__stat", {agent_count} }
                span { class: "kit-tcn__stat", {tool_count} }
                span { class: "kit-tcn__stat", {minute_count} }
                span { class: "kit-tcn__spend", {spend_text} }
                if waiting > 0 {
                    button {
                        class: "kit-tcn__chip",
                        r#type: "button",
                        "data-tone": "waiting",
                        onclick: move |_| open_node.call(first_waiting.clone()),
                        "Needs you {waiting}"
                    }
                }
                if failed > 0 {
                    button {
                        class: "kit-tcn__chip",
                        r#type: "button",
                        "data-tone": "error",
                        onclick: move |_| open_node.call(first_failed.clone()),
                        "Failed {failed}"
                    }
                }
            }
            span { class: "kit-tcn__live", role: "status", "aria-live": "polite", {live_text} }
            div { class: "kit-tcn__canvas",
                svg {
                    class: "kit-tcn__links",
                    view_box: "0 0 1000 1000",
                    preserve_aspect_ratio: "none",
                    "aria-hidden": "true",
                    for (key, link) in line_views {
                        line {
                            key: "{key}",
                            x1: link.x1,
                            y1: link.y1,
                            x2: link.x2,
                            y2: link.y2,
                            "stroke-width": link.width,
                            "data-busy": link.busy.then_some("true"),
                            "data-flash": link.flash.then_some("true"),
                        }
                    }
                }
                svg {
                    class: "kit-tcn__links kit-tcn__links--narrow",
                    view_box: "0 0 1000 1000",
                    preserve_aspect_ratio: "none",
                    "aria-hidden": "true",
                    for (key, link) in narrow_lines {
                        line {
                            key: "{key}",
                            x1: link.nx1,
                            y1: link.ny1,
                            x2: link.nx2,
                            y2: link.ny2,
                            "stroke-width": link.width,
                            "data-busy": link.busy.then_some("true"),
                            "data-flash": link.flash.then_some("true"),
                        }
                    }
                }
                for (key, pulse) in pulses {
                    span {
                        key: "{key}",
                        class: "kit-tcn__pulse",
                        style: pulse.style,
                        "data-result": pulse.result,
                        "data-kind": pulse.kind,
                        "data-phase": pulse.phase,
                    }
                }
                for (key, node) in nodes {
                    button {
                        key: "{key}",
                        id: format!("{id}-node-{}", node.id),
                        class: "kit-tcn__node",
                        r#type: "button",
                        style: node.style,
                        "data-condition": node.condition,
                        "data-neighbour": node.neighbour.then_some("true"),
                        "aria-expanded": if node.expanded { "true" } else { "false" },
                        "aria-label": node.aria,
                        onfocus: {
                            let key = node.id.clone();
                            move |_| focused.set(Some(key.clone()))
                        },
                        onblur: move |_| focused.set(None),
                        onclick: {
                            let key = node.id.clone();
                            move |_| {
                                let next = if selected().as_deref() == Some(key.as_str()) { None } else { Some(key.clone()) };
                                selected.set(next.clone());
                                notify.call(next);
                            }
                        },
                        span { class: "kit-tcn__glyph", "aria-hidden": "true", {node.glyph.clone()} }
                        span { class: "kit-tcn__name", {node.name.clone()} }
                        span { class: "kit-tcn__role", {node.role} }
                        if node.badge {
                            span { class: "kit-tcn__badge", "aria-hidden": "true", {node.condition_word} }
                        }
                        if let Some(summary) = node.summary.clone() {
                            span { class: "kit-tcn__summary", {summary} }
                        }
                    }
                }
            }
            ul { class: "kit-tcn__legend", "aria-label": "Exchange kinds",
                for (kind, label) in legend {
                    li { key: "{kind}", class: "kit-tcn__legend-item",
                        span { class: "kit-tcn__mark", "data-kind": kind, "aria-hidden": "true" }
                        span { class: "kit-tcn__legend-label", {label} }
                    }
                }
            }
            if let Some(entity) = selected_entity {
                div {
                    id: "{card_id}",
                    class: "kit-tcn__card",
                    role: "dialog",
                    "aria-label": "{card_name}",
                    onkeydown: move |event: KeyboardEvent| {
                        if event.key() == Key::Escape {
                            selected.set(None);
                            if let Some(handler) = &on_focus {
                                handler.call(None);
                            }
                            focus_after_frame(&format!("{id}-node-{}", entity_for_close.as_ref().map(|e| e.id.clone()).unwrap_or_default()));
                        }
                    },
                    header { class: "kit-tcn__card-head",
                        span { class: "kit-tcn__card-name", {card_name.clone()} }
                        span { class: "kit-tcn__card-role", {entity.node_role.word()} }
                        span { class: "kit-tcn__card-condition", "data-condition": entity.condition.as_str(), {card_condition} }
                        button {
                            id: "{close_id}",
                            class: "kit-tcn__close",
                            r#type: "button",
                            "aria-label": "Close",
                            onmounted: move |event: MountedEvent| {
                                let node = event.data();
                                spawn(async move {
                                    let _ = node.set_focus(true).await;
                                });
                            },
                            onclick: move |_| {
                                selected.set(None);
                                if let Some(handler) = &on_focus {
                                    handler.call(None);
                                }
                            },
                            "×"
                        }
                    }
                    if let Some(activity) = card_activity {
                        p { class: "kit-tcn__activity", {activity} }
                    }
                    ul { class: "kit-tcn__recent",
                        for (index, (exchange_key, target, latency)) in card_recent.into_iter().enumerate() {
                            li { key: "{exchange_key}-{index}",
                                span { {target} }
                                span { class: "kit-tcn__latency", {latency} }
                            }
                        }
                    }
                    if !card_spend.is_empty() {
                        p { class: "kit-tcn__spend-line", {card_spend} }
                    }
                }
            }
            ul { class: "kit-tcn__sr", "aria-label": "Graph as text",
                for (index, line) in text_lines.into_iter().enumerate() {
                    li { key: "{index}", {line} }
                }
            }
        }
    }
}
