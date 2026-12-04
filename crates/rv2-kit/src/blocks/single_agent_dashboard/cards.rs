//! The card components the block arranges. Each card renders its own figures and keeps its own
//! keyboard and pointer behaviour; the block passes each one its payload.

use dioxus::prelude::*;

use super::*;
use crate::blocks::metric_overview_board::{ROLL_STEPS, motion_allowed, roll_at};
use crate::internal::{next_id, sleep, use_element_width};

/// Pacing of a headline roll, one frame per step.
const ROLL_FRAME_MS: u32 = 30;

/// A headline figure that counts to a new value over `ROLL_STEPS` frames. It starts at its final
/// value, so SSR and a first render show the figure, not a counter.
#[component]
fn Roll(value: f64, format: fn(f64) -> String) -> Element {
    let shown = use_signal(|| value);
    let mut run = use_signal(|| 0_u32);
    use_effect(use_reactive((&value,), move |(to,): (f64,)| {
        let from = *shown.peek();
        if from == to {
            return;
        }
        let this = *run.peek() + 1;
        run.set(this);
        spawn(async move {
            let mut shown = shown;
            if !motion_allowed().await {
                shown.set(to);
                return;
            }
            for step in 1..=ROLL_STEPS {
                if *run.peek() != this {
                    return;
                }
                shown.set(roll_at(from, to, step, ROLL_STEPS));
                sleep(ROLL_FRAME_MS).await;
            }
            shown.set(to);
        });
    }));
    let text = format(shown());
    rsx! {
        span { class: "kit-sad__num", "{text}" }
    }
}

/// A card's frame: title row, description, the card body, then its Open control. The Open
/// control comes last in the DOM, so Tab reaches the chart first; CSS pins it to the title row.
#[component]
fn CardFrame(
    #[props(into)] title: String,
    #[props(into)] description: String,
    #[props(into)] kind: String,
    open_href: Option<String>,
    on_open: Option<EventHandler<()>>,
    children: Element,
) -> Element {
    let label = format!("Open {}", title.to_lowercase());
    rsx! {
        section { class: "kit-sad__card", "data-card": "{kind}", "aria-label": "{title}",
            header { class: "kit-sad__card-head",
                h3 { class: "kit-sad__card-title", "{title}" }
                p { class: "kit-sad__card-desc", "{description}" }
            }
            {children}
            if let Some(href) = open_href {
                a { class: "kit-sad__open", href: "{href}", "aria-label": "{label}", "Open" }
            } else {
                button {
                    class: "kit-sad__open",
                    r#type: "button",
                    "aria-label": "{label}",
                    disabled: on_open.is_none(),
                    onclick: move |_| {
                        if let Some(handler) = on_open {
                            handler.call(());
                        }
                    },
                    "Open"
                }
            }
        }
    }
}

#[component]
pub(super) fn ToolCard(data: ToolActivity) -> Element {
    let mut focus = use_signal(|| None::<usize>);
    let mut hover = use_signal(|| None::<usize>);
    let mut announce = use_signal(String::new);
    let keys = data.clone();
    let days = data.days.len();
    let active = focus().or(hover()).filter(|d| *d < days);
    let peak = data
        .counts
        .iter()
        .flatten()
        .copied()
        .max()
        .unwrap_or(0)
        .max(1);
    let refs = reference_indices(days);
    let cols = format!("--kit-sad-cols: {};", days.max(1));
    let tip = active.map(|d| {
        let left = (d as f64 + 0.5) / days as f64 * 100.0;
        (day_line(&data, d), format!("left: {left:.2}%"))
    });
    rsx! {
        CardFrame {
            title: "Tool calls",
            description: "Calls per day, one row per tool",
            kind: "tools",
            open_href: data.open_href.clone(),
            on_open: data.on_open,
            div { class: "kit-sad__body",
                div { class: "kit-sad__figures",
                    p { class: "kit-sad__figure",
                        Roll { value: data.today_total as f64, format: count_figure }
                        span { class: "kit-sad__unit", " calls today" }
                    }
                    p { class: "kit-sad__figure kit-sad__figure--quiet",
                        Roll { value: data.window_total as f64, format: count_figure }
                        span { class: "kit-sad__unit", " calls over {data.window_label}" }
                    }
                }
                div { class: "kit-sad__grid-wrap",
                    div {
                        class: "kit-sad__dots",
                        role: "grid",
                        tabindex: "0",
                        "aria-label": "Tool calls per day, by tool",
                        style: "{cols}",
                        onkeydown: move |e: KeyboardEvent| {
                            if let Some(step) = key_step(&e.key()) {
                                e.prevent_default();
                                let next = step_point(focus(), step, days);
                                focus.set(next);
                                announce.set(match next {
                                    Some(d) => day_line(&keys, d),
                                    None => window_summary(&keys),
                                });
                            }
                        },
                        onmouseleave: move |_| hover.set(None),
                        for (t, tool) in data.tools.iter().enumerate() {
                            div { key: "{tool.id}", class: "kit-sad__row", role: "row",
                                for d in 0..days {
                                    {
                                        let count = data.counts.get(d).and_then(|r| r.get(t)).copied().unwrap_or(0);
                                        let radius = format!("--kit-sad-r: {:.2}", dot_scale(count, peak));
                                        let tool_no = (t % 6 + 1).to_string();
                                        rsx! {
                                            span {
                                                class: "kit-sad__cell",
                                                role: "gridcell",
                                                "data-active": (active == Some(d)).then_some("true"),
                                                onmouseenter: move |_| hover.set(Some(d)),
                                                span { class: "kit-sad__dot", "data-tool": "{tool_no}", style: "{radius}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if let Some((text, left)) = tip.clone() {
                        div { class: "kit-sad__tip", style: "{left}", "{text}" }
                    }
                }
                div { class: "kit-sad__axis", style: "{cols}", "aria-hidden": "true",
                    for d in 0..days {
                        span { class: "kit-sad__axis-label", { axis_text(&data.days, &refs, d) } }
                    }
                }
                ul { class: "kit-sad__legend",
                    for (t, tool) in data.tools.iter().enumerate() {
                        li { key: "{tool.id}",
                            span { class: "kit-sad__swatch", "data-tool": "{t % 6 + 1}" }
                            "{tool.label}"
                        }
                    }
                }
                p { class: "kit-sr", "aria-live": "polite", "{announce}" }
            }
        }
    }
}

#[component]
pub(super) fn TimeCard(data: TimeSplit) -> Element {
    let mut focus = use_signal(|| None::<usize>);
    let mut announce = use_signal(String::new);
    let keys = data.clone();
    let days = data.days.len();
    let day_sums: Vec<u64> = data.durations.iter().map(|row| row.iter().sum()).collect();
    let peak = day_sums.iter().copied().max().unwrap_or(0).max(1);
    let active = focus().filter(|d| *d < days);
    let cols = format!("--kit-sad-states: {};", data.states.len().max(1));
    let col_styles: Vec<String> = (0..days)
        .map(|d| {
            let sum = day_sums.get(d).copied().unwrap_or(0) as f64;
            format!("height: {:.1}%", sum / peak as f64 * 100.0)
        })
        .collect();
    rsx! {
        CardFrame {
            title: "Time split",
            description: "Working, tool calls, waiting and idle, per day",
            kind: "time",
            on_open: data.on_open,
            div { class: "kit-sad__body",
                p { class: "kit-sad__figure",
                    Roll { value: data.total as f64, format: duration_figure }
                    span { class: "kit-sad__unit", " in the window" }
                }
                div {
                    class: "kit-sad__stack",
                    role: "group",
                    tabindex: "0",
                    "aria-label": "Time per day, by state",
                    onkeydown: move |e: KeyboardEvent| {
                        if let Some(step) = key_step(&e.key()) {
                            e.prevent_default();
                            let next = step_point(focus(), step, days);
                            focus.set(next);
                            announce.set(match next {
                                Some(d) => split_line(&keys, d),
                                None => String::new(),
                            });
                        }
                    },
                    for d in 0..days {
                        div { class: "kit-sad__col", "data-active": (active == Some(d)).then_some("true"),
                            style: "{col_styles[d]}",
                            for (s, state) in data.states.iter().enumerate() {
                                {
                                    let ms = data.durations.get(d).and_then(|r| r.get(s)).copied().unwrap_or(0);
                                    rsx! {
                                        div { class: "kit-sad__seg", "data-role": role_name(state.role), style: "flex-grow: {ms}" }
                                    }
                                }
                            }
                        }
                    }
                }
                ul { class: "kit-sad__states", style: "{cols}",
                    for (s, state) in data.states.iter().enumerate() {
                        {
                            let total = data.totals.get(s).copied().unwrap_or(StateTotal { ms: 0, share: 0.0 });
                            let value = duration_figure(total.ms as f64);
                            let share = format!("{:.0}%", total.share * 100.0);
                            rsx! {
                                li { key: "{state.id}", class: "kit-sad__state", "data-role": role_name(state.role),
                                    span { class: "kit-sad__state-name", "{state.label}" }
                                    span { class: "kit-sad__state-value", "{value}" }
                                    span { class: "kit-sad__state-share", "{share}" }
                                }
                            }
                        }
                    }
                }
                p { class: "kit-sr", "aria-live": "polite", "{announce}" }
            }
        }
    }
}

#[component]
pub(super) fn TokenCard(data: TokenBudget) -> Element {
    let mut focus = use_signal(|| None::<usize>);
    let mut announce = use_signal(String::new);
    let keys = data.clone();
    let runs = data.runs.len();
    let over = over_limit_count(&data.runs, data.limit);
    let peak = data
        .runs
        .iter()
        .map(|r| r.tokens)
        .max()
        .unwrap_or(0)
        .max(data.limit)
        .max(1) as f64;
    let limit_pct = format!("bottom: {:.2}%", data.limit as f64 / peak * 100.0);
    let limit_tag = format!("LIMIT {}", format_tokens(data.limit));
    let active = focus().filter(|i| *i < runs);
    let note = format!(
        "Over budget: {over} {} above the {} limit",
        if over == 1 { "run" } else { "runs" },
        format_tokens(data.limit)
    );
    rsx! {
        CardFrame {
            title: "Token budget",
            description: "Tokens per run against one limit",
            kind: "tokens",
            on_open: data.on_open,
            div { class: "kit-sad__body",
                p { class: "kit-sad__figure",
                    Roll { value: data.average as f64, format: tokens_figure }
                    span { class: "kit-sad__unit", " avg / run" }
                }
                div {
                    class: "kit-sad__runs",
                    role: "group",
                    tabindex: "0",
                    "aria-label": "Tokens per run",
                    onkeydown: move |e: KeyboardEvent| {
                        if let Some(step) = key_step(&e.key()) {
                            e.prevent_default();
                            let next = step_point(focus(), step, runs);
                            focus.set(next);
                            announce.set(match next {
                                Some(i) => run_line(&keys, i),
                                None => String::new(),
                            });
                        }
                    },
                    span { class: "kit-sad__limit", style: "{limit_pct}", "aria-hidden": "true",
                        span { class: "kit-sad__limit-tag", "{limit_tag}" }
                    }
                    for (i, run) in data.runs.iter().enumerate() {
                        {
                            let model = data.models.iter().position(|m| m.id == run.model_id).unwrap_or(0) % 6;
                            let model_no = model.to_string();
                            let height = format!("height: {:.2}%", run.tokens as f64 / peak * 100.0);
                            rsx! {
                                div {
                                    class: "kit-sad__run",
                                    "data-model": "{model_no}",
                                    "data-over": (run.tokens > data.limit).then_some("true"),
                                    "data-active": (active == Some(i)).then_some("true"),
                                    style: "{height}",
                                }
                            }
                        }
                    }
                }
                if over > 0 {
                    p { class: "kit-sad__note", "data-state": "over", "{note}" }
                }
                ul { class: "kit-sad__models",
                    for (m, model) in data.models.iter().enumerate() {
                        li { key: "{model.id}",
                            span { class: "kit-sad__swatch", "data-model": "{m % 6}" }
                            "{model.label}"
                        }
                    }
                }
                p { class: "kit-sr", "aria-live": "polite", "{announce}" }
            }
        }
    }
}

#[component]
pub(super) fn LatencyCard(data: LatencyRange) -> Element {
    let mut focus = use_signal(|| None::<usize>);
    let mut announce = use_signal(String::new);
    let keys = data.clone();
    let n = data.hours.len();
    let top = data
        .hours
        .iter()
        .map(|h| h.high_s)
        .fold(data.current_s, f64::max)
        .max(1.0)
        * 1.1;
    let x = move |i: usize| (i as f64 + 0.5) / n.max(1) as f64 * LAT_W;
    let y = move |v: f64| LAT_H - 10.0 - v / top * (LAT_H - 20.0);
    let mut band_pts: Vec<String> = data
        .hours
        .iter()
        .enumerate()
        .map(|(i, h)| format!("{:.1} {:.1}", x(i), y(h.high_s)))
        .collect();
    band_pts.extend(
        data.hours
            .iter()
            .enumerate()
            .rev()
            .map(|(i, h)| format!("{:.1} {:.1}", x(i), y(h.low_s))),
    );
    let band = format!("M{} Z", band_pts.join(" L"));
    let median_pts: Vec<String> = data
        .hours
        .iter()
        .enumerate()
        .map(|(i, h)| format!("{:.1} {:.1}", x(i), y(h.median_s)))
        .collect();
    let median = format!("M{}", median_pts.join(" L"));
    let active = focus().filter(|i| *i < n);
    let cursor = active.map(|i| format!("{:.1}", x(i)));
    let view = format!("0 0 {LAT_W} {LAT_H}");
    let read = active.map_or_else(
        || format!("Now {:.1} s", data.current_s),
        |i| hour_line(&data.hours[i]),
    );
    let stable = format!(
        "Stable range {:.1} to {:.1} s",
        data.stable_low_s, data.stable_high_s
    );
    rsx! {
        CardFrame {
            title: "Latency",
            description: "Response time by hour, with its typical band",
            kind: "latency",
            on_open: data.on_open,
            div { class: "kit-sad__body",
                p { class: "kit-sad__figure",
                    Roll { value: data.current_s, format: seconds_figure }
                    span { class: "kit-sad__tag", "NOW" }
                }
                div {
                    class: "kit-sad__lat-wrap",
                    role: "group",
                    tabindex: "0",
                    "aria-label": "Response time by hour",
                    onkeydown: move |e: KeyboardEvent| {
                        if let Some(step) = key_step(&e.key()) {
                            e.prevent_default();
                            let next = step_point(focus(), step, n);
                            focus.set(next);
                            announce.set(match next {
                                Some(i) => hour_line(&keys.hours[i]),
                                None => format!("Now {:.1} s", keys.current_s),
                            });
                        }
                    },
                    if n > 0 {
                        svg { class: "kit-sad__lat", view_box: "{view}", "aria-hidden": "true",
                            path { class: "kit-sad__band", d: "{band}" }
                            path { class: "kit-sad__median", d: "{median}" }
                            if let Some(cx) = cursor.clone() {
                                line { class: "kit-sad__cursor", "x1": "{cx}", "x2": "{cx}", "y1": "0", "y2": "{LAT_H}" }
                            }
                        }
                    }
                    div { class: "kit-sad__hours", style: "--kit-sad-hours: {n.max(1)};", "aria-hidden": "true",
                        for (i, hour) in data.hours.iter().enumerate() {
                            span { class: "kit-sad__hour", "data-active": (active == Some(i)).then_some("true"), "{hour.label}" }
                        }
                    }
                }
                p { class: "kit-sad__meta", "{read}" }
                p { class: "kit-sad__meta", "{stable}" }
                p { class: "kit-sr", "aria-live": "polite", "{announce}" }
            }
        }
    }
}

#[component]
pub(super) fn TransitCard(data: RunTransit, clock_ms: u64) -> Element {
    let pct = progress_fraction(data.progress) * 100.0;
    let elapsed = format_duration_ms(clock_ms.saturating_sub(data.started_at_ms));
    let eta = eta_remaining_ms(data.eta_ms, data.started_at_ms, clock_ms).map(format_duration_ms);
    let marker = format!("left: {pct:.1}%");
    let words = format!(
        "{} to {}, {pct:.0} percent of the way",
        data.from.name, data.to.name
    );
    let from_sys = endpoint_line(&data.from);
    let to_sys = endpoint_line(&data.to);
    rsx! {
        CardFrame {
            title: "Run transit",
            description: "The job in flight, from source to destination",
            kind: "transit",
            on_open: data.on_open,
            div { class: "kit-sad__body",
                div { class: "kit-sad__transit",
                    div { class: "kit-sad__end",
                        span { class: "kit-sad__end-name", "{data.from.name}" }
                        span { class: "kit-sad__end-sys", "{from_sys}" }
                    }
                    div { class: "kit-sad__track", role: "img", "aria-label": "{words}",
                        span { class: "kit-sad__marker", style: "{marker}" }
                    }
                    div { class: "kit-sad__end kit-sad__end--to",
                        span { class: "kit-sad__end-name", "{data.to.name}" }
                        span { class: "kit-sad__end-sys", "{to_sys}" }
                    }
                }
                p { class: "kit-sad__job",
                    span { class: "kit-sad__job-name", "{data.job_label}" }
                    if let Some(left) = eta {
                        span { class: "kit-sad__eta", "ETA {left}" }
                    }
                }
                p { class: "kit-sad__meta", "Elapsed {elapsed}" }
            }
        }
    }
}

#[component]
pub(super) fn WindowCard(
    data: RunWindow,
    clock_ms: u64,
    format_clock: fn(u64) -> String,
) -> Element {
    let ruler_id = use_signal(|| format!("kit-sad-ruler-{}", next_id()));
    let ruler_px = use_element_width(ruler_id()).unwrap_or(0.0);
    let mut drag = use_signal(|| None::<(f64, u64)>);
    let mut preview = use_signal(|| None::<u64>);
    let mut announce = use_signal(String::new);
    let span = data.day_span;
    let running = data.running_now.clone();
    let next = data.next_run.clone();
    let run: Option<(String, u64, u64)> = running
        .as_ref()
        .map(|r| (r.job_label.clone(), r.starts_at_ms, r.duration_ms))
        .or_else(|| {
            next.as_ref()
                .map(|n| (n.job_label.clone(), n.starts_at_ms, n.duration_ms))
        });
    let run_start = run.as_ref().map_or(0, |r| r.1);
    let run_dur = run.as_ref().map_or(0, |r| r.2);
    let on_move = data.on_move;
    let can_move = on_move.is_some() && run.is_some();
    use_effect(use_reactive((&run_start,), move |(_,): (u64,)| {
        preview.set(None)
    }));
    let shown_start = preview().unwrap_or(run_start);
    let block_left = span_pct(shown_start, span);
    let block_width = (span_pct(shown_start.saturating_add(run_dur), span) - block_left).max(0.0);
    let state = if running.is_some() {
        "running now"
    } else {
        "scheduled"
    };
    let hint = if can_move {
        ". Arrow keys move the start."
    } else {
        ""
    };
    let run_aria = run.as_ref().map_or_else(String::new, |(label, _, dur)| {
        format!("{label}, {} long, {state}{hint}", format_duration_ms(*dur))
    });
    let caption = format!("{} to {}", format_clock(span.0), format_clock(span.1));
    let now_left = format!("left: {:.2}%", span_pct(clock_ms, span));
    let show_now = clock_ms >= span.0 && clock_ms <= span.1;
    let next_line = next.as_ref().map(|n| {
        (
            n.job_label.clone(),
            format_duration_ms(n.duration_ms),
            starts_in(n.starts_at_ms, clock_ms),
        )
    });
    let allowed_key = data.allowed.clone();
    let allowed_drag = data.allowed.clone();
    let release = move |_: PointerEvent| {
        if drag().is_none() {
            return;
        }
        drag.set(None);
        if let (Some(to), Some(handler)) = (preview(), on_move) {
            if to != run_start {
                handler.call(to);
            }
        }
    };
    rsx! {
        CardFrame {
            title: "Run window",
            description: "The permitted running window and the next run",
            kind: "window",
            on_open: data.on_open,
            div { class: "kit-sad__body kit-sad__window-wrap",
            div { class: "kit-sad__window-head",
                span { class: "kit-sad__caption", "{caption}" }
                if running.is_some() {
                    span { class: "kit-sad__tag", "Running now" }
                }
            }
            div {
                id: "{ruler_id()}",
                class: "kit-sad__ruler",
                onpointermove: move |e: PointerEvent| {
                    if let Some((x0, origin)) = drag() {
                        if ruler_px <= 0.0 {
                            return;
                        }
                        let span_ms = span.1.saturating_sub(span.0) as f64;
                        let delta = ((e.client_coordinates().x - x0) / ruler_px * span_ms) as i64;
                        let candidate = (origin as i64 + delta).max(0) as u64;
                        if let Some(fit) = fit_start(snap_ms(candidate, RUN_STEP_MS), run_dur, &allowed_drag) {
                            preview.set(Some(fit));
                        }
                    }
                },
                onpointerup: release,
                onpointercancel: release,
                for iv in data.allowed.iter() {
                    {
                        let left = span_pct(iv.start_ms, span);
                        let width = (span_pct(iv.end_ms, span) - left).max(0.0);
                        let style = format!("left: {left:.2}%; width: {width:.2}%");
                        rsx! { div { class: "kit-sad__allowed", style: "{style}" } }
                    }
                }
                for tick in hour_ticks(span) {
                    {
                        let style = format!("left: {:.2}%", span_pct(tick, span));
                        let text = format_clock(tick);
                        rsx! { span { class: "kit-sad__tick", style: "{style}", "{text}" } }
                    }
                }
                if show_now {
                    div { class: "kit-sad__now", style: "{now_left}", "aria-hidden": "true" }
                }
                if run.is_some() {
                    div {
                        class: "kit-sad__run",
                        role: if can_move { "button" } else { "img" },
                        tabindex: can_move.then_some("0"),
                        "aria-label": "{run_aria}",
                        "data-running": running.is_some().then_some("true"),
                        "data-movable": can_move.then_some("true"),
                        style: "left: {block_left:.2}%; width: {block_width:.2}%",
                        onpointerdown: move |e: PointerEvent| {
                            if can_move {
                                drag.set(Some((e.client_coordinates().x, run_start)));
                            }
                        },
                        onkeydown: move |e: KeyboardEvent| {
                            let forward = match e.key() {
                                Key::ArrowRight => true,
                                Key::ArrowLeft => false,
                                _ => return,
                            };
                            e.prevent_default();
                            if let (Some(handler), Some(to)) =
                                (on_move, shift_start(run_start, run_dur, &allowed_key, forward))
                            {
                                handler.call(to);
                                announce.set(format!("Start moved to {}", format_clock(to)));
                            }
                        },
                    }
                }
            }
            div { class: "kit-sad__next",
                if let Some((job, dur, when)) = next_line.clone() {
                    p { class: "kit-sad__next-job", "{job}" }
                    span { class: "kit-sad__meta", "{dur}" }
                    span { class: "kit-sad__meta", "{when}" }
                } else {
                    p { class: "kit-sad__meta", "No run scheduled in this span." }
                }
            }
            p { class: "kit-sr", "aria-live": "polite", "{announce}" }
            }
        }
    }
}
