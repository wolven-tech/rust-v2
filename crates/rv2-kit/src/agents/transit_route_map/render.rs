//! Rendering for the transit route map: the component, its cards, stops, routes
//! and markers. The layout and state rules it draws from live in the parent module.

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, focus_after_frame, next_id};

use super::*;

const CSS: Asset = asset!("/assets/transit-route-map.css");

/// Sets the card's `data-side` to `below` when it fits under the anchor in the
/// viewport, else `above`. With no renderer (SSR, tests) it does nothing.
fn place_card(card: &str, anchor: &str) {
    #[cfg(target_arch = "wasm32")]
    place_card_web(card, anchor);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (card, anchor);
}

#[cfg(target_arch = "wasm32")]
fn place_card_web(card: &str, anchor: &str) {
    use wasm_bindgen::JsCast;

    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let (Some(card), Some(anchor)) = (
        document.get_element_by_id(card),
        document.get_element_by_id(anchor),
    ) else {
        return;
    };
    let Ok(card) = card.dyn_into::<web_sys::HtmlElement>() else {
        return;
    };
    let bottom = anchor.get_bounding_client_rect().bottom();
    let viewport = web_sys::window()
        .and_then(|window| window.inner_height().ok())
        .and_then(|height| height.as_f64())
        .unwrap_or(0.0);
    let fits = bottom + 16.0 + f64::from(card.offset_height()) <= viewport;
    let _ = card.set_attribute("data-side", if fits { "below" } else { "above" });
}

/// Open, select and close, shared by stops, routes and cards.
#[derive(Clone, Copy)]
struct Ctl {
    open: Signal<Option<Target>>,
    opener: Signal<String>,
    on_select: Option<EventHandler<Option<Selection>>>,
}

impl Ctl {
    fn is_open(self) -> bool {
        self.open.peek().is_some()
    }

    /// Replaces any open card with this one; `on_select` fires once, with the new target.
    fn show(self, target: Target, sel: Selection, opener: String) {
        let mut open = self.open;
        let mut opener_sig = self.opener;
        opener_sig.set(opener);
        open.set(Some(target));
        if let Some(h) = self.on_select {
            h.call(Some(sel));
        }
    }

    fn toggle(self, target: Target, sel: Selection, opener: String, refocus: bool) {
        let current: Option<Target> = (*self.open.peek()).clone();
        if current.as_ref() == Some(&target) {
            self.hide(refocus);
        } else {
            self.show(target, sel, opener);
        }
    }

    fn hide(self, refocus: bool) {
        if !self.is_open() {
            return;
        }
        let mut open = self.open;
        open.set(None);
        if let Some(h) = self.on_select {
            h.call(None);
        }
        if refocus {
            let opener = (*self.opener.peek()).clone();
            focus_after_frame(&opener);
        }
    }
}

/// The arguments of a card, computed from the model before rendering.
#[derive(Clone, Debug, PartialEq)]
struct CardView {
    id: String,
    focus_id: String,
    close_id: String,
    approve_id: String,
    reject_id: String,
    label: String,
    title: String,
    style: String,
    badge: Option<StopState>,
    duration: Option<String>,
    model: Option<String>,
    logo: Option<String>,
    lines: Vec<(String, String)>,
    tools: Vec<ToolMark>,
    detail: Option<String>,
    stops: Vec<(String, StopState)>,
    decide: bool,
    station: Option<Station>,
}

fn card_view(
    model: &Model,
    states: &[StopState],
    target: &Target,
    scope: &str,
    decidable: bool,
) -> Option<CardView> {
    let id = format!("{scope}-card");
    let close_id = format!("{scope}-close");
    let approve_id = format!("{scope}-approve");
    let reject_id = format!("{scope}-reject");
    let base = CardView {
        id: id.clone(),
        focus_id: close_id.clone(),
        close_id,
        approve_id: approve_id.clone(),
        reject_id,
        label: String::new(),
        title: String::new(),
        style: String::new(),
        badge: None,
        duration: None,
        model: None,
        logo: None,
        lines: Vec::new(),
        tools: Vec::new(),
        detail: None,
        stops: Vec::new(),
        decide: false,
        station: None,
    };
    match target {
        Target::Station(sid) => {
            let si = model.stations.iter().position(|s| s.id == *sid)?;
            let station = &model.stations[si];
            let state = states[si];
            let decide = state == StopState::Waiting && decidable;
            let lines = visits(model, si)
                .into_iter()
                .map(|(r, j)| {
                    let route = &model.routes[r];
                    let text = format!("{}, stop {} of {}", route.name, j + 1, route.stops.len());
                    (route.color.clone(), text)
                })
                .collect();
            let (x, y) = model.xy[si];
            Some(CardView {
                focus_id: if decide {
                    approve_id
                } else {
                    base.close_id.clone()
                },
                label: station.label.clone(),
                title: station.label.clone(),
                style: card_style(x, y, model),
                badge: Some(state),
                duration: station.duration.clone(),
                lines,
                tools: station.tools.clone(),
                detail: station.detail.clone(),
                decide,
                station: Some(station.clone()),
                ..base
            })
        }
        Target::Route(rid) => {
            let route = model.routes.iter().find(|r| r.id == *rid)?;
            let anchor = route.marker.map_or(route.stops[0], |m| route.stops[m]);
            let (x, y) = model.xy[anchor];
            let stops = route
                .stops
                .iter()
                .map(|&s| (model.stations[s].label.clone(), states[s]))
                .collect();
            Some(CardView {
                label: route.name.clone(),
                title: route.name.clone(),
                style: card_style(x, y, model),
                model: route.model.clone(),
                logo: route.logo.clone(),
                lines: vec![(route.color.clone(), position_text(model, route))],
                stops,
                ..base
            })
        }
    }
}

fn seg_line(seg: Seg, class: &'static str, style: String) -> Element {
    rsx! {
        line {
            class,
            x1: seg.x1.to_string(),
            y1: seg.y1.to_string(),
            x2: seg.x2.to_string(),
            y2: seg.y2.to_string(),
            style,
        }
    }
}

/// One route as SVG: a faded base, a fill that follows the marker, and a wide
/// transparent hit line. The group takes the pointer, so its lines need no events.
#[derive(Clone, Debug, PartialEq)]
struct RouteView {
    index: usize,
    target: Target,
    sel: Selection,
    pill_dom: String,
    name: String,
    color: String,
    status: RouteStatus,
    aria: String,
    expanded: bool,
    dim: bool,
    segs: Vec<Seg>,
    marker: Option<MarkerView>,
}

#[derive(Clone, Debug, PartialEq)]
struct MarkerView {
    key: String,
    style: String,
    dim: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct StopView {
    dom: String,
    target: Target,
    sel: Selection,
    label: String,
    style: String,
    state: StopState,
    pos: LabelPos,
    aria: String,
    dim: bool,
    rings: Vec<String>,
    interchange: bool,
}

fn route_views(
    model: &Model,
    segs: &[Vec<Seg>],
    focus: Option<&Focus>,
    scope: &str,
) -> Vec<RouteView> {
    model
        .routes
        .iter()
        .enumerate()
        .map(|(r, route)| {
            let target = Target::Route(route.id.clone());
            let marker = route.marker.map(|m| {
                let (x, y) = model.xy[route.stops[m]];
                MarkerView {
                    key: route.id.clone(),
                    style: format!(
                        "left: {}%; top: {}%; --kit-trm-route: {}",
                        pct(x, model.width),
                        pct(y, model.height),
                        route.color
                    ),
                    dim: route_dimmed(model, route, focus),
                }
            });
            RouteView {
                index: r,
                expanded: focus.is_some_and(|f| f.carded && f.target == target),
                target,
                sel: Selection::Route(route.source.clone()),
                pill_dom: format!("{scope}-pill-{r}"),
                name: route.name.clone(),
                color: route.color.clone(),
                status: route.status,
                aria: route_aria(model, route),
                dim: route_dimmed(model, route, focus),
                segs: segs[r].clone(),
                marker,
            }
        })
        .collect()
}

fn stop_views(
    model: &Model,
    states: &[StopState],
    pos: &[LabelPos],
    focus: Option<&Focus>,
    scope: &str,
) -> Vec<StopView> {
    (0..model.stations.len())
        .map(|si| {
            let station = &model.stations[si];
            let through: Vec<&RouteModel> = visits(model, si)
                .into_iter()
                .map(|(r, _)| &model.routes[r])
                .collect();
            let color = through
                .iter()
                .find(|r| r.marker.is_some_and(|m| r.stops[m] == si))
                .or(through.first())
                .map_or_else(|| "var(--kit-rule)".to_string(), |r| r.color.clone());
            let (x, y) = model.xy[si];
            let delay = model.routes.len() * 140 + si * 30;
            StopView {
                dom: format!("{scope}-stop-{si}"),
                target: Target::Station(station.id.clone()),
                sel: Selection::Station(station.clone()),
                label: station.label.clone(),
                style: format!(
                    "left: {}%; top: {}%; --kit-trm-route: {color}; animation-delay: {delay}ms",
                    pct(x, model.width),
                    pct(y, model.height)
                ),
                state: states[si],
                pos: pos[si],
                aria: station_aria(model, si, states[si]),
                dim: station_dimmed(model, si, focus),
                rings: through.iter().map(|r| r.color.clone()).collect(),
                interchange: through.len() > 1,
            }
        })
        .collect()
}

fn stop_el(
    view: StopView,
    ctl: Ctl,
    mut via_key: Signal<bool>,
    mut hover: Signal<Option<Target>>,
) -> Element {
    let click_target = view.target.clone();
    let click_sel = view.sel.clone();
    let click_dom = view.dom.clone();
    let enter = view.target.clone();
    let focus_target = view.target.clone();
    let light = match view.state {
        StopState::Waiting => Some("waiting"),
        StopState::Failed => Some("failed"),
        _ => None,
    };
    rsx! {
        button {
            id: view.dom.clone(),
            r#type: "button",
            class: "kit-trm__stop",
            style: view.style.clone(),
            "data-state": view.state.key(),
            "data-pos": view.pos.key(),
            "data-interchange": view.interchange.to_string(),
            "data-dim": view.dim.to_string(),
            "aria-label": view.aria.clone(),
            "aria-haspopup": "dialog",
            onmousedown: move |_| via_key.set(false),
            onkeydown: move |event: KeyboardEvent| {
                let activates = match event.key() {
                    Key::Enter => true,
                    Key::Character(c) => c == " ",
                    _ => false,
                };
                if activates {
                    via_key.set(true);
                }
            },
            onclick: move |event: MouseEvent| {
                event.stop_propagation();
                let refocus = *via_key.peek();
                ctl.toggle(click_target.clone(), click_sel.clone(), click_dom.clone(), refocus);
            },
            onfocus: move |_| hover.set(Some(focus_target.clone())),
            onblur: move |_| hover.set(None),
            onmouseenter: move |_| hover.set(Some(enter.clone())),
            onmouseleave: move |_| hover.set(None),
            for (k, color) in view.rings.iter().enumerate() {
                span {
                    class: "kit-trm__ring",
                    style: format!("--kit-trm-route: {color}; --kit-trm-k: {k}"),
                    "aria-hidden": "true",
                }
            }
            span { class: "kit-trm__dot", "aria-hidden": "true" }
            if let Some(light) = light {
                span { class: "kit-trm__light", "data-status": light, "aria-hidden": "true" }
            }
            span { class: "kit-trm__name", "aria-hidden": "true", {view.label.clone()} }
        }
    }
}

fn pill_el(
    view: RouteView,
    ctl: Ctl,
    mut via_key: Signal<bool>,
    mut hover: Signal<Option<Target>>,
) -> Element {
    let click_target = view.target.clone();
    let click_sel = view.sel.clone();
    let click_dom = view.pill_dom.clone();
    let enter = view.target.clone();
    let focus_target = view.target.clone();
    rsx! {
        button {
            id: view.pill_dom.clone(),
            r#type: "button",
            class: "kit-trm__pill",
            style: format!("--kit-trm-route: {}", view.color),
            "data-status": view.status.key(),
            "aria-expanded": view.expanded.to_string(),
            "aria-label": view.aria.clone(),
            onmousedown: move |_| via_key.set(false),
            onkeydown: move |event: KeyboardEvent| {
                let activates = match event.key() {
                    Key::Enter => true,
                    Key::Character(c) => c == " ",
                    _ => false,
                };
                if activates {
                    via_key.set(true);
                }
            },
            onclick: move |event: MouseEvent| {
                event.stop_propagation();
                let refocus = *via_key.peek();
                ctl.toggle(click_target.clone(), click_sel.clone(), click_dom.clone(), refocus);
            },
            onfocus: move |_| hover.set(Some(focus_target.clone())),
            onblur: move |_| hover.set(None),
            onmouseenter: move |_| hover.set(Some(enter.clone())),
            onmouseleave: move |_| hover.set(None),
            span { class: "kit-trm__swatch", "aria-hidden": "true" }
            span { class: "kit-trm__pill-name", {view.name.clone()} }
            span { class: "kit-trm__status", "aria-hidden": "true" }
        }
    }
}

fn route_el(view: RouteView, ctl: Ctl, mut hover: Signal<Option<Target>>) -> Element {
    let click_target = view.target.clone();
    let click_sel = view.sel.clone();
    let click_dom = view.pill_dom.clone();
    let enter = view.target.clone();
    rsx! {
        g {
            key: "{view.pill_dom}",
            class: "kit-trm__route",
            style: format!("--kit-trm-route: {}; --kit-trm-i: {}", view.color, view.index),
            "data-status": view.status.key(),
            "data-dim": view.dim.to_string(),
            onmouseenter: move |_| hover.set(Some(enter.clone())),
            onmouseleave: move |_| hover.set(None),
            onclick: move |event: MouseEvent| {
                event.stop_propagation();
                ctl.toggle(click_target.clone(), click_sel.clone(), click_dom.clone(), false);
            },
            for seg in view.segs.iter().copied() {
                {seg_line(seg, "kit-trm__base", String::new())}
            }
            for seg in view.segs.iter().copied() {
                {
                    let offset = if seg.filled { 0.0 } else { seg.len };
                    seg_line(
                        seg,
                        "kit-trm__fill",
                        format!("stroke-dasharray: {0} {0}; stroke-dashoffset: {offset}", seg.len),
                    )
                }
            }
            for seg in view.segs.iter().copied() {
                {seg_line(seg, "kit-trm__hit", String::new())}
            }
        }
    }
}

fn marker_el(view: MarkerView) -> Element {
    rsx! {
        span {
            key: "{view.key}",
            class: "kit-trm__marker",
            style: view.style,
            "data-dim": view.dim.to_string(),
            "aria-hidden": "true",
            span { class: "kit-trm__pulse" }
            span { class: "kit-trm__mark-core" }
        }
    }
}

fn card_el(
    view: CardView,
    ctl: Ctl,
    on_approve: Option<EventHandler<Station>>,
    on_reject: Option<EventHandler<Station>>,
) -> Element {
    let approve_station = view.station.clone();
    let reject_station = view.station.clone();
    rsx! {
        div {
            id: view.id.clone(),
            class: "kit-trm__card",
            role: "dialog",
            "aria-label": view.label.clone(),
            "data-side": "below",
            style: view.style.clone(),
            onclick: move |event: MouseEvent| event.stop_propagation(),
            div { class: "kit-trm__card-head",
                if let Some(state) = view.badge {
                    span { class: "kit-trm__badge", "data-state": state.key(), {state.word()} }
                }
                if let Some(duration) = view.duration.clone() {
                    span { class: "kit-trm__duration", {duration} }
                }
            }
            h3 { class: "kit-trm__card-title", {view.title.clone()} }
            if let Some(model) = view.model.clone() {
                p { class: "kit-trm__model",
                    if let Some(logo) = view.logo.clone() {
                        img { class: "kit-trm__logo", src: logo, alt: "", "aria-hidden": "true" }
                    }
                    span { {model} }
                }
            }
            for (color, text) in view.lines.clone() {
                p { class: "kit-trm__position", style: format!("--kit-trm-route: {color}"), {text} }
            }
            if let Some(detail) = view.detail.clone() {
                p { class: "kit-trm__detail", {detail} }
            }
            if !view.tools.is_empty() {
                ul { class: "kit-trm__tools", "aria-label": "Tools",
                    for tool in view.tools.clone() {
                        li {
                            if let Some(mark) = tool.mark.clone() {
                                img { class: "kit-trm__tool-mark", src: mark, alt: "", "aria-hidden": "true" }
                            }
                            {tool.name.clone()}
                        }
                    }
                }
            }
            if !view.stops.is_empty() {
                ol { class: "kit-trm__stops", "aria-label": "Stops",
                    for (label, state) in view.stops.clone() {
                        li { "data-state": state.key(),
                            span { class: "kit-trm__stop-name", {label} }
                            span { class: "kit-trm__stop-state", {state.word()} }
                        }
                    }
                }
            }
            if view.decide {
                div { class: "kit-trm__decide", role: "group", "aria-label": "Decision",
                    button {
                        id: view.approve_id.clone(),
                        r#type: "button",
                        class: "kit-trm__approve",
                        onclick: move |event: MouseEvent| {
                            event.stop_propagation();
                            if let (Some(h), Some(s)) = (on_approve, approve_station.clone()) {
                                h.call(s);
                            }
                            ctl.hide(true);
                        },
                        "Approve"
                    }
                    button {
                        id: view.reject_id.clone(),
                        r#type: "button",
                        class: "kit-trm__reject",
                        onclick: move |event: MouseEvent| {
                            event.stop_propagation();
                            if let (Some(h), Some(s)) = (on_reject, reject_station.clone()) {
                                h.call(s);
                            }
                            ctl.hide(true);
                        },
                        "Reject"
                    }
                }
            }
            button {
                id: view.close_id.clone(),
                r#type: "button",
                class: "kit-trm__close",
                onclick: move |event: MouseEvent| {
                    event.stop_propagation();
                    ctl.hide(true);
                },
                "Close"
            }
        }
    }
}

/// A map of one multi-agent run: routes as coloured lines, stops at their grid
/// places, a marker on each running route, and one card open at a time.
#[component]
pub fn TransitRouteMap(
    stations: Vec<Station>,
    routes: Vec<Route>,
    #[props(into)] heading: String,
    #[props(default, into)] class_name: String,
    #[props(default)] on_approve: Option<EventHandler<Station>>,
    #[props(default)] on_reject: Option<EventHandler<Station>>,
    #[props(default)] on_select: Option<EventHandler<Option<Selection>>>,
) -> Element {
    let uid = use_hook(next_id);
    let scope = format!("kit-trm-{uid}");
    let model = resolve(&stations, &routes);
    let states = station_states(&model);
    let label_pos = place_labels(&model);
    let segs = route_segments(&model);

    let open = use_signal(|| None::<Target>);
    let opener = use_signal(String::new);
    let hover = use_signal(|| None::<Target>);
    let via_key = use_signal(|| false);
    let ctl = Ctl {
        open,
        opener,
        on_select,
    };

    let card_target = open();
    let focus = match (card_target.clone(), hover()) {
        (Some(target), _) => Some(Focus {
            target,
            carded: true,
        }),
        (None, Some(target)) => Some(Focus {
            target,
            carded: false,
        }),
        (None, None) => None,
    };
    let decidable = on_approve.is_some() && on_reject.is_some();
    let card = card_target
        .as_ref()
        .and_then(|target| card_view(&model, &states, target, &scope, decidable));
    let card_dom = format!("{scope}-card");
    let anchor_dom = card_target
        .as_ref()
        .and_then(|t| anchor_station(&model, t))
        .map(|si| format!("{scope}-stop-{si}"))
        .unwrap_or_default();
    let focus_dom = card
        .as_ref()
        .map(|c| c.focus_id.clone())
        .unwrap_or_default();
    let open_key = card_target.as_ref().map(Target::key);

    use_effect(use_reactive(
        (&open_key, &anchor_dom, &focus_dom),
        move |(key, anchor, focus_id)| {
            if key.is_none() {
                return;
            }
            place_card(&card_dom, &anchor);
            if *via_key.peek() {
                focus_after_frame(&focus_id);
            }
        },
    ));

    let stops = stop_views(&model, &states, &label_pos, focus.as_ref(), &scope);
    let route_list = route_views(&model, &segs, focus.as_ref(), &scope);
    let legend = route_list.clone();
    let markers: Vec<MarkerView> = route_list.iter().filter_map(|r| r.marker.clone()).collect();
    let canvas = !model.stations.is_empty() && !model.routes.is_empty();
    let canvas_style = format!(
        "aspect-ratio: {w} / {h}; max-width: {w}px; --kit-trm-u: min(1px, calc(100cqw / {w}))",
        w = model.width,
        h = model.height
    );
    let view_box = format!("0 0 {} {}", model.width, model.height);
    let class = class_list("kit-trm", &class_name);

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class,
            "aria-label": "{heading}",
            onclick: move |_| ctl.hide(false),
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape && ctl.is_open() {
                    event.prevent_default();
                    ctl.hide(true);
                }
            },
            header { class: "kit-trm__head",
                h2 { class: "kit-trm__title", {heading.clone()} }
            }
            div { class: "kit-trm__legend", role: "group", "aria-label": "Routes",
                for view in legend {
                    {pill_el(view, ctl, via_key, hover)}
                }
            }
            if canvas {
                div { class: "kit-trm__frame",
                    div { class: "kit-trm__canvas", style: canvas_style,
                        svg { class: "kit-trm__lines", view_box, "aria-hidden": "true",
                            for view in route_list {
                                {route_el(view, ctl, hover)}
                            }
                        }
                        for view in stops {
                            {stop_el(view, ctl, via_key, hover)}
                        }
                        for marker in markers {
                            {marker_el(marker)}
                        }
                        if let Some(view) = card {
                            {card_el(view, ctl, on_approve, on_reject)}
                        }
                    }
                }
            }
        }
    }
}
