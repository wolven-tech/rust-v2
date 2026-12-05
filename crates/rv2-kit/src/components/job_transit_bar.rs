//! Job transit bar: one long-running job drawn as a journey. A named origin and destination
//! sit at the ends of a track, the track fills with progress, and an agent mark rides the
//! leading edge of the fill. The centre pill shows the eta, the took-time, or a status word.
//!
//! Design choice: the component runs no timer. The host supplies every change through
//! props, so the eta counts down only when the host sends new values.
//! Design choice: `Done` fills the track whatever `progress` says; `Failed` keeps its last
//! progress and takes the failure treatment.
//! Design choice: the agent mark takes its colour from a hash of the agent `id` (an identity
//! register by index, never a hue name) and shows the name's initial.
//! Design choice: the track carries the whole accessible name. The endpoints and the pill are
//! `aria-hidden`, so they are not announced twice.
//! Host overrides: `--kit-jtb-accent` (route glyph and fill), `--kit-jtb-fill` (fill only) and
//! `--kit-jtb-failure` (failed fill), set on the component or any ancestor.
//! Not implemented: the agent mark is an initial on an identity colour, not a per-agent glyph.
//! Not implemented: no live region; the host announces status changes it needs.
//! Browser checks: the glide between progress values, the sweep and mark motion while running
//! and their absence otherwise, the pill rise on text change, the reduced-motion path, endpoint
//! hover titles, the narrow-container breakpoint, phone width with no horizontal scroll, and
//! the focus ring on the action button.

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, next_id};

const CSS: Asset = asset!("/assets/job-transit-bar.css");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobStatus {
    Running,
    Paused,
    Done,
    Failed,
}

impl JobStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Paused => "paused",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }

    /// The status in words, for the pill when no time figure applies and for assistive technology.
    pub fn word(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Paused => "Paused",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Endpoint {
    pub code: String,
    pub label: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Agent {
    pub id: String,
    pub name: String,
}

/// Progress as a fraction in 0..=1. NaN and infinities read as 0.
pub fn clamp_progress(progress: f64) -> f64 {
    if progress.is_finite() {
        progress.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// A time figure in milliseconds: absent when not finite, never negative.
pub fn clamp_ms(ms: Option<f64>) -> Option<f64> {
    ms.filter(|value| value.is_finite())
        .map(|value| value.max(0.0))
}

/// The fraction the fill shows. `Done` is full; every other status follows `progress`.
pub fn fill_fraction(progress: f64, status: JobStatus) -> f64 {
    match status {
        JobStatus::Done => 1.0,
        _ => clamp_progress(progress),
    }
}

/// Whole-number percent for the progress indicator.
pub fn percent(fraction: f64) -> u32 {
    (clamp_progress(fraction) * 100.0).round() as u32
}

/// Hours, minutes and seconds, rounding the seconds up so a running countdown never shows 0:00 early.
fn hms(ms: f64) -> (u64, u64, u64) {
    let ms = if ms.is_finite() { ms.max(0.0) } else { 0.0 };
    let secs = (ms / 1000.0).ceil() as u64;
    (secs / 3600, (secs % 3600) / 60, secs % 60)
}

/// Pill clock text: `9:30`, or `1:02:03` from an hour up.
pub fn clock_text(ms: Option<f64>) -> Option<String> {
    let (h, m, s) = hms(clamp_ms(ms)?);
    Some(if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    })
}

/// A duration in words: `9 minutes 30 seconds`.
pub fn spoken_duration(ms: f64) -> String {
    let (h, m, s) = hms(ms);
    let mut parts = Vec::new();
    if h > 0 {
        parts.push(plural(h, "hour"));
    }
    if m > 0 {
        parts.push(plural(m, "minute"));
    }
    if s > 0 || parts.is_empty() {
        parts.push(plural(s, "second"));
    }
    parts.join(" ")
}

fn plural(n: u64, unit: &str) -> String {
    if n == 1 {
        format!("1 {unit}")
    } else {
        format!("{n} {unit}s")
    }
}

/// The pill's text: the eta while running or paused, the took-time once done, else a status word.
pub fn pill_text(status: JobStatus, eta_ms: Option<f64>, took_ms: Option<f64>) -> String {
    let figure = match status {
        JobStatus::Running | JobStatus::Paused => clock_text(eta_ms),
        JobStatus::Done => clock_text(took_ms),
        JobStatus::Failed => None,
    };
    figure.unwrap_or_else(|| status.word().to_string())
}

/// The time figure in words, or `None` when the pill shows a status word.
pub fn time_phrase(status: JobStatus, eta_ms: Option<f64>, took_ms: Option<f64>) -> Option<String> {
    match status {
        JobStatus::Running | JobStatus::Paused => {
            clamp_ms(eta_ms).map(|ms| format!("{} left", spoken_duration(ms)))
        }
        JobStatus::Done => clamp_ms(took_ms).map(|ms| format!("took {}", spoken_duration(ms))),
        JobStatus::Failed => None,
    }
}

/// Accessible name of the progress indicator: `Exporter carrying Warehouse to Archive bucket, 25%, 6 minutes 52 seconds left`.
pub fn accessible_name(
    agent: &Agent,
    from: &Endpoint,
    to: &Endpoint,
    percent: u32,
    status: JobStatus,
    eta_ms: Option<f64>,
    took_ms: Option<f64>,
) -> String {
    let phrase = time_phrase(status, eta_ms, took_ms).unwrap_or_else(|| status.word().to_string());
    format!(
        "{} carrying {} to {}, {percent}%, {phrase}",
        agent.name, from.code, to.code
    )
}

/// Identity register index, 1 to 6. The same id always gets the same register.
pub fn agent_tone(id: &str) -> u8 {
    let hash = id
        .bytes()
        .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
    (hash % 6) as u8 + 1
}

fn mark_initial(name: &str) -> String {
    name.chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string())
}

fn route_glyph() -> Element {
    rsx! {
        svg {
            class: "kit-jtb__glyph",
            width: "14",
            height: "14",
            view_box: "0 0 16 16",
            fill: "none",
            stroke: "currentColor",
            "stroke-width": "1.6",
            "stroke-linecap": "round",
            "aria-hidden": "true",
            "focusable": "false",
            circle { cx: "3.5", cy: "3.5", r: "1.8" }
            circle { cx: "12.5", cy: "12.5", r: "1.8" }
            path { d: "M5.3 3.5h4.2a2.5 2.5 0 0 1 0 5H6.5a2.5 2.5 0 0 0 0 5h4.2" }
        }
    }
}

/// One job as a journey from `from` to `to`, filled to `progress`, with `agent` riding the
/// leading edge. The action button shows only when `on_action` is given.
#[component]
pub fn JobTransitBar(
    from: Endpoint,
    to: Endpoint,
    #[props(default)] progress: f64,
    #[props(default = JobStatus::Running)] status: JobStatus,
    #[props(default)] eta_ms: Option<f64>,
    #[props(default)] took_ms: Option<f64>,
    agent: Agent,
    #[props(default = "Job progress".to_string(), into)] title: String,
    #[props(default)] icon: Option<Element>,
    #[props(default)] action_label: Option<String>,
    #[props(default)] on_action: Option<EventHandler<()>>,
    #[props(default, into)] extra_class: String,
) -> Element {
    let base = use_hook(|| format!("kit-jtb-{}", next_id()));
    let fraction = fill_fraction(progress, status);
    let pct = percent(fraction);
    let fill = format!("{:.2}%", fraction * 100.0);
    let pill = pill_text(status, eta_ms, took_ms);
    let name = accessible_name(&agent, &from, &to, pct, status, eta_ms, took_ms);
    let running = status == JobStatus::Running;
    let tone = agent_tone(&agent.id);
    let initial = mark_initial(&agent.name);
    let action =
        on_action.map(|handler| (action_label.unwrap_or_else(|| "Open".to_string()), handler));
    let class = class_list("kit-jtb", &extra_class);
    let title_id = format!("{base}-title");
    let from_label = from.label.clone();
    let to_label = to.label.clone();

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class: class,
            "data-status": status.as_str(),
            "aria-labelledby": "{title_id}",
            div { class: "kit-jtb__body",
                header { class: "kit-jtb__head",
                    span { class: "kit-jtb__icon", "aria-hidden": "true",
                        {icon.unwrap_or_else(route_glyph)}
                    }
                    h3 { class: "kit-jtb__title", id: "{title_id}", title: "{title}", "{title}" }
                    if let Some((label, handler)) = action {
                        button {
                            class: "kit-jtb__action",
                            r#type: "button",
                            onclick: move |_| handler.call(()),
                            "{label}"
                        }
                    }
                }
                div { class: "kit-jtb__route", "aria-hidden": "true",
                    div { class: "kit-jtb__end kit-jtb__end--from",
                        span { class: "kit-jtb__code", title: "{from.code}", "{from.code}" }
                        if let Some(label) = from_label {
                            span { class: "kit-jtb__sub", title: "{label}", "{label}" }
                        }
                    }
                    span { class: "kit-jtb__pill",
                        span { key: "{pill}", class: "kit-jtb__pill-text", "{pill}" }
                    }
                    div { class: "kit-jtb__end kit-jtb__end--to",
                        span { class: "kit-jtb__code", title: "{to.code}", "{to.code}" }
                        if let Some(label) = to_label {
                            span { class: "kit-jtb__sub", title: "{label}", "{label}" }
                        }
                    }
                }
                div {
                    class: "kit-jtb__track",
                    role: "progressbar",
                    "aria-label": "{name}",
                    "aria-valuemin": "0",
                    "aria-valuemax": "100",
                    "aria-valuenow": "{pct}",
                    div { class: "kit-jtb__fill", style: "width: {fill}",
                        if running {
                            span { class: "kit-jtb__sweep", "aria-hidden": "true" }
                        }
                    }
                    span {
                        class: "kit-jtb__mark",
                        "aria-hidden": "true",
                        "data-tone": "{tone}",
                        style: "left: {fill}",
                        "{initial}"
                    }
                }
            }
        }
    }
}
