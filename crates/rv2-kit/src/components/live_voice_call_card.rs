//! Live voice call card: one call between a person and an agent, as it happens.
//!
//! Design choice: the lanes sample `levels` on the card's own clock (every 120 ms), so a host
//! can update loudness on every frame without re-drawing the lanes at that rate.
//! Design choice: the agent's tint is an identity slot (`Agent::color` of 1 to 6), so the colour
//! stays on rv2 registers rather than a host-supplied value.
//! Design choice: `clock_ms` fixes the clock for tests and demos, as `DeliberationDigest` does.
//! Design choice: the settings menu is a roving list of buttons; a transparent scrim behind it
//! closes the menu on an outside press.
//! Design choice: a turn is announced once, when it ends. The live region holds the newest ended
//! turn, so a later update that leaves it unchanged says nothing.
//! Not implemented: the sideways slide of earlier lane bars. A new bar grows in; the others move
//! one slot at once.
//! Not implemented: an end time in the data, so an ended call's clock freezes at the moment the
//! card mounts.
//! Not implemented: reconciling stages that do not sum to `response_ms`. Shares divide by
//! `response_ms`.
//! Browser checks: lane sampling and the shimmer, the headline count-up and its reduced-motion
//! stop, focus order, Escape returning focus, the scrim closing the menu, the two-line transcript
//! clamp, the latency highlight shared by segment and legend, and the phone-width layout.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use rv2_affect::avatar::{Avatar, AvatarKind, AvatarSize};
use rv2_affect::badge::{Badge, BadgeTone};
use rv2_affect::dropdown_menu::{RovingStep, roving_index};
use rv2_affect::motion::number_ticker::format_value;

use crate::internal::{
    KIT_CSS, class_list, focus_after_frame, focus_id, next_id, sleep, use_now_ms,
};

const CSS: Asset = asset!("/assets/live-voice-call-card.css");

mod model;

pub use model::*;

use model::COUNT_FRAMES;

/// Milliseconds between loudness samples while the call is live.
const SAMPLE_MS: u32 = 120;
/// Milliseconds between count-up steps.
const COUNT_FRAME_MS: u32 = 20;

/// False for reduced motion and with no browser, where the count-up lands on its value.
fn motion_allowed() -> bool {
    #[cfg(target_arch = "wasm32")]
    return web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_some_and(|query| !query.matches());
    #[cfg(not(target_arch = "wasm32"))]
    false
}

fn agent_tint(agent: &Agent) -> String {
    match agent_tone(agent) {
        Some(slot) => format!("var(--kit-id-{slot})"),
        None => "var(--kit-accent)".to_string(),
    }
}

#[derive(Clone)]
struct MenuEntry {
    is_title: bool,
    text: String,
    id: String,
    trigger_id: String,
    /// Position among the items, not the rows; titles carry 0.
    index: usize,
    role: &'static str,
    aria_checked: Option<&'static str>,
    checked: Option<bool>,
    icon: Option<Element>,
    on_select: Option<EventHandler<()>>,
}

#[derive(Clone, PartialEq)]
struct SegView {
    index: usize,
    number: String,
    style: String,
    aria: String,
}

#[derive(Clone, PartialEq)]
struct LegendRow {
    index: usize,
    number: String,
    name: &'static str,
    ms_label: String,
    share_label: String,
}

#[derive(Clone, PartialEq)]
struct TranscriptLine {
    speaker: String,
    spoken: String,
    pending: String,
    interrupted: bool,
}

fn transcript_line(turn: &Turn, agent_name: &str, person_name: &str) -> TranscriptLine {
    let words: Vec<&str> = turn.text.split_whitespace().collect();
    let (spoken, _) = word_progress(turn);
    TranscriptLine {
        speaker: match turn.speaker {
            Speaker::Person => person_name.to_string(),
            Speaker::Agent => agent_name.to_string(),
        },
        spoken: words[..spoken].join(" "),
        pending: words[spoken..].join(" "),
        interrupted: turn.interrupted,
    }
}

/// One call: header, lanes, transcript line, latency, headline and footer.
#[component]
pub fn LiveVoiceCallCard(
    agent: Agent,
    #[props(default)] title: Option<String>,
    #[props(default)] subtitle: Option<String>,
    #[props(default = "You".to_string(), into)] person_name: String,
    #[props(default)] person_avatar: Option<String>,
    phase: CallPhase,
    #[props(default)] turns: Vec<Turn>,
    #[props(default)] levels: Levels,
    #[props(default)] initial_levels: Vec<Levels>,
    started_at_ms: u64,
    budget_ms: u64,
    #[props(default)] paused: bool,
    #[props(default)] on_pause_change: Option<EventHandler<bool>>,
    #[props(default)] on_barge_in: Option<EventHandler<()>>,
    #[props(default)] settings: Vec<SettingsSection>,
    #[props(default = true)] show_transcript: bool,
    #[props(default)] clock_ms: Option<u64>,
    #[props(default, into)] class_name: String,
) -> Element {
    let base = use_hook(|| format!("kit-lvc-{}", next_id()));
    let title_id = format!("{base}-title");
    let trigger_id = format!("{base}-trigger");
    let menu_id = format!("{base}-menu");
    let heading = title.clone().unwrap_or_else(|| agent.name.clone());
    let thinking = phase == CallPhase::Thinking;
    let running = phase.is_running(paused);
    let can_control = phase.can_control();
    let target = latest_response(&turns);
    let over = target.is_some_and(|ms| ms > budget_ms);
    let badge_tone = if over {
        BadgeTone::Warning
    } else {
        phase.tone()
    };

    // Clock: counts while running; freezes at the value it had when it stopped.
    let now_ms = use_now_ms(clock_ms, 250);
    let elapsed = now_ms.saturating_sub(started_at_ms);
    let mut held = use_signal(|| None::<u64>);
    use_effect(use_reactive(
        (&running, &elapsed),
        move |(running, elapsed)| {
            if running {
                if held.peek().is_some() {
                    held.set(None);
                }
            } else if held.peek().is_none() {
                held.set(Some(elapsed));
            }
        },
    ));
    let clock = if phase == CallPhase::Connecting {
        "Not started".to_string()
    } else {
        format_clock(if running {
            elapsed
        } else {
            held().unwrap_or(elapsed)
        })
    };

    // Lanes: the host's levels are sampled on the card's own clock, while the call is running.
    let seed: Vec<(u64, Levels)> = initial_levels
        .iter()
        .enumerate()
        .map(|(seq, levels)| (seq as u64, levels.clamped()))
        .collect();
    let next_seed = seed.len() as u64;
    let mut lanes = use_signal(move || seed);
    let mut next_seq = use_signal(move || next_seed);
    let mut live = use_signal(move || levels);
    let mut sampling = use_signal(|| false);
    use_effect(use_reactive(
        (&levels, &running),
        move |(levels, running)| {
            live.set(levels);
            sampling.set(running);
        },
    ));
    use_hook(move || {
        if cfg!(target_arch = "wasm32") {
            spawn(async move {
                loop {
                    sleep(SAMPLE_MS).await;
                    if !*sampling.peek() {
                        continue;
                    }
                    let seq = *next_seq.peek();
                    next_seq.set(seq + 1);
                    let sample = *live.peek();
                    push_sample(&mut lanes.write(), seq, sample);
                }
            });
        }
    });
    let samples = lanes();
    let person_bars: Vec<(u64, String)> = samples
        .iter()
        .map(|(seq, lv)| (*seq, format!("height: {:.1}%;", bar_percent(lv.person))))
        .collect();
    let agent_bars: Vec<(u64, String)> = samples
        .iter()
        .map(|(seq, lv)| (*seq, format!("height: {:.1}%;", bar_percent(lv.agent))))
        .collect();
    let agent_lane_class = if thinking {
        "kit-lvc__lane kit-lvc__lane--agent kit-lvc__lane--shimmer"
    } else {
        "kit-lvc__lane kit-lvc__lane--agent"
    };

    // Headline: while thinking it counts from zero to the latest response, once per thinking
    // spell; reduced motion jumps to the final value.
    let mut counted = use_signal(|| None::<u64>);
    let mut count_run = use_signal(|| 0u64);
    use_effect(use_reactive(
        (&thinking, &target),
        move |(thinking, target)| {
            let run = *count_run.peek() + 1;
            count_run.set(run);
            counted.set(None);
            let Some(target) = target.filter(|_| thinking) else {
                return;
            };
            counted.set(Some(0));
            if cfg!(target_arch = "wasm32") {
                spawn(async move {
                    if !motion_allowed() {
                        counted.set(Some(target));
                        return;
                    }
                    for frame in 1..=COUNT_FRAMES {
                        if *count_run.peek() != run {
                            return;
                        }
                        counted.set(Some(count_value(target, frame)));
                        sleep(COUNT_FRAME_MS).await;
                    }
                });
            }
        },
    ));
    let shown: Option<u64> = if thinking {
        target.map(|_| counted().unwrap_or(0))
    } else {
        target
    };
    let figure = match shown {
        Some(ms) => format_value(ms as f64, 0, true),
        None => "–".to_string(),
    };
    let unit = if shown.is_some() { "ms" } else { "" };
    let headline_name = headline_label(target, budget_ms);
    let verdict = target.map(|ms| {
        let state = if ms > budget_ms { "over" } else { "under" };
        (verdict_text(ms, budget_ms), state)
    });

    let agent_name = agent.name.clone();
    let announce = announcement(&turns, &agent_name, &person_name).unwrap_or_default();
    let transcript = if show_transcript {
        turns
            .last()
            .map(|turn| transcript_line(turn, &agent_name, &person_name))
    } else {
        None
    };

    let mut highlight = use_signal(|| None::<usize>);
    let latest = latest_agent(&turns).cloned();
    let stages: Option<[u64; 5]> = latest.as_ref().and_then(|t| t.latency).map(|l| l.stages());
    let scale = target.unwrap_or(0).max(budget_ms).max(1);
    let budget_left = (budget_ms as f64 / scale as f64 * 100.0).min(100.0);
    let elapsed_width = if thinking && stages.is_none() {
        (shown.unwrap_or(0) as f64 / scale as f64 * 100.0).min(100.0)
    } else {
        0.0
    };
    let segments: Vec<SegView> = stages
        .map(|ms| {
            let spans = stage_spans(ms, scale);
            Stage::ALL
                .iter()
                .enumerate()
                .map(|(index, stage)| {
                    let (left, width) = spans[index];
                    let share = share_percent(ms[index], target.unwrap_or(0));
                    SegView {
                        index,
                        number: (index + 1).to_string(),
                        style: format!("left: {left:.2}%; width: {width:.2}%;"),
                        aria: format!(
                            "{}: {}, {}% of the wait",
                            stage.label(),
                            ms_text(ms[index]),
                            share
                        ),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let legend: Vec<LegendRow> = Stage::ALL
        .iter()
        .enumerate()
        .map(|(index, stage)| {
            let ms = stages.map(|s| s[index]);
            LegendRow {
                index,
                number: (index + 1).to_string(),
                name: stage.label(),
                ms_label: ms.map(ms_text).unwrap_or_else(|| "–".to_string()),
                share_label: ms
                    .map(|m| format!("{}%", share_percent(m, target.unwrap_or(0))))
                    .unwrap_or_else(|| "–".to_string()),
            }
        })
        .collect();

    let agent_turns: Vec<u64> = turns
        .iter()
        .filter(|t| t.speaker == Speaker::Agent)
        .filter_map(response_of)
        .collect();
    let agent_turn_count = turns.iter().filter(|t| t.speaker == Speaker::Agent).count();
    let turn_text = if agent_turn_count == 1 {
        "1 agent turn".to_string()
    } else {
        format!("{agent_turn_count} agent turns")
    };
    let median_text = median(&agent_turns)
        .map(ms_text)
        .unwrap_or_else(|| "–".to_string());

    let mut overrides = use_signal(BTreeMap::<String, bool>::new);
    let mut menu_open = use_signal(|| false);
    let mut focused_item = use_signal(|| 0usize);
    let mut rows: Vec<MenuEntry> = Vec::new();
    let mut item_ids: Vec<String> = Vec::new();
    let overrides_now = overrides();
    for section in &settings {
        if let Some(text) = &section.title {
            rows.push(MenuEntry {
                is_title: true,
                text: text.clone(),
                id: format!("{base}-row-{}", rows.len()),
                trigger_id: trigger_id.clone(),
                index: 0,
                role: "presentation",
                aria_checked: None,
                checked: None,
                icon: None,
                on_select: None,
            });
        }
        for item in &section.items {
            let index = item_ids.len();
            let id = format!("{base}-item-{index}");
            let checked = checked_now(item, &overrides_now);
            item_ids.push(id.clone());
            rows.push(MenuEntry {
                is_title: false,
                text: item.label.clone(),
                id,
                trigger_id: trigger_id.clone(),
                index,
                role: if checked.is_some() {
                    "menuitemcheckbox"
                } else {
                    "menuitem"
                },
                aria_checked: checked.map(|on| if on { "true" } else { "false" }),
                checked,
                icon: item.icon.clone(),
                on_select: item.on_select.clone(),
            });
        }
    }
    let first_item = item_ids.first().cloned().unwrap_or_default();
    let has_settings = !item_ids.is_empty();

    let class = class_list("kit-lvc", &class_name);
    let tone_attr = agent_tone(&agent).map(|slot| slot.to_string());
    let tint = agent_tint(&agent);
    let person_src = person_avatar.clone().unwrap_or_default();
    let person_label = person_name.clone();
    let phase_key = phase.key();
    let phase_label = phase.label();
    let is_live = phase.is_live();
    let working = matches!(phase, CallPhase::Thinking | CallPhase::Speaking);
    let latency_text = target.map(ms_text).unwrap_or_else(|| "–".to_string());
    let menu_is_open = menu_open();
    let highlighted = highlight();

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            id: "{base}",
            class: class,
            "data-phase": phase_key,
            "data-tone": tone_attr,
            "aria-labelledby": "{title_id}",
            header { class: "kit-lvc__head",
                Avatar {
                    name: agent_name.clone(),
                    kind: AvatarKind::Agent,
                    seed: agent.id.clone(),
                    color: tint.clone(),
                    working: working,
                    size: AvatarSize::S32,
                }
                div { class: "kit-lvc__heading",
                    h3 { id: "{title_id}", class: "kit-lvc__title", "{heading}" }
                    if let Some(sub) = subtitle.clone() {
                        p { class: "kit-lvc__subtitle", "{sub}" }
                    }
                }
                span { class: "kit-lvc__status", role: "status", "aria-live": "polite",
                    Badge { tone: badge_tone, dot: true, live: is_live, "{phase_label}" }
                }
                if has_settings {
                    div { class: "kit-lvc__settings",
                        button {
                            id: "{trigger_id}",
                            r#type: "button",
                            class: "kit-lvc__icon-btn",
                            "aria-label": "Call settings",
                            "aria-haspopup": "menu",
                            "aria-expanded": if menu_is_open { "true" } else { "false" },
                            "aria-controls": if menu_is_open { Some(menu_id.clone()) } else { None },
                            onclick: {
                                let first = first_item.clone();
                                move |_| {
                                    if menu_open() {
                                        menu_open.set(false);
                                    } else {
                                        menu_open.set(true);
                                        focused_item.set(0);
                                        focus_after_frame(&first);
                                    }
                                }
                            },
                            svg { class: "kit-lvc__glyph", view_box: "0 0 16 16", "aria-hidden": "true",
                                circle { cx: "3", cy: "8", r: "1.6" }
                                circle { cx: "8", cy: "8", r: "1.6" }
                                circle { cx: "13", cy: "8", r: "1.6" }
                            }
                        }
                        if menu_is_open {
                            div { class: "kit-lvc__scrim", onclick: move |_| menu_open.set(false) }
                            ul {
                                id: "{menu_id}",
                                class: "kit-lvc__menu",
                                role: "menu",
                                "aria-label": "Call settings",
                                onkeydown: {
                                    let ids = item_ids.clone();
                                    let trigger = trigger_id.clone();
                                    move |event: KeyboardEvent| match event.key() {
                                        Key::Escape => {
                                            event.prevent_default();
                                            menu_open.set(false);
                                            focus_after_frame(&trigger);
                                        }
                                        Key::Tab => menu_open.set(false),
                                        key => {
                                            let step = match key {
                                                Key::ArrowDown => RovingStep::Next,
                                                Key::ArrowUp => RovingStep::Previous,
                                                Key::Home => RovingStep::First,
                                                Key::End => RovingStep::Last,
                                                _ => return,
                                            };
                                            event.prevent_default();
                                            if let Some(next) =
                                                roving_index(ids.len(), Some(focused_item()), step)
                                            {
                                                focused_item.set(next);
                                                focus_id(&ids[next]);
                                            }
                                        }
                                    }
                                },
                                for (n, entry) in rows.clone().into_iter().enumerate() {
                                    if entry.is_title {
                                        li { key: "{n}", role: "presentation", class: "kit-lvc__menu-title",
                                            {entry.text.clone()}
                                        }
                                    } else {
                                        li { key: "{n}", role: "none",
                                            button {
                                                id: entry.id.clone(),
                                                r#type: "button",
                                                class: "kit-lvc__item",
                                                role: entry.role,
                                                tabindex: "-1",
                                                "aria-checked": entry.aria_checked,
                                                onfocus: move |_| focused_item.set(entry.index),
                                                onclick: {
                                                    let select = entry.on_select;
                                                    let id = entry.id.clone();
                                                    let checked = entry.checked;
                                                    let trigger = entry.trigger_id.clone();
                                                    move |_| {
                                                        if let Some(now) = checked {
                                                            overrides.write().insert(id.clone(), !now);
                                                        }
                                                        if let Some(handler) = &select {
                                                            handler.call(());
                                                        }
                                                        if checked.is_none() {
                                                            menu_open.set(false);
                                                            focus_after_frame(&trigger);
                                                        }
                                                    }
                                                },
                                                if let Some(icon) = entry.icon.clone() {
                                                    span { class: "kit-lvc__item-icon", "aria-hidden": "true", {icon} }
                                                }
                                                span { class: "kit-lvc__item-label", {entry.text.clone()} }
                                                if entry.checked == Some(true) {
                                                    span { class: "kit-lvc__check", "aria-hidden": "true", "✓" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            div { class: "kit-lvc__lanes", "aria-hidden": "true",
                div { class: "kit-lvc__lane kit-lvc__lane--person",
                    span { class: "kit-lvc__lane-name",
                        Avatar { name: person_label.clone(), src: person_src.clone(), size: AvatarSize::S20 }
                        "{person_label}"
                    }
                    div { class: "kit-lvc__track",
                        for (seq, style) in person_bars.clone() {
                            span { key: "{seq}", class: "kit-lvc__bar", style: style }
                        }
                    }
                }
                div { class: agent_lane_class,
                    span { class: "kit-lvc__lane-name", "{agent_name}" }
                    div { class: "kit-lvc__track",
                        for (seq, style) in agent_bars.clone() {
                            span { key: "{seq}", class: "kit-lvc__bar", style: style }
                        }
                    }
                }
            }
            if let Some(TranscriptLine { speaker, spoken, pending, interrupted }) = transcript.clone() {
                div { class: "kit-lvc__line", "data-interrupted": interrupted.then_some("true"),
                    span { class: "kit-lvc__speaker", "{speaker}" }
                    p { class: "kit-lvc__text",
                        span { class: "kit-lvc__spoken", "{spoken} " }
                        span { class: "kit-lvc__pending", "{pending}" }
                        if interrupted {
                            span { class: "kit-lvc__stop", "aria-hidden": "true", "■" }
                            span { class: "kit-sr", " interrupted" }
                        }
                    }
                }
            }
            div { class: "kit-sr", "aria-live": "polite", "{announce}" }

            div {
                class: "kit-lvc__headline",
                role: "group",
                "aria-label": "{headline_name}",
                div { class: "kit-lvc__figure-row", "aria-hidden": "true",
                    span { class: "kit-lvc__figure", "{figure}" }
                    span { class: "kit-lvc__unit", "{unit}" }
                    span { class: "kit-lvc__caption", "voice to voice" }
                }
                if let Some((text, state)) = verdict.clone() {
                    span { class: "kit-lvc__verdict", "data-state": state, "aria-hidden": "true", "{text}" }
                }
            }

            if !turns.is_empty() {
                div { class: "kit-lvc__latency", role: "group", "aria-label": "Response latency",
                    div { class: "kit-lvc__latency-row",
                        div { class: "kit-lvc__track-bar", "data-over": over.then_some("true"),
                            span {
                                class: "kit-lvc__budget",
                                "aria-hidden": "true",
                                style: "left: {budget_left:.2}%;",
                            }
                            if elapsed_width > 0.0 {
                                span {
                                    class: "kit-lvc__elapsed",
                                    "aria-hidden": "true",
                                    style: "width: {elapsed_width:.2}%;",
                                }
                            }
                            for (n, SegView { index, number, style, aria }) in segments.clone().into_iter().enumerate() {
                                button {
                                    key: "{n}",
                                    r#type: "button",
                                    class: "kit-lvc__seg",
                                    "data-stage": number,
                                    "data-active": (highlighted == Some(index)).then_some("true"),
                                    "data-dimmed": (highlighted.is_some() && highlighted != Some(index)).then_some("true"),
                                    "aria-label": aria,
                                    style: style,
                                    onfocus: move |_| highlight.set(Some(index)),
                                    onblur: move |_| highlight.set(None),
                                    onmouseenter: move |_| highlight.set(Some(index)),
                                    onmouseleave: move |_| highlight.set(None),
                                    onclick: move |_| highlight.set(Some(index)),
                                }
                            }
                        }
                        div { class: "kit-lvc__latency-value",
                            span { class: "kit-lvc__num", "{latency_text}" }
                            if let Some((text, state)) = verdict.clone() {
                                span { class: "kit-lvc__verdict", "data-state": state, "{text}" }
                            }
                        }
                        Avatar {
                            name: agent_name.clone(),
                            kind: AvatarKind::Agent,
                            seed: agent.id.clone(),
                            color: tint.clone(),
                            working: working,
                            size: AvatarSize::S24,
                        }
                    }
                    ul { class: "kit-lvc__legend",
                        for (n, LegendRow { index, number, name, ms_label, share_label }) in legend.clone().into_iter().enumerate() {
                            li {
                                key: "{n}",
                                class: "kit-lvc__legend-item",
                                "data-active": (highlighted == Some(index)).then_some("true"),
                                "data-dimmed": (highlighted.is_some() && highlighted != Some(index)).then_some("true"),
                                onmouseenter: move |_| highlight.set(Some(index)),
                                onmouseleave: move |_| highlight.set(None),
                                onclick: move |_| highlight.set(Some(index)),
                                span { class: "kit-lvc__swatch", "data-stage": number, "aria-hidden": "true" }
                                span { class: "kit-lvc__legend-name", "{name}" }
                                span { class: "kit-lvc__num", "{ms_label}" }
                                span { class: "kit-lvc__share", "{share_label}" }
                            }
                        }
                    }
                }
            }

            footer { class: "kit-lvc__foot",
                span { class: "kit-lvc__meta", "{clock}" }
                span { class: "kit-lvc__meta", "{turn_text}" }
                span { class: "kit-lvc__meta", "median {median_text}" }
                div { class: "kit-lvc__controls",
                    button {
                        r#type: "button",
                        class: "kit-lvc__btn",
                        "aria-pressed": if paused { "true" } else { "false" },
                        disabled: !can_control,
                        onclick: move |_| {
                            if let Some(handler) = &on_pause_change {
                                handler.call(!paused);
                            }
                        },
                        "Pause"
                    }
                    button {
                        r#type: "button",
                        class: "kit-lvc__btn kit-lvc__btn--barge",
                        disabled: !can_control,
                        onclick: move |_| {
                            if let Some(handler) = &on_barge_in {
                                handler.call(());
                            }
                        },
                        "Interrupt"
                    }
                }
            }
        }
    }
}
