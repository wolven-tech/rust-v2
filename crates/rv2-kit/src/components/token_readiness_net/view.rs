//! Component and view model for the token readiness net. The engine (`Net`, its rules and its constants) is in
//! the parent module, which this child reads directly.

use std::f64::consts::PI;

use dioxus::prelude::*;
use rv2_affect::button::{Button, ButtonSize, ButtonVariant};
use rv2_affect::popover::{Align, Popover, Side};

use super::*;
use crate::internal::{KIT_CSS, class_list, next_id, sleep, use_element_width};

const CSS: Asset = asset!("/assets/token-readiness-net.css");

const CELL_W: f64 = 184.0;
const ROW_H: f64 = 136.0;
const STEP_W: f64 = 160.0;
const STEP_H: f64 = 100.0;
const PLACE_R: f64 = 14.0;
/// Height of a place's centre line from the top of the canvas; the room above it holds the label.
const CENTRE_Y: f64 = 56.0;
const RING_R: f64 = 9.0;
type NetSignal = Signal<Result<Net, NetError>>;

/// Applies `change` to the net, then turns the events it raised into live-region text and `on_fire` calls.
fn apply(
    mut net: NetSignal,
    mut live: Signal<String>,
    on_fire: Option<EventHandler<String>>,
    change: impl FnOnce(&mut Net),
) {
    let mut words = Vec::new();
    let mut fired = Vec::new();
    net.with_mut(|built| {
        let Ok(run) = built else {
            return;
        };
        change(run);
        for event in run.take_events() {
            if let NetEvent::Fired(step) = event {
                fired.push(run.steps[step].def.id.clone());
            }
            words.extend(run.describe(&event));
        }
    });
    if !words.is_empty() {
        live.set(words.join(" "));
    }
    if let Some(handler) = on_fire {
        for id in fired {
            handler.call(id);
        }
    }
}

#[derive(Clone, Debug)]
struct ArcView {
    key: String,
    d: String,
    tip: String,
    light: Option<&'static str>,
}

#[derive(Clone, Debug)]
struct PlaceView {
    key: String,
    style: String,
    label_style: String,
    label: String,
    title: String,
    dots: Vec<String>,
    end: bool,
    holding: bool,
    done: bool,
}

#[derive(Clone, Debug)]
struct CardView {
    key: String,
    id: String,
    index: usize,
    style: String,
    aria: String,
    status_key: &'static str,
    status_word: &'static str,
    kind: &'static str,
    initials: String,
    photo: Option<String>,
    mark: bool,
    name: String,
    who: String,
    inputs_text: String,
    ring_style: String,
    open: bool,
}

#[derive(Clone, Debug)]
struct PopoverView {
    open: bool,
    index: usize,
    anchor: String,
    title: String,
    word: String,
    /// Label, token status, and whether a token is held.
    inputs: Vec<(String, String, bool)>,
    outputs: Vec<String>,
    note: String,
    action: &'static str,
    enabled: bool,
}

#[derive(Clone, Debug)]
struct View {
    summary: String,
    status_key: &'static str,
    status_word: &'static str,
    tokens: u32,
    fired: usize,
    total: usize,
    pause_label: &'static str,
    view_box: String,
    fit_style: String,
    stage_style: String,
    arcs: Vec<ArcView>,
    places: Vec<PlaceView>,
    cards: Vec<CardView>,
    popover: PopoverView,
}

fn place_centre(column: f64, row: f64) -> (f64, f64) {
    (column * CELL_W + CELL_W / 2.0, row * ROW_H + CENTRE_Y)
}

/// Top-left corner of a step card.
fn card_origin(column: f64, row: f64) -> (f64, f64) {
    (
        column * CELL_W + (CELL_W - STEP_W) / 2.0,
        row * ROW_H + CENTRE_Y - STEP_H / 2.0,
    )
}

fn natural_size(run: &Net) -> (f64, f64) {
    let positions = run
        .places
        .iter()
        .map(|p| (p.def.column, p.def.row))
        .chain(run.steps.iter().map(|s| (s.def.column, s.def.row)));
    let (cols, rows) = positions.fold((0.0_f64, 0.0_f64), |(c, r), (col, row)| {
        (c.max(col), r.max(row))
    });
    (
        (cols + 1.0) * CELL_W,
        rows * ROW_H + CENTRE_Y + STEP_H / 2.0 + 6.0,
    )
}

fn curve(x1: f64, y1: f64, x2: f64, y2: f64) -> String {
    let half = (x2 - x1) / 2.0;
    format!(
        "M{x1:.1} {y1:.1} C{:.1} {y1:.1} {:.1} {y2:.1} {x2:.1} {y2:.1}",
        x1 + half,
        x2 - half
    )
}

/// Arrowhead whose tip sits at `(x, y)`, for an arc arriving from the left.
fn tip(x: f64, y: f64) -> String {
    format!(
        "M{x:.1} {y:.1} L{:.1} {:.1} L{:.1} {:.1} Z",
        x - 8.0,
        y - 4.0,
        x - 8.0,
        y + 4.0
    )
}

fn card_id(uid: usize, index: usize) -> String {
    format!("kit-trn-{uid}-step-{index}")
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

/// An identity colour for an agent with no colour of its own, by the order its agent first appears in the net.
fn identity_token(run: &Net, agent_id: &str) -> String {
    let mut seen: Vec<&str> = Vec::new();
    for step in &run.steps {
        if let Some(agent) = &step.def.agent
            && !seen.contains(&agent.id.as_str())
        {
            seen.push(agent.id.as_str());
        }
    }
    let n = seen.iter().position(|id| *id == agent_id).unwrap_or(0) % 6 + 1;
    format!("var(--kit-id-{n})")
}

fn place_views(run: &Net) -> Vec<PlaceView> {
    run.places
        .iter()
        .map(|slot| {
            let def = &slot.def;
            let (cx, cy) = place_centre(def.column, def.row);
            let dots: Vec<String> = dot_offsets(slot.tokens)
                .into_iter()
                .map(|(dx, dy)| {
                    format!(
                        "left:{:.1}px;top:{:.1}px",
                        PLACE_R + dx - 3.0,
                        PLACE_R + dy - 3.0
                    )
                })
                .collect();
            let unit = if slot.tokens == 1 { "token" } else { "tokens" };
            let end = def.kind == PlaceKind::End;
            PlaceView {
                key: def.id.clone(),
                style: format!("left:{:.1}px;top:{:.1}px", cx - PLACE_R, cy - PLACE_R),
                label_style: format!("left:{cx:.1}px;top:{:.1}px", cy - PLACE_R - 6.0),
                label: def.label.clone(),
                title: format!("{}, {} {unit}", def.label, slot.tokens),
                dots,
                end,
                holding: slot.tokens > 0,
                done: end && slot.arrived,
            }
        })
        .collect()
}

fn arc_views(run: &Net) -> Vec<ArcView> {
    let mut arcs = Vec::new();
    for (index, slot) in run.steps.iter().enumerate() {
        let (left, top) = card_origin(slot.def.column, slot.def.row);
        let mid_y = top + STEP_H / 2.0;
        let right = left + STEP_W;
        let working = slot.working_left.is_some();
        let once = slot
            .flash_at
            .is_some_and(|at| run.clock.saturating_sub(at) < LIGHT_MS);
        for (k, &place) in slot.inputs.iter().enumerate() {
            let def = &run.places[place].def;
            let (px, py) = place_centre(def.column, def.row);
            arcs.push(ArcView {
                key: format!("in-{index}-{k}"),
                d: curve(px + PLACE_R, py, left, mid_y),
                tip: tip(left, mid_y),
                light: working.then_some("kit-trn__light kit-trn__light--in"),
            });
        }
        for (k, &place) in slot.outputs.iter().enumerate() {
            let def = &run.places[place].def;
            let (px, py) = place_centre(def.column, def.row);
            let end_x = px - PLACE_R;
            let light = if working {
                Some("kit-trn__light kit-trn__light--out")
            } else if once {
                Some("kit-trn__light kit-trn__light--once")
            } else {
                None
            };
            arcs.push(ArcView {
                key: format!("out-{index}-{k}"),
                d: curve(right, mid_y, end_x, py),
                tip: tip(end_x, py),
                light,
            });
        }
    }
    arcs
}

fn card_views(run: &Net, uid: usize, open: Option<usize>) -> Vec<CardView> {
    run.canvas_order()
        .into_iter()
        .map(|index| {
            let slot = &run.steps[index];
            let def = &slot.def;
            let status = run.status_of(index);
            let (left, top) = card_origin(def.column, def.row);
            let (kind, who, photo, initials, mark, tint) = match (&def.person, &def.agent) {
                (Some(person), _) => (
                    "person",
                    person.name.clone(),
                    person.photo.clone(),
                    initials(&person.name),
                    false,
                    "var(--kit-ink-muted)".to_string(),
                ),
                (None, Some(agent)) => (
                    "agent",
                    agent.name.clone(),
                    None,
                    String::new(),
                    true,
                    agent
                        .color
                        .clone()
                        .unwrap_or_else(|| identity_token(run, &agent.id)),
                ),
                (None, None) => (
                    "plain",
                    String::new(),
                    None,
                    String::new(),
                    false,
                    "var(--kit-ink-muted)".to_string(),
                ),
            };
            let held = run.held_inputs(index);
            let total_inputs = slot.inputs.len();
            let fraction = if total_inputs == 0 {
                1.0
            } else {
                held as f64 / total_inputs as f64
            };
            let circumference = 2.0 * PI * RING_R;
            CardView {
                key: def.id.clone(),
                id: card_id(uid, index),
                index,
                style: format!("left:{left:.1}px;top:{top:.1}px;--kit-trn-tint:{tint};"),
                aria: accessible_name(&def.label, &who, status),
                status_key: status.key(),
                status_word: status.word(),
                kind,
                initials,
                photo,
                mark,
                name: def.label.clone(),
                inputs_text: inputs_text(held, total_inputs),
                who,
                ring_style: format!(
                    "stroke-dasharray:{:.2} {:.2};",
                    circumference * fraction,
                    circumference
                ),
                open: open == Some(index),
            }
        })
        .collect()
}

fn popover_view(run: &Net, uid: usize, open: Option<usize>) -> PopoverView {
    let Some(index) = open else {
        return PopoverView {
            open: false,
            index: 0,
            anchor: card_id(uid, 0),
            title: String::new(),
            word: String::new(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            note: String::new(),
            action: "Fire",
            enabled: false,
        };
    };
    let slot = &run.steps[index];
    let status = run.status_of(index);
    let inputs: Vec<(String, String, bool)> = run
        .input_rows(index)
        .into_iter()
        .map(|(name, tokens)| {
            let text = if tokens > 0 {
                format!("Holding {tokens}")
            } else {
                "No token".to_string()
            };
            (name, text, tokens > 0)
        })
        .collect();
    let missing: Vec<String> = inputs
        .iter()
        .filter(|row| !row.2)
        .map(|row| row.0.clone())
        .collect();
    let note = match status {
        StepStatus::Working => "Working. Outputs fill when the work ends.".to_string(),
        StepStatus::Ready => "Ready to fire.".to_string(),
        StepStatus::NeedsApproval => {
            let who = slot.def.person.as_ref().map_or("", |p| p.name.as_str());
            format!("Waiting for {who} to approve.")
        }
        StepStatus::WaitingForInputs | StepStatus::Fired if !missing.is_empty() => {
            format!("Needs {}.", missing.join(", "))
        }
        _ => "Inputs are held by another step.".to_string(),
    };
    PopoverView {
        open: true,
        index,
        anchor: card_id(uid, index),
        title: slot.def.label.clone(),
        word: status.word().to_string(),
        inputs,
        outputs: run.output_labels(index),
        note,
        action: if slot.def.person.is_some() {
            "Approve"
        } else {
            "Fire"
        },
        enabled: status.can_fire(),
    }
}

fn build_view(
    run: &Net,
    uid: usize,
    name: &str,
    selected: Option<usize>,
    available: Option<f64>,
) -> View {
    let (natural_w, natural_h) = natural_size(run);
    let scale = fit_scale(natural_w, available);
    let tokens = run.tokens_in_flight();
    let fired = run.fired_count();
    let total = run.step_count();
    let status = run.run_status();
    let open = selected.filter(|&i| i < total);
    View {
        summary: format!(
            "{name}, {tokens} tokens in flight, {fired} of {total} fired, {}",
            status.word()
        ),
        status_key: status.key(),
        status_word: status.word(),
        tokens,
        fired,
        total,
        pause_label: if run.is_paused() { "Resume" } else { "Pause" },
        view_box: format!("0 0 {natural_w:.1} {natural_h:.1}"),
        fit_style: format!(
            "width:{:.1}px;height:{:.1}px;",
            natural_w * scale,
            natural_h * scale
        ),
        stage_style: format!(
            "width:{natural_w:.1}px;height:{natural_h:.1}px;transform:scale({scale:.4});"
        ),
        arcs: arc_views(run),
        places: place_views(run),
        cards: card_views(run, uid, open),
        popover: popover_view(run, uid, open),
    }
}

/// A place, a step and the arcs between them: a left-to-right dependency net with a head of counters and controls.
/// The run is driven by its own clock and restarts after a pause when `loop_run` is set.
#[component]
pub fn TokenReadinessNet(
    #[props(into)] run_name: String,
    places: Vec<Place>,
    transitions: Vec<Transition>,
    #[props(default)] auto_run: Vec<AutoRun>,
    #[props(default = true)] loop_run: bool,
    /// Milliseconds a plain step works; an agent step works for twice as long. Defaults to 1200.
    #[props(default)]
    step_duration: Option<u32>,
    /// Called with the transition id each time a step completes.
    #[props(default)]
    on_fire: Option<EventHandler<String>>,
    #[props(default, into)] class_name: String,
) -> Element {
    let base_ms = step_duration.unwrap_or(DEFAULT_STEP_MS);
    let uid = use_hook(next_id);
    let mut net: NetSignal =
        use_signal(|| Net::new(&places, &transitions, &auto_run, loop_run, base_ms));
    let mut selected = use_signal(|| None::<usize>);
    let live = use_signal(String::new);
    let view_id = format!("kit-trn-view-{uid}");
    let available = use_element_width(view_id.clone());

    use_effect(use_reactive(
        (&places, &transitions, &auto_run, &loop_run, &step_duration),
        move |(places, transitions, auto_run, loop_run, step_duration)| {
            net.set(Net::new(
                &places,
                &transitions,
                &auto_run,
                loop_run,
                step_duration.unwrap_or(DEFAULT_STEP_MS),
            ));
            selected.set(None);
        },
    ));

    use_hook(move || {
        if cfg!(target_arch = "wasm32") {
            spawn(async move {
                loop {
                    sleep(TICK_MS).await;
                    let busy = match &*net.peek() {
                        Ok(run) => run.is_busy(),
                        Err(_) => false,
                    };
                    if busy {
                        apply(net, live, on_fire, |run| run.advance(TICK_MS));
                    }
                }
            });
        }
    });

    let built = net();
    let view = built
        .as_ref()
        .ok()
        .map(|run| build_view(run, uid, &run_name, selected(), available));
    let error = built.as_ref().err().map(ToString::to_string);
    let popover_index = view.as_ref().map_or(0, |v| v.popover.index);
    let enabled = view.as_ref().is_some_and(|v| v.popover.enabled);
    let action_disabled = (!enabled).to_string();
    let live_text = live();
    let root_class = class_list("kit-trn", &class_name);

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        div { class: "{root_class}",
            if let Some(view) = view {
                div { class: "kit-trn__head",
                    h3 { class: "kit-trn__name", "{run_name}" }
                    div { class: "kit-trn__counters",
                        span { class: "kit-trn__status", "data-status": "{view.status_key}", "{view.status_word}" }
                        span { class: "kit-trn__counter", "{view.tokens} tokens in flight" }
                        span { class: "kit-trn__counter", "{view.fired}/{view.total} fired" }
                    }
                    div { class: "kit-trn__controls",
                        Button {
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            label: view.pause_label.to_string(),
                            onclick: move |_| apply(net, live, on_fire, |run| {
                                let paused = run.is_paused();
                                run.set_paused(!paused);
                            }),
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            label: "Reset".to_string(),
                            onclick: move |_| apply(net, live, on_fire, |run| run.reset()),
                        }
                    }
                }
                div { id: "{view_id}", class: "kit-trn__viewport", role: "region", aria_label: "{view.summary}",
                    div { class: "kit-trn__fit", style: "{view.fit_style}",
                        div { class: "kit-trn__stage", style: "{view.stage_style}",
                            svg { class: "kit-trn__arcs", view_box: "{view.view_box}", "aria-hidden": "true", "focusable": "false",
                                for arc in view.arcs.iter() {
                                    g { key: "{arc.key}",
                                        path { class: "kit-trn__arc", d: "{arc.d}" }
                                        path { class: "kit-trn__tip", d: "{arc.tip}" }
                                        if let Some(light) = arc.light {
                                            path { class: "{light}", d: "{arc.d}" }
                                        }
                                    }
                                }
                            }
                            for place in view.places.iter() {
                                span { key: "{place.key}", class: "kit-trn__place", role: "img",
                                    title: "{place.title}", "aria-label": "{place.title}", style: "{place.style}",
                                    "data-end": place.end.then_some("true"),
                                    "data-holding": place.holding.then_some("true"),
                                    "data-done": place.done.then_some("true"),
                                    for dot in place.dots.iter() {
                                        span { key: "{dot}", class: "kit-trn__dot", style: "{dot}" }
                                    }
                                    if place.done {
                                        span { class: "kit-trn__mark", "aria-hidden": "true",
                                            svg { view_box: "0 0 16 16", "aria-hidden": "true", "focusable": "false",
                                                path { d: "M3.5 8.5l3 3 6-6", fill: "none", stroke: "currentColor", "stroke-width": "2" }
                                            }
                                        }
                                    }
                                }
                            }
                            for place in view.places.iter() {
                                span { key: "{place.key}-label", class: "kit-trn__place-label", style: "{place.label_style}", "{place.label}" }
                            }
                            for card in view.cards.into_iter() {
                                button {
                                    key: "{card.key}",
                                    id: "{card.id}",
                                    r#type: "button",
                                    class: "kit-trn__step",
                                    style: "{card.style}",
                                    "aria-label": "{card.aria}",
                                    "aria-haspopup": "dialog",
                                    "aria-expanded": "{card.open}",
                                    "data-status": "{card.status_key}",
                                    "data-kind": "{card.kind}",
                                    onclick: move |_| selected.set(Some(card.index)),
                                    span { class: "kit-trn__top", "aria-hidden": "true",
                                        span { class: "kit-trn__tile", "data-kind": "{card.kind}",
                                            if let Some(photo) = card.photo.clone() {
                                                img { src: "{photo}", alt: "" }
                                            }
                                            if card.photo.is_none() && !card.initials.is_empty() {
                                                span { "{card.initials}" }
                                            }
                                            if card.mark {
                                                svg { class: "kit-trn__mark-glyph", view_box: "0 0 16 16", "focusable": "false",
                                                    path { d: "M8 1.5l1.6 3.9 3.9 1.6-3.9 1.6L8 12.5 6.4 8.6 2.5 7l3.9-1.6z", fill: "currentColor" }
                                                }
                                            }
                                        }
                                        span { class: "kit-trn__labels",
                                            span { class: "kit-trn__step-name", "{card.name}" }
                                            if !card.who.is_empty() {
                                                span { class: "kit-trn__who", "{card.who}" }
                                            }
                                        }
                                    }
                                    span { class: "kit-trn__mid", "aria-hidden": "true",
                                        svg { class: "kit-trn__ring", view_box: "0 0 24 24", "focusable": "false",
                                            circle { class: "kit-trn__ring-track", cx: "12", cy: "12", r: "9" }
                                            circle { class: "kit-trn__ring-fill", cx: "12", cy: "12", r: "9", style: "{card.ring_style}" }
                                        }
                                        span { "{card.inputs_text}" }
                                    }
                                    span { class: "kit-trn__foot", "aria-hidden": "true", "{card.status_word}" }
                                }
                            }
                        }
                    }
                }
                Popover {
                    open: view.popover.open,
                    onclose: move |_| selected.set(None),
                    side: Side::Bottom,
                    align: Align::Start,
                    anchor_id: Some(view.popover.anchor.clone()),
                    title: Some(rsx! { "{view.popover.title}" }),
                    description: Some(rsx! { "{view.popover.word}" }),
                    width: Some("300px".to_string()),
                    class: "kit-trn__pop".to_string(),
                    div { class: "kit-trn__pop-body",
                        p { class: "kit-trn__pop-h", "Needs" }
                        ul { class: "kit-trn__pop-list", "aria-label": "Inputs",
                            for (name, state, held) in view.popover.inputs.iter() {
                                li { key: "{name}", "data-held": "{held}",
                                    span { "{name}" }
                                    span { "{state}" }
                                }
                            }
                        }
                        p { class: "kit-trn__pop-h", "Gives" }
                        ul { class: "kit-trn__pop-list", "aria-label": "Outputs",
                            for name in view.popover.outputs.iter() {
                                li { key: "{name}", span { "{name}" } }
                            }
                        }
                        p { class: "kit-trn__pop-note", "{view.popover.note}" }
                        button {
                            class: "kit-trn__action",
                            r#type: "button",
                            "aria-disabled": "{action_disabled}",
                            onclick: move |_| {
                                if enabled {
                                    apply(net, live, on_fire, move |run| {
                                        run.fire(popover_index);
                                    });
                                }
                            },
                            "{view.popover.action}"
                        }
                    }
                }
            }
            if let Some(message) = error {
                p { class: "kit-trn__error", role: "alert", "Net not built: {message}" }
            }
            div { class: "kit-sr", role: "status", "aria-live": "polite", "{live_text}" }
        }
    }
}
