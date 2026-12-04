//! Guarded decision flow: one event at a time, from the model's typed choice through plain-code rules to the
//! action or the review it reaches.
//!
//! Design choice: the acts-alone threshold is the first line of the rules station, computed from the threshold,
//! so a `LoopRule` predicate sees only its event.
//! Design choice: a decision's `choice` is an option id. It must be a key of `scores` and either an action id or
//! `"review"`. `validate_events` rejects anything else, and the flow renders that error in place of the flow.
//! Design choice: info cards are small panels over a transparent scrim, not `rv2_affect::dialog`, whose backdrop
//! dims the page. A press on the scrim is the outside-click close.
//! Design choice: a destination's count is its base count plus one while the current event routes there.
//! Design choice: the autoplay timer reads the event and rule counts at mount, so a host that changes either
//! remounts the flow.
//! Not implemented: truncated text reveals in full on hover only; keyboard focus shows no tooltip.
//! Browser checks: autoplay settles each event in order and wraps to the first; the pager, the pause control and
//! the threshold keys; card focus, Esc and scrim close; four stations in one row at 56rem and stacked below it;
//! reduced motion stops every animation.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, focus_after_frame, next_id, sleep};

const CSS: Asset = asset!("/assets/guarded-decision-flow.css");

const DEFAULT_THRESHOLD: f64 = 0.85;
const THRESHOLD_MIN: f64 = 0.50;
const THRESHOLD_MAX: f64 = 0.95;
const THRESHOLD_STEP: f64 = 0.05;
const REVIEW_ID: &str = "review";
const REVIEW_LABEL: &str = "Human review";
const TICK_MS: u32 = 450;
const HOLD_TICKS: u8 = 6;
const EPSILON: f64 = 1e-9;
const COMPACT_COUNT_FROM: u64 = 10_000;

/// A label and value pair, used for event chips and for rule operands.
#[derive(Clone, Debug, PartialEq)]
pub struct EventField {
    pub label: String,
    pub value: String,
}

/// One option the model weighed. `id` is the key of `Decision::scores`; `label` is its name on the bar.
#[derive(Clone, Debug, PartialEq)]
pub struct OptionScore {
    pub id: String,
    pub label: String,
    pub score: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Decision {
    pub choice: String,
    pub scores: Vec<OptionScore>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LoopEvent {
    pub id: String,
    pub title: String,
    pub text: Option<String>,
    pub source: Option<String>,
    pub fields: Vec<EventField>,
    pub decision: Decision,
    pub outcome: Option<String>,
}

/// A destination a decision can reach. `count` is how many items already went there.
#[derive(Clone, Debug, PartialEq)]
pub struct LoopAction {
    pub id: String,
    pub label: String,
    pub via: Option<String>,
    pub logo: Option<String>,
    pub count: Option<u64>,
}

/// A plain-code guard. `test` is the source of truth; `code` is its written form. `operands` lists the values the
/// test read, shown beside the rule's status word.
#[derive(Clone, Debug, PartialEq)]
pub struct LoopRule {
    pub id: String,
    pub code: String,
    pub why: Option<String>,
    pub test: fn(&LoopEvent) -> bool,
    pub operands: fn(&LoopEvent) -> Vec<EventField>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelDetail {
    pub label: String,
    pub value: String,
    pub icon: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DecisionModel {
    pub id: String,
    pub name: String,
    pub subtitle: Option<String>,
    pub details: Vec<ModelDetail>,
}

/// Destination taken when a rule fails. Its label defaults to "Human review".
#[derive(Clone, Debug, PartialEq)]
pub struct ReviewDest {
    pub label: String,
    pub via: Option<String>,
    pub count: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    Action(String),
    Review,
}

impl Route {
    /// The id `onRoute` receives: an action id, or `"review"`.
    pub fn id(&self) -> &str {
        match self {
            Self::Action(id) => id,
            Self::Review => REVIEW_ID,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Holds,
    Fails,
    NotChecked,
}

/// Clamps to the 0.50 to 0.95 range and rounds to two places, so repeated steps do not drift.
pub fn clamp_threshold(value: f64) -> f64 {
    (value.clamp(THRESHOLD_MIN, THRESHOLD_MAX) * 100.0).round() / 100.0
}

/// One increment up (`direction` > 0) or down, clamped.
pub fn step_threshold(value: f64, direction: i8) -> f64 {
    clamp_threshold(value + f64::from(direction) * THRESHOLD_STEP)
}

/// Score of the chosen option; 0 when the choice is not scored (rejected by `validate_events` before rendering).
pub fn chosen_score(event: &LoopEvent) -> f64 {
    chosen_option(event).map_or(0.0, |option| option.score)
}

pub fn chosen_option(event: &LoopEvent) -> Option<&OptionScore> {
    event
        .decision
        .scores
        .iter()
        .find(|option| option.id == event.decision.choice)
}

/// Each check in order: the acts-alone threshold, then every rule. The first failing check makes the rest
/// `NotChecked`.
pub fn checks(event: &LoopEvent, threshold: f64, rules: &[LoopRule]) -> Vec<Check> {
    let threshold_holds = chosen_score(event) + EPSILON >= threshold;
    let first = if threshold_holds {
        Check::Holds
    } else {
        Check::Fails
    };
    let mut failed = first == Check::Fails;
    let mut out = Vec::with_capacity(rules.len() + 1);
    out.push(first);
    for rule in rules {
        let check = if failed {
            Check::NotChecked
        } else if (rule.test)(event) {
            Check::Holds
        } else {
            Check::Fails
        };
        failed |= check == Check::Fails;
        out.push(check);
    }
    out
}

/// Where the event goes at this threshold. A choice of `"review"` always goes to review.
pub fn route(event: &LoopEvent, threshold: f64, rules: &[LoopRule]) -> Route {
    if event.decision.choice == REVIEW_ID {
        return Route::Review;
    }
    if checks(event, threshold, rules)
        .iter()
        .all(|check| *check == Check::Holds)
    {
        Route::Action(event.decision.choice.clone())
    } else {
        Route::Review
    }
}

pub fn destination_label(route: &Route, actions: &[LoopAction], review_label: &str) -> String {
    match route {
        Route::Action(id) => actions
            .iter()
            .find(|action| action.id == *id)
            .map_or_else(|| id.clone(), |action| action.label.clone()),
        Route::Review => review_label.to_string(),
    }
}

/// Where the choice names, whatever the rules decide.
pub fn choice_destination(event: &LoopEvent, actions: &[LoopAction], review_label: &str) -> String {
    if event.decision.choice == REVIEW_ID {
        review_label.to_string()
    } else {
        destination_label(
            &Route::Action(event.decision.choice.clone()),
            actions,
            review_label,
        )
    }
}

/// Events routed to an action rather than review.
pub fn automatic_count(events: &[LoopEvent], threshold: f64, rules: &[LoopRule]) -> usize {
    events
        .iter()
        .filter(|event| matches!(route(event, threshold, rules), Route::Action(_)))
        .count()
}

/// (matched, recorded): events with an outcome whose text names the destination they reached.
pub fn outcome_hits(
    events: &[LoopEvent],
    threshold: f64,
    rules: &[LoopRule],
    actions: &[LoopAction],
    review_label: &str,
) -> (usize, usize) {
    events
        .iter()
        .filter_map(|event| {
            event.outcome.as_deref().map(|outcome| {
                let reached =
                    destination_label(&route(event, threshold, rules), actions, review_label);
                outcome.eq_ignore_ascii_case(&reached)
            })
        })
        .fold((0, 0), |(hits, total), matched| {
            (hits + usize::from(matched), total + 1)
        })
}

/// Rejects a decision the flow cannot show: a choice that is not scored, a choice that is neither an action nor
/// `"review"`, a score outside 0 to 1, or a choice that is not the highest score.
pub fn validate_events(events: &[LoopEvent], actions: &[LoopAction]) -> Result<(), String> {
    for event in events {
        let decision = &event.decision;
        let title = &event.title;
        if let Some(bad) = decision
            .scores
            .iter()
            .find(|option| !(0.0..=1.0).contains(&option.score))
        {
            return Err(format!(
                "Event \"{title}\": score for \"{}\" is outside 0 to 1.",
                bad.id
            ));
        }
        if chosen_option(event).is_none() {
            return Err(format!(
                "Event \"{title}\": choice \"{}\" is not among the scored options.",
                decision.choice
            ));
        }
        if decision.choice != REVIEW_ID
            && !actions.iter().any(|action| action.id == decision.choice)
        {
            return Err(format!(
                "Event \"{title}\": choice \"{}\" is not an action or \"review\".",
                decision.choice
            ));
        }
        let top = decision
            .scores
            .iter()
            .map(|option| option.score)
            .fold(f64::MIN, f64::max);
        if chosen_score(event) < top {
            return Err(format!(
                "Event \"{title}\": choice \"{}\" is not the highest score.",
                decision.choice
            ));
        }
    }
    Ok(())
}

/// Two-decimal score text.
pub fn format_score(score: f64) -> String {
    format!("{score:.2}")
}

/// Counts with grouping up to `COMPACT_COUNT_FROM`, then one decimal and a unit letter.
pub fn format_count(count: u64) -> String {
    if count >= 1_000_000 {
        format!("{:.1}M", count as f64 / 1_000_000.0)
    } else if count >= COMPACT_COUNT_FROM {
        format!("{:.1}K", count as f64 / 1_000.0)
    } else {
        group_digits(count)
    }
}

fn group_digits(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Status word, status key and glyph for one rule line. The word is always shown, so state is never colour alone.
fn rule_state(check: Option<Check>, settled: bool) -> (&'static str, &'static str, &'static str) {
    match (check, settled) {
        (Some(Check::Holds), true) => ("Holds", "holds", "✓"),
        (Some(Check::Fails), true) => ("Fails", "fails", "✕"),
        (Some(Check::NotChecked), true) => ("Not checked", "not-checked", "–"),
        _ => ("Waiting", "waiting", "…"),
    }
}

#[derive(Clone, Debug, PartialEq)]
struct RuleLine {
    key: String,
    cond: &'static str,
    code: String,
    why: Option<String>,
    operands: Vec<EventField>,
    word: &'static str,
    state: &'static str,
    glyph: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
struct CardRow {
    label: String,
    value: String,
    icon: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct ActionRow {
    key: String,
    toggle_key: String,
    label: String,
    via: Option<String>,
    logo: Option<String>,
    count_text: String,
    marked: bool,
    open: bool,
    opener: String,
    rows: Vec<CardRow>,
}

#[derive(Clone, Debug, PartialEq)]
struct Bar {
    key: String,
    text: String,
    pct: String,
    chosen: bool,
}

fn card_id(base: &str, key: &str) -> String {
    format!("{base}-card-{key}")
}

fn opener_id(base: &str, key: &str) -> String {
    format!("{base}-info-{key}")
}

fn card_rows(via: Option<&str>, count: &str) -> Vec<CardRow> {
    let mut rows = Vec::new();
    if let Some(via) = via {
        rows.push(CardRow {
            label: "Via".to_string(),
            value: via.to_string(),
            icon: None,
        });
    }
    rows.push(CardRow {
        label: "Count".to_string(),
        value: count.to_string(),
        icon: None,
    });
    rows
}

/// `false` when the viewer asked for reduced motion; `None` with no browser.
fn prefers_motion() -> Option<bool> {
    #[cfg(target_arch = "wasm32")]
    return {
        let query = web_sys::window()?
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()??;
        Some(!query.matches())
    };
    #[cfg(not(target_arch = "wasm32"))]
    None
}

/// Routes `events[index]` to `on_route`, if both exist.
fn notify(
    on_route: Option<EventHandler<(LoopEvent, String)>>,
    events: &[LoopEvent],
    rules: &[LoopRule],
    index: usize,
    threshold: f64,
) {
    let (Some(handler), Some(event)) = (on_route, events.get(index)) else {
        return;
    };
    let destination = route(event, threshold, rules).id().to_string();
    handler.call((event.clone(), destination));
}

/// A card of details anchored to its opener. Focus moves to its first row once mounted; Esc closes it.
fn info_card(
    base: &str,
    key: &str,
    title: &str,
    rows: &[CardRow],
    close: EventHandler<String>,
) -> Element {
    let id = card_id(base, key);
    let title_id = format!("{id}-title");
    let focus_target = if rows.is_empty() {
        title_id.clone()
    } else {
        format!("{id}-row-0")
    };
    let escape_key = key.to_string();
    let button_key = key.to_string();
    rsx! {
        div { id: "{id}", class: "kit-gdf__card", role: "dialog", "aria-labelledby": "{title_id}",
            onmounted: move |_| focus_after_frame(&focus_target),
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape {
                    event.prevent_default();
                    close.call(escape_key.clone());
                }
            },
            h3 { id: "{title_id}", class: "kit-gdf__card-title", tabindex: "-1", "{title}" }
            dl { class: "kit-gdf__card-list",
                for (i, row) in rows.iter().enumerate() {
                    div { key: "{i}", id: "{id}-row-{i}", class: "kit-gdf__card-row", tabindex: "-1",
                        dt {
                            if let Some(icon) = row.icon.clone() {
                                span { class: "kit-gdf__card-icon", "aria-hidden": "true", "{icon}" }
                            }
                            "{row.label}"
                        }
                        dd { "{row.value}" }
                    }
                }
            }
            button {
                r#type: "button",
                class: "kit-gdf__btn kit-gdf__card-close",
                onclick: move |_| close.call(button_key.clone()),
                "Close"
            }
        }
    }
}

/// The decision flow. Input, model, rules and actions read left to right when the container is wide enough and
/// stack in that order below it.
#[component]
pub fn GuardedDecisionFlow(
    events: Vec<LoopEvent>,
    actions: Vec<LoopAction>,
    rules: Vec<LoopRule>,
    model: DecisionModel,
    #[props(default)] review: Option<ReviewDest>,
    #[props(default)] threshold: Option<f64>,
    #[props(default = DEFAULT_THRESHOLD)] default_threshold: f64,
    #[props(default)] on_threshold_change: Option<EventHandler<f64>>,
    #[props(default = true)] auto_play: bool,
    #[props(default)] on_route: Option<EventHandler<(LoopEvent, String)>>,
    #[props(default)] extra_class: String,
) -> Element {
    let base = use_hook(|| format!("kit-gdf-{}", next_id()));
    let class = class_list("kit-gdf", &extra_class);
    let review = review.unwrap_or_else(|| ReviewDest {
        label: REVIEW_LABEL.to_string(),
        via: None,
        count: None,
    });
    let total = events.len();
    // Steps: 0 input entering, 1 decision arrived, 2 threshold settled, 3.. one per rule, then routed.
    let final_step = 3 + rules.len();

    let mut internal_threshold = use_signal(|| clamp_threshold(default_threshold));
    let mut live_threshold = use_signal(|| clamp_threshold(threshold.unwrap_or(default_threshold)));
    let mut index = use_signal(|| 0_usize);
    let mut paused = use_signal(|| !auto_play);
    let mut step = use_signal(|| {
        if cfg!(target_arch = "wasm32") {
            0
        } else {
            final_step
        }
    });
    let mut motion = use_signal(|| true);
    let mut open = use_signal(|| None::<String>);

    let timer_events = events.clone();
    let timer_rules = rules.clone();
    use_hook(move || {
        if !cfg!(target_arch = "wasm32") || total == 0 {
            return;
        }
        spawn(async move {
            if let Some(allowed) = prefers_motion() {
                motion.set(allowed);
            }
            let mut held = 0_u8;
            loop {
                sleep(TICK_MS).await;
                if paused() {
                    held = 0;
                    continue;
                }
                if step() < final_step {
                    let next = if motion() { step() + 1 } else { final_step };
                    step.set(next);
                    if next == final_step {
                        notify(
                            on_route,
                            &timer_events,
                            &timer_rules,
                            index(),
                            live_threshold(),
                        );
                    }
                    continue;
                }
                held += 1;
                if held < HOLD_TICKS || total < 2 {
                    continue;
                }
                held = 0;
                let current = index();
                let next = if current + 1 < total {
                    current + 1
                } else if auto_play {
                    0
                } else {
                    paused.set(true);
                    continue;
                };
                index.set(next);
                if motion() {
                    step.set(0);
                } else {
                    step.set(final_step);
                    notify(
                        on_route,
                        &timer_events,
                        &timer_rules,
                        next,
                        live_threshold(),
                    );
                }
            }
        });
    });

    let current_threshold = clamp_threshold(threshold.unwrap_or_else(|| internal_threshold()));

    if let Err(message) = validate_events(&events, &actions) {
        return rsx! {
            document::Link { rel: "stylesheet", href: KIT_CSS }
            document::Link { rel: "stylesheet", href: CSS }
            section { class: "{class} kit-gdf--error", role: "alert", "{message}" }
        };
    }

    let nav = Rc::new((events.clone(), rules.clone()));
    let nav_go = nav.clone();
    let nav_nudge = nav.clone();
    let go_to = EventHandler::new(move |to: usize| {
        let (evs, rls) = &*nav_go;
        index.set(to);
        paused.set(true);
        step.set(final_step);
        notify(on_route, evs, rls, to, current_threshold);
    });
    let nudge = EventHandler::new(move |direction: i8| {
        let next = step_threshold(current_threshold, direction);
        if next == current_threshold {
            return;
        }
        if threshold.is_none() {
            internal_threshold.set(next);
        }
        live_threshold.set(next);
        if step() >= 2 {
            if motion() {
                step.set(1);
            } else {
                step.set(final_step);
                let (evs, rls) = &*nav_nudge;
                notify(on_route, evs, rls, index(), next);
            }
        }
        if let Some(handler) = on_threshold_change {
            handler.call(next);
        }
    });
    let base_close = base.clone();
    let close = EventHandler::new(move |key: String| {
        open.set(None);
        focus_after_frame(&opener_id(&base_close, &key));
    });
    let toggle = EventHandler::new(move |key: String| {
        if open() == Some(key.clone()) {
            open.set(None);
        } else {
            open.set(Some(key));
        }
    });

    let index_now = index().min(total.saturating_sub(1));
    let event = events.get(index_now).cloned();
    let current_step = step();
    let is_paused = paused();
    let event_checks = event
        .as_ref()
        .map_or_else(Vec::new, |e| checks(e, current_threshold, &rules));
    let event_route = event.as_ref().map(|e| route(e, current_threshold, &rules));
    let routed_now = event_route.clone().filter(|_| current_step >= final_step);
    let chosen = event.as_ref().and_then(|e| chosen_option(e).cloned());
    let chosen_label = chosen
        .as_ref()
        .map_or_else(String::new, |c| c.label.clone());
    let output_word = match (&event, &chosen) {
        (None, _) => "No decision".to_string(),
        (Some(_), Some(option)) if current_step >= 1 => option.label.clone(),
        _ => "Deciding".to_string(),
    };
    let bars: Vec<Bar> = event.as_ref().map_or_else(Vec::new, |e| {
        let shown = current_step >= 1;
        e.decision
            .scores
            .iter()
            .map(|option| Bar {
                key: option.id.clone(),
                text: format!("{} {}", option.label, format_score(option.score)),
                pct: if shown {
                    format!("{:.1}%", option.score * 100.0)
                } else {
                    "0%".to_string()
                },
                chosen: shown && option.id == e.decision.choice,
            })
            .collect()
    });

    let mut rule_lines = Vec::with_capacity(rules.len() + 1);
    let threshold_operands = event.as_ref().map_or_else(Vec::new, |e| {
        vec![
            EventField {
                label: "Score".to_string(),
                value: format_score(chosen_score(e)),
            },
            EventField {
                label: "Threshold".to_string(),
                value: format_score(current_threshold),
            },
        ]
    });
    let (word, state, glyph) = rule_state(event_checks.first().copied(), current_step >= 2);
    rule_lines.push(RuleLine {
        key: "threshold".to_string(),
        cond: "If",
        code: "chosen score at or above the threshold".to_string(),
        why: None,
        operands: threshold_operands,
        word,
        state,
        glyph,
    });
    for (i, rule) in rules.iter().enumerate() {
        let (word, state, glyph) =
            rule_state(event_checks.get(i + 1).copied(), current_step >= 3 + i);
        rule_lines.push(RuleLine {
            key: rule.id.clone(),
            cond: "And",
            code: rule.code.clone(),
            why: rule.why.clone(),
            operands: event.as_ref().map_or_else(Vec::new, |e| (rule.operands)(e)),
            word,
            state,
            glyph,
        });
    }

    let review_label = review.label.clone();
    let review_marked = matches!(routed_now, Some(Route::Review));
    let mut action_rows: Vec<ActionRow> = actions
        .iter()
        .enumerate()
        .map(|(i, action)| {
            let marked = matches!(&routed_now, Some(Route::Action(id)) if *id == action.id);
            let count = action.count.unwrap_or(0) + u64::from(marked);
            let count_text = format_count(count);
            let key = format!("action-{i}");
            ActionRow {
                open: open().as_deref() == Some(key.as_str()),
                opener: opener_id(&base, &key),
                toggle_key: key.clone(),
                key,
                label: action.label.clone(),
                via: action.via.clone(),
                logo: action.logo.clone(),
                marked,
                rows: card_rows(action.via.as_deref(), &count_text),
                count_text,
            }
        })
        .collect();
    let review_count = review.count.unwrap_or(0) + u64::from(review_marked);
    let review_count_text = format_count(review_count);
    let review_row = ActionRow {
        key: "review".to_string(),
        toggle_key: "review".to_string(),
        label: review_label.clone(),
        via: review.via.clone(),
        logo: None,
        count_text: review_count_text.clone(),
        marked: review_marked,
        open: open().as_deref() == Some("review"),
        opener: opener_id(&base, "review"),
        rows: card_rows(review.via.as_deref(), &review_count_text),
    };
    action_rows.push(review_row);

    let model_key = "model".to_string();
    let model_open = open().as_deref() == Some("model");
    let model_card_rows: Vec<CardRow> = model
        .details
        .iter()
        .map(|detail| CardRow {
            label: detail.label.clone(),
            value: detail.value.clone(),
            icon: detail.icon.clone(),
        })
        .collect();
    let (hits, outcomes) =
        outcome_hits(&events, current_threshold, &rules, &actions, &review_label);
    let automatic = automatic_count(&events, current_threshold, &rules);
    let then_label = event.as_ref().map_or_else(
        || "—".to_string(),
        |e| choice_destination(e, &actions, &review_label),
    );
    let announcement = match (&event, &routed_now) {
        (Some(e), Some(reached)) => format!(
            "{}: {} at {} → {}",
            e.title,
            chosen_label,
            format_score(chosen_score(e)),
            destination_label(reached, &actions, &review_label)
        ),
        _ => String::new(),
    };
    let lit_input = event.is_some() && current_step == 0;
    let lit_model = event.is_some() && current_step == 1;
    let lit_actions = event.is_some() && current_step == final_step;
    let scrim_key = open().unwrap_or_default();
    let has_card = !scrim_key.is_empty();
    let at_min = current_threshold <= THRESHOLD_MIN + EPSILON;
    let at_max = current_threshold >= THRESHOLD_MAX - EPSILON;
    let model_mark: String = model.name.chars().take(1).collect();
    let model_card_id = card_id(&base, &model_key);
    let model_opener = opener_id(&base, &model_key);
    let model_title = model.name.clone();
    let action_list = action_rows.clone();

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section { class: "{class}", role: "region", "aria-label": "Decision flow",
            if has_card {
                div { class: "kit-gdf__scrim", "aria-hidden": "true",
                    onclick: move |_| close.call(scrim_key.clone()),
                }
            }
            div { class: "kit-gdf__stations",
                div { class: "kit-gdf__grid",
                div { class: "kit-gdf__station kit-gdf__input", role: "group", "aria-label": "Input",
                    for ev in event.clone() {
                        div { key: "{ev.id}", class: "kit-gdf__body",
                            div { class: "kit-gdf__input-head",
                                if let Some(source) = ev.source.clone() {
                                    span { class: "kit-gdf__source", "{source}" }
                                }
                                h3 { class: "kit-gdf__event-title", title: "{ev.title}", "{ev.title}" }
                            }
                            if let Some(text) = ev.text.clone() {
                                p { class: "kit-gdf__text", "{text}" }
                            }
                            if !ev.fields.is_empty() {
                                ul { class: "kit-gdf__chips", "aria-label": "Event fields",
                                    for field in ev.fields.iter() {
                                        li { key: "{field.label}", class: "kit-gdf__chip", "{field.label}: {field.value}" }
                                    }
                                }
                            }
                        }
                    }
                    if total == 0 {
                        p { class: "kit-gdf__empty", "No events to decide yet." }
                    }
                    if total > 1 {
                        div { class: "kit-gdf__pager",
                            button {
                                r#type: "button",
                                class: "kit-gdf__btn",
                                "aria-label": "Previous event",
                                "aria-disabled": if index_now == 0 { "true" } else { "false" },
                                onclick: move |_| go_to.call(index_now.saturating_sub(1)),
                                "‹"
                            }
                            span { class: "kit-gdf__count", "aria-hidden": "true", "{index_now + 1} / {total}" }
                            span { class: "kit-sr", "{index_now + 1} of {total}" }
                            button {
                                r#type: "button",
                                class: "kit-gdf__btn",
                                "aria-label": "Next event",
                                "aria-disabled": if index_now + 1 >= total { "true" } else { "false" },
                                onclick: move |_| go_to.call((index_now + 1).min(total.saturating_sub(1))),
                                "›"
                            }
                            button {
                                r#type: "button",
                                class: "kit-gdf__btn kit-gdf__pause",
                                "aria-label": "Automatic advance",
                                "aria-pressed": if is_paused { "false" } else { "true" },
                                onclick: move |_| paused.set(!is_paused),
                                if is_paused { "Play" } else { "Pause" }
                            }
                        }
                    }
                }
                span { class: "kit-gdf__link", "aria-hidden": "true", "data-lit": lit_input.then_some("true") }
                div { class: "kit-gdf__station kit-gdf__model", role: "group", "aria-label": "Model",
                    for ev in event.clone() {
                        span { key: "{ev.id}", class: "kit-gdf__pulse", "aria-hidden": "true" }
                    }
                    div { class: "kit-gdf__head",
                        span { class: "kit-gdf__mark", "data-model": "{model.id}", "aria-hidden": "true", "{model_mark}" }
                        div { class: "kit-gdf__head-text",
                            span { class: "kit-gdf__name", title: "{model_title}", "{model_title}" }
                            if let Some(subtitle) = model.subtitle.clone() {
                                span { class: "kit-gdf__meta", "{subtitle}" }
                            }
                        }
                        button {
                            id: "{model_opener}",
                            r#type: "button",
                            class: "kit-gdf__info",
                            "aria-label": "Model details",
                            "aria-expanded": if model_open { "true" } else { "false" },
                            "aria-controls": model_open.then(|| model_card_id.clone()),
                            onclick: move |_| toggle.call("model".to_string()),
                            "i"
                        }
                    }
                    div { class: "kit-gdf__typed",
                        p { class: "kit-gdf__output", "{output_word}" }
                        ul { class: "kit-gdf__bars", "aria-label": "Options weighed",
                            for bar in bars.iter() {
                                li { key: "{bar.key}", class: "kit-gdf__bar", "data-chosen": bar.chosen.then_some("true"),
                                    span { class: "kit-gdf__bar-text", "{bar.text}" }
                                    span { class: "kit-gdf__track", "aria-hidden": "true",
                                        span { class: "kit-gdf__fill", style: "width: {bar.pct};" }
                                    }
                                }
                            }
                        }
                    }
                    if outcomes > 0 {
                        p { class: "kit-gdf__hit", "Outcomes matched {hits} of {outcomes}" }
                    }
                    if model_open {
                        {info_card(&base, &model_key, &model_title, &model_card_rows, close)}
                    }
                }
                span { class: "kit-gdf__link", "aria-hidden": "true", "data-lit": lit_model.then_some("true") }
                div { class: "kit-gdf__station kit-gdf__rules", role: "group", "aria-label": "Rules",
                    div { class: "kit-gdf__threshold",
                        onkeydown: move |event: KeyboardEvent| {
                            match event.key() {
                                Key::ArrowUp => {
                                    event.prevent_default();
                                    nudge.call(1);
                                }
                                Key::ArrowDown => {
                                    event.prevent_default();
                                    nudge.call(-1);
                                }
                                _ => {}
                            }
                        },
                        span { class: "kit-gdf__thr-label", "Sure enough to act alone" }
                        div { class: "kit-gdf__thr-controls",
                            button {
                                r#type: "button",
                                class: "kit-gdf__btn kit-gdf__step",
                                "aria-label": "Lower the threshold",
                                "aria-disabled": if at_min { "true" } else { "false" },
                                onclick: move |_| nudge.call(-1),
                                "−"
                            }
                            output { class: "kit-gdf__thr-value", "aria-label": "Threshold", "{format_score(current_threshold)}" }
                            button {
                                r#type: "button",
                                class: "kit-gdf__btn kit-gdf__step",
                                "aria-label": "Raise the threshold",
                                "aria-disabled": if at_max { "true" } else { "false" },
                                onclick: move |_| nudge.call(1),
                                "+"
                            }
                        }
                        p { class: "kit-gdf__range", "Acts alone at {format_score(current_threshold)} to 1.00" }
                    }
                    ol { class: "kit-gdf__rules", "aria-label": "Rules, in order",
                        for line in rule_lines.iter() {
                            li { key: "{line.key}", class: "kit-gdf__rule", "data-state": "{line.state}",
                                span { class: "kit-gdf__cond", "{line.cond}" }
                                span { class: "kit-gdf__clause", title: "{line.code}", "{line.code}" }
                                span { class: "kit-gdf__operands",
                                    for op in line.operands.iter() {
                                        span { key: "{op.label}", class: "kit-gdf__operand", "{op.label} {op.value}" }
                                    }
                                }
                                span { class: "kit-gdf__status",
                                    span { class: "kit-gdf__glyph", "aria-hidden": "true", "{line.glyph}" }
                                    span { class: "kit-gdf__word", "{line.word}" }
                                }
                                if let Some(why) = line.why.clone() {
                                    span { class: "kit-gdf__why", "{why}" }
                                }
                            }
                        }
                    }
                    p { class: "kit-gdf__then",
                        span { class: "kit-gdf__kw", "then" }
                        span { class: "kit-gdf__dest", "{then_label}" }
                        span { class: "kit-gdf__kw", "else" }
                        span { class: "kit-gdf__dest", "{review_label}" }
                    }
                }
                span { class: "kit-gdf__link", "aria-hidden": "true", "data-lit": lit_actions.then_some("true") }
                div { class: "kit-gdf__station kit-gdf__actions", role: "group", "aria-label": "Actions",
                    ul { class: "kit-gdf__actions-list", "aria-label": "Destinations",
                        for row in action_list {
                            li { key: "{row.key}", class: "kit-gdf__row", "data-marked": row.marked.then_some("true"),
                                if let Some(logo) = row.logo.clone() {
                                    span { class: "kit-gdf__logo", "aria-hidden": "true", "{logo}" }
                                }
                                div { class: "kit-gdf__row-body",
                                    span { class: "kit-gdf__row-name", title: "{row.label}", "{row.label}" }
                                    if let Some(via) = row.via.clone() {
                                        span { class: "kit-gdf__row-via", "{via}" }
                                    }
                                }
                                span { class: "kit-gdf__row-count", "{row.count_text}" }
                                if row.marked {
                                    span { class: "kit-gdf__last", "Last decision" }
                                }
                                button {
                                    id: "{row.opener}",
                                    r#type: "button",
                                    class: "kit-gdf__info",
                                    "aria-label": "Details for {row.label}",
                                    "aria-expanded": if row.open { "true" } else { "false" },
                                    onclick: move |_| toggle.call(row.toggle_key.clone()),
                                    "i"
                                }
                                if row.open {
                                    {info_card(&base, &row.key, &row.label, &row.rows, close)}
                                }
                            }
                        }
                    }
                    p { class: "kit-gdf__footer", "Acts alone on {automatic} of {total} events" }
                }
                }
            }
            p { class: "kit-sr", role: "status", "aria-live": "polite", "{announcement}" }
        }
    }
}
