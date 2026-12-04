//! Ownership and escalation chart: who in a mixed team owns which agents, who
//! reports to whom, and which agent is waiting on a person. People and agents
//! share one hierarchy, so the chart shows span of control, which agent is
//! blocked and which person has to act.
//!
//! Design choice: the view is chosen by measuring the canvas. The tree is used
//! when its minimum width fits; otherwise the same cards become an indented
//! list with a left rail. Before the first measurement (SSR, tests) the tree is
//! rendered.
//! Design choice: connectors are CSS on the rendered cards, so they need no
//! measurement and cannot drift from the layout.
//! Design choice: a cycle in `parent` links is broken by lifting the first node
//! in input order that no top-level node reaches to the top; the rest of its
//! cycle hangs below it. Duplicate ids keep their first occurrence.
//! Design choice: an escalation without `to` goes to the nearest person above
//! `from`. A `to` is drawn only when it names a person above `from`, because a
//! request travels up its own line and has no line to a node elsewhere.
//! Design choice: Approve and Reply live in the card's details, so each request
//! has one set of controls. The person's request strip carries the requester
//! and the label.
//! Design choice: arrival is decided against every id seen since mount. A reused
//! id never re-announces or re-pulses while it stays in the set, and an id that
//! is removed and added back is treated as already seen.
//! Not implemented: the rv2-affect dialog primitive; details are an inline panel,
//! as delegation_card_tree does it.
//! Not implemented: the arrowhead on the list view's rail; the list draws a tick
//! and the hollow dot only.
//! Browser checks: cards rise in hierarchy order and each line draws from child
//! to parent; a new escalation lights its agent's line, pulses the person card
//! and sheens the strip once; Enter opens details with focus on Approve and
//! Escape returns focus to the card; Arrow, Home and End move in both views;
//! narrowing the window switches to the list with no horizontal page scroll;
//! reduced motion leaves the highlighted line and the strip only.

use dioxus::prelude::*;

use crate::agents::single_run_status_card::initial_of;
use crate::internal::{KIT_CSS, class_list, focus_after_frame, next_id, use_element_width};

mod model;
pub use model::*;

const CSS: Asset = asset!("/assets/ownership-escalation-chart.css");

fn focus_mounted(event: MountedEvent) {
    let node = event.data();
    spawn(async move {
        let _ = node.set_focus(true).await;
    });
}

struct View<'a> {
    uid: usize,
    tree: bool,
    nodes: &'a [Node],
    h: &'a Hierarchy,
    escalations: &'a [Escalation],
    routes: &'a [Route],
    raised: &'a [usize],
    incoming: &'a [usize],
    carry: &'a [bool],
    chain: &'a [usize],
    lit: Option<usize>,
    arrived: &'a [String],
    roving: Option<String>,
    open: Signal<Option<String>>,
    lit_id: Signal<Option<String>>,
    roving_sig: Signal<Option<String>>,
    on_approve: Option<EventHandler<Escalation>>,
    on_reply: Option<EventHandler<Escalation>>,
}

fn focus_state(view: &View<'_>, i: usize) -> &'static str {
    match view.lit {
        None => "none",
        Some(lit) if lit == i => "lift",
        Some(_) if view.chain.contains(&i) => "chain",
        Some(_) => "dim",
    }
}

fn is_arrived(view: &View<'_>, route: &Route) -> bool {
    view.arrived
        .contains(&view.escalations[route.escalation].id)
}

fn item(view: &View<'_>, i: usize) -> Element {
    let node = &view.nodes[i];
    let id = node.id.clone();
    let dom = item_dom_id(view.uid, &id);
    let person = node.kind == NodeKind::Person;
    let raised = view.raised[i];
    let (led, owned) = child_counts(view.nodes, view.h, i);
    let status = effective_status(node, raised);
    let waiting = if person { view.incoming[i] } else { raised };
    let label = card_label(node, status, owned, led, waiting);
    let level = view.tree.then(|| (view.h.depth[i] + 1).to_string());
    let pos = view.tree.then(|| (view.h.position[i] + 1).to_string());
    let size = view.tree.then(|| siblings_len(view.h, i).to_string());
    let role = if view.tree { "treeitem" } else { "listitem" };
    let group_role = if view.tree { "group" } else { "list" };
    let tab = if view.roving.as_deref() == Some(id.as_str()) {
        "0"
    } else {
        "-1"
    };
    let state = if person { "person" } else { status.as_str() };
    let kind = if person { "person" } else { "agent" };
    let carrying = view.carry[i];
    let carry_attr = if carrying { "true" } else { "false" };
    let focus = focus_state(view, i);
    let style = format!(
        "--kit-osc-rank: {}; --kit-osc-accent: {}",
        view.h.rank[i],
        accent_value(node)
    );
    let depth_link = view.h.depth[i] > 0;
    let mut open = view.open;
    let is_open = open() == Some(id.clone());
    let mut lit_id = view.lit_id;
    let mut roving = view.roving_sig;
    let body = if person {
        person_body(view, i, led, owned)
    } else {
        agent_body(view, i, status)
    };
    let details = if is_open {
        details_panel(view, i, status, led, owned)
    } else {
        rsx! {}
    };
    let kids: Vec<Element> = view.h.children[i].iter().map(|&c| item(view, c)).collect();
    let focus_id = id.clone();
    let blur_id = id.clone();
    let enter_id = id.clone();
    let leave_id = id.clone();
    let click_id = id.clone();

    rsx! {
        li {
            id: "{dom}",
            class: "kit-osc__item",
            role: "{role}",
            tabindex: "{tab}",
            "aria-level": level,
            "aria-posinset": pos,
            "aria-setsize": size,
            "aria-label": "{label}",
            "data-kind": "{kind}",
            "data-state": "{state}",
            "data-focus": "{focus}",
            "data-carrying": carry_attr,
            style: "{style}",
            onfocus: move |_| {
                lit_id.set(Some(focus_id.clone()));
                roving.set(Some(focus_id.clone()));
            },
            onblur: move |_| {
                if lit_id() == Some(blur_id.clone()) {
                    lit_id.set(None);
                }
            },
            onmouseenter: move |_| lit_id.set(Some(enter_id.clone())),
            onmouseleave: move |_| {
                if lit_id() == Some(leave_id.clone()) {
                    lit_id.set(None);
                }
            },
            if carrying {
                span { class: "kit-osc__carrier", "aria-hidden": "true" }
            }
            if depth_link {
                span { class: "kit-osc__link", "aria-hidden": "true" }
            }
            div {
                class: "kit-osc__card",
                onclick: move |_| {
                    let next = if open() == Some(click_id.clone()) {
                        None
                    } else {
                        Some(click_id.clone())
                    };
                    open.set(next);
                },
                {body}
            }
            {details}
            if !kids.is_empty() {
                ul { class: "kit-osc__children", role: "{group_role}",
                    for kid in kids {
                        {kid}
                    }
                }
            }
        }
    }
}

fn person_body(view: &View<'_>, i: usize, led: usize, owned: usize) -> Element {
    let node = &view.nodes[i];
    let pulses: Vec<Element> = view
        .routes
        .iter()
        .filter(|r| r.to == i && is_arrived(view, r))
        .map(|_| rsx! { span { class: "kit-osc__pulse", "aria-hidden": "true" } })
        .collect();
    let cells: Vec<Element> = pixel_cells(&node.id)
        .into_iter()
        .map(|on| {
            let class = if on {
                "kit-osc__px kit-osc__px--on"
            } else {
                "kit-osc__px"
            };
            rsx! { span { class: "{class}" } }
        })
        .collect();
    let mark = match &node.avatar {
        Some(src) => rsx! { img { class: "kit-osc__avatar", src: "{src}", alt: "" } },
        None => rsx! {
            span { class: "kit-osc__pixels", for cell in cells { {cell} } }
        },
    };
    let role = node.role.clone().filter(|r| !r.is_empty());
    let leads = (led > 0).then(|| plural(led, "person", "people"));
    let owns = (owned > 0).then(|| plural(owned, "agent", "agents"));
    let strips: Vec<Element> = view
        .routes
        .iter()
        .filter(|r| r.to == i)
        .map(|r| strip(view, r))
        .collect();
    let name = node.name.clone();
    rsx! {
        for pulse in pulses {
            {pulse}
        }
        div { class: "kit-osc__head",
            span { class: "kit-osc__mark", "aria-hidden": "true", {mark} }
            span { class: "kit-osc__text",
                span { class: "kit-osc__name", {name} }
                if let Some(text) = role {
                    span { class: "kit-osc__sub", {text} }
                }
                if let Some(text) = leads {
                    span { class: "kit-osc__fact", {text} }
                }
                if let Some(text) = owns {
                    span { class: "kit-osc__fact", {text} }
                }
            }
        }
        for row in strips {
            {row}
        }
    }
}

fn agent_body(view: &View<'_>, i: usize, status: AgentStatus) -> Element {
    let node = &view.nodes[i];
    let (shown, extra) = tool_tiles(node.tools.len());
    let tiles: Vec<Element> = node
        .tools
        .iter()
        .take(shown)
        .map(|tool| {
            let glyph = initial_of(&tool.name);
            let name = tool.name.clone();
            let logo = tool.logo.clone();
            rsx! {
                span { class: "kit-osc__tool", title: "{name}", "aria-hidden": "true",
                    if let Some(src) = logo {
                        img { class: "kit-osc__logo", src: "{src}", alt: "" }
                    } else {
                        {glyph}
                    }
                }
            }
        })
        .collect();
    let more = (extra > 0).then(|| format!("+{extra}"));
    let letter = initial_of(&node.name);
    let model = node.model.clone();
    let task = node.task.clone().filter(|t| !t.is_empty());
    let state = status.as_str();
    let word = status.word();
    let name = node.name.clone();
    rsx! {
        div { class: "kit-osc__head",
            span { class: "kit-osc__mark kit-osc__mark--agent", "aria-hidden": "true", {letter} }
            span { class: "kit-osc__text",
                span { class: "kit-osc__name", {name} }
                if let Some(model) = model {
                    span { class: "kit-osc__model",
                        if let Some(src) = model.maker_logo {
                            img { class: "kit-osc__logo", src: "{src}", alt: "" }
                        }
                        {model.name}
                    }
                }
            }
        }
        span { class: "kit-osc__status", "data-state": "{state}",
            span { class: "kit-osc__dot", "aria-hidden": "true" }
            {word}
        }
        if !tiles.is_empty() {
            span { class: "kit-osc__tools", "aria-hidden": "true",
                for tile in tiles {
                    {tile}
                }
                if let Some(text) = more {
                    span { class: "kit-osc__tool kit-osc__tool--more", {text} }
                }
            }
        }
        if let Some(text) = task {
            p { class: "kit-osc__task", {text} }
        }
    }
}

fn strip(view: &View<'_>, route: &Route) -> Element {
    let escalation = &view.escalations[route.escalation];
    let from = view.nodes[route.from].name.clone();
    let label = escalation.label.clone().filter(|l| !l.is_empty());
    let sheen = is_arrived(view, route);
    let cue = view.on_approve.is_some() || view.on_reply.is_some();
    rsx! {
        div { class: "kit-osc__strip",
            if sheen {
                span { class: "kit-osc__sheen", "aria-hidden": "true" }
            }
            span { class: "kit-osc__strip-from", {from} }
            if let Some(text) = label {
                span { class: "kit-osc__strip-label", {text} }
            }
            if cue {
                span { class: "kit-osc__strip-cue", "aria-hidden": "true", "Review" }
            }
        }
    }
}

fn request_block(view: &View<'_>, route: &Route, first: bool) -> Element {
    let escalation = view.escalations[route.escalation].clone();
    let from = view.nodes[route.from].name.clone();
    let label = escalation
        .label
        .clone()
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| "No detail given".to_string());
    let approve = view.on_approve;
    let reply = view.on_reply;
    let approve_focus = first && approve.is_some();
    let reply_focus = first && approve.is_none() && reply.is_some();
    let reply_item = escalation.clone();
    let approve_item = escalation;
    let aria = format!("Actions for {label}");
    rsx! {
        div { class: "kit-osc__request",
            span { class: "kit-osc__request-from", {from} }
            span { class: "kit-osc__request-label", {label} }
            div { class: "kit-osc__actions", role: "group", "aria-label": "{aria}",
                if let Some(handler) = reply {
                    button {
                        r#type: "button",
                        class: "kit-osc__action",
                        "data-action": "reply",
                        onmounted: move |event: MountedEvent| {
                            if reply_focus {
                                focus_mounted(event);
                            }
                        },
                        onclick: move |_| handler.call(reply_item.clone()),
                        "Reply"
                    }
                }
                if let Some(handler) = approve {
                    button {
                        r#type: "button",
                        class: "kit-osc__action kit-osc__action--primary",
                        "data-action": "approve",
                        onmounted: move |event: MountedEvent| {
                            if approve_focus {
                                focus_mounted(event);
                            }
                        },
                        onclick: move |_| handler.call(approve_item.clone()),
                        "Approve"
                    }
                }
            }
        }
    }
}

fn details_panel(
    view: &View<'_>,
    i: usize,
    status: AgentStatus,
    led: usize,
    owned: usize,
) -> Element {
    let node = &view.nodes[i];
    let person = node.kind == NodeKind::Person;
    let dom = item_dom_id(view.uid, &node.id);
    let mut open = view.open;
    let aria = format!("{} details", node.name);
    let mut facts: Vec<(String, String)> = Vec::new();
    if person {
        if let Some(role) = node.role.clone().filter(|r| !r.is_empty()) {
            facts.push(("Role".to_string(), role));
        }
        if led > 0 {
            facts.push(("Leads".to_string(), plural(led, "person", "people")));
        }
        if owned > 0 {
            facts.push(("Owns".to_string(), plural(owned, "agent", "agents")));
        }
    } else {
        let model = node
            .model
            .as_ref()
            .map_or_else(|| "Not set".to_string(), |m| m.name.clone());
        facts.push(("Model".to_string(), model));
        facts.push(("Status".to_string(), status.word().to_string()));
        let task = node
            .task
            .clone()
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| "None set".to_string());
        facts.push(("Task".to_string(), task));
    }
    let waiting_lines: Vec<String> = if person {
        Vec::new()
    } else {
        view.routes
            .iter()
            .filter(|r| r.from == i)
            .map(|r| {
                let target = view.nodes[r.to].name.clone();
                match view.escalations[r.escalation]
                    .label
                    .as_deref()
                    .filter(|l| !l.is_empty())
                {
                    Some(label) => format!("Waiting on {target}: {label}"),
                    None => format!("Waiting on {target}."),
                }
            })
            .collect()
    };
    let requests: Vec<Element> = if person {
        view.routes
            .iter()
            .filter(|r| r.to == i)
            .enumerate()
            .map(|(k, r)| request_block(view, r, k == 0))
            .collect()
    } else {
        Vec::new()
    };
    let has_actions =
        !requests.is_empty() && (view.on_approve.is_some() || view.on_reply.is_some());
    rsx! {
        div {
            class: "kit-osc__details",
            role: "group",
            "aria-label": "{aria}",
            tabindex: "-1",
            onmounted: move |event: MountedEvent| {
                if !has_actions {
                    focus_mounted(event);
                }
            },
            onkeydown: move |event: KeyboardEvent| {
                event.stop_propagation();
                if event.key() == Key::Escape {
                    event.prevent_default();
                    open.set(None);
                    focus_after_frame(&dom);
                }
            },
            dl { class: "kit-osc__facts",
                for (term, value) in facts {
                    div {
                        dt { {term} }
                        dd { {value} }
                    }
                }
            }
            for line in waiting_lines {
                p { class: "kit-osc__waiting", {line} }
            }
            for block in requests {
                {block}
            }
        }
    }
}

/// An ownership and escalation chart: people and agents in one hierarchy, with
/// each open request drawn up its line to the person it waits for.
#[component]
pub fn OwnershipEscalationChart(
    nodes: Vec<Node>,
    #[props(default)] escalations: Vec<Escalation>,
    #[props(default = "Org chart".to_string(), into)] title: String,
    #[props(default)] on_approve: Option<EventHandler<Escalation>>,
    #[props(default)] on_reply: Option<EventHandler<Escalation>>,
    #[props(default)] class_name: String,
) -> Element {
    let uid = use_hook(next_id);
    let canvas_id = format!("kit-osc-{uid}-canvas");
    let mut open = use_signal(|| None::<String>);
    let lit_id = use_signal(|| None::<String>);
    let mut roving = use_signal(|| None::<String>);
    let mut seen = use_signal(|| {
        escalations
            .iter()
            .map(|e| e.id.clone())
            .collect::<Vec<String>>()
    });
    let mut arrived = use_signal(Vec::<String>::new);
    let mut announce = use_signal(String::new);
    let width = use_element_width(canvas_id.clone());

    let nodes_dep = nodes.clone();
    let escalations_dep = escalations.clone();
    use_effect(use_reactive!(|(nodes_dep, escalations_dep)| {
        let nodes = nodes_dep;
        let escalations = escalations_dep;
        let h = hierarchy(&nodes);
        let drawn = resolve_routes(&nodes, &h, &escalations);
        let known: Vec<String> = seen.peek().clone();
        let fresh: Vec<String> = escalations
            .iter()
            .map(|e| e.id.clone())
            .filter(|id| !known.contains(id))
            .collect();
        if !fresh.is_empty() {
            seen.with_mut(|ids| ids.extend(fresh.iter().cloned()));
        }
        let mut arrivals = Vec::new();
        let mut lines = Vec::new();
        for route in &drawn {
            let escalation = &escalations[route.escalation];
            if fresh.contains(&escalation.id) {
                arrivals.push(escalation.id.clone());
                lines.push(announcement(
                    &nodes[route.from].name,
                    &nodes[route.to].name,
                    escalation.label.as_deref(),
                ));
            }
        }
        if !arrivals.is_empty() {
            arrived.with_mut(|ids| ids.extend(arrivals));
            announce.set(lines.join(" "));
        }
        arrived.with_mut(|ids| ids.retain(|id| escalations.iter().any(|e| &e.id == id)));
    }));

    let h = hierarchy(&nodes);
    let drawn = resolve_routes(&nodes, &h, &escalations);
    let (raised, incoming) = request_counts(nodes.len(), &drawn);
    let carry = carrying(&h, &drawn);
    let counts = tally(&nodes, &h, &raised);
    let (people_text, working_text) = summary_parts(counts);
    let people_key = counts.people.to_string();
    let working_key = counts.working.to_string();
    let tree = width.is_none_or(|w| tree_fits(&h, w));
    let lit_index = lit_id().and_then(|id| h.by_id.get(&id).copied());
    let chain = lit_index.map(|i| chain_to_top(&h, i)).unwrap_or_default();
    let roving_id = roving()
        .filter(|id| h.by_id.contains_key(id))
        .or_else(|| h.order.first().map(|&i| nodes[i].id.clone()));
    let arrived_now = arrived();
    let announced = announce();
    let view_class = if tree {
        "kit-osc--tree"
    } else {
        "kit-osc--list"
    };
    let class = class_list(&format!("kit-osc {view_class}"), &class_name);
    let root_role = if tree { "tree" } else { "list" };
    let nav_h = h.clone();
    let nav_ids: Vec<String> = nodes.iter().map(|n| n.id.clone()).collect();

    let view = View {
        uid,
        tree,
        nodes: &nodes,
        h: &h,
        escalations: &escalations,
        routes: &drawn,
        raised: &raised,
        incoming: &incoming,
        carry: &carry,
        chain: &chain,
        lit: lit_index,
        arrived: &arrived_now,
        roving: roving_id,
        open,
        lit_id,
        roving_sig: roving,
        on_approve,
        on_reply,
    };
    let root_items: Vec<Element> = h.roots.iter().map(|&i| item(&view, i)).collect();

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section { class, "aria-label": "{title}",
            header { class: "kit-osc__bar",
                h3 { class: "kit-osc__title", {title.clone()} }
                p { class: "kit-osc__counts",
                    for (key, text) in [(people_key, people_text)] {
                        span { class: "kit-osc__roll", key: "{key}", {text} }
                    }
                    span { class: "kit-osc__sep", "aria-hidden": "true", "·" }
                    for (key, text) in [(working_key, working_text)] {
                        span { class: "kit-osc__roll", key: "{key}", {text} }
                    }
                }
            }
            div { class: "kit-osc__sr", role: "status", "aria-live": "polite", {announced} }
            div { id: "{canvas_id}", class: "kit-osc__canvas",
                if !root_items.is_empty() {
                    ul {
                        class: "kit-osc__root",
                        role: "{root_role}",
                        "aria-label": "{title}",
                        onkeydown: move |event: KeyboardEvent| {
                            let Some(current) = roving() else {
                                return;
                            };
                            let Some(at) = nav_h.by_id.get(&current).copied() else {
                                return;
                            };
                            let key = event.key();
                            if key == Key::Enter || key == Key::Character(" ".into()) {
                                event.prevent_default();
                                let next = if open() == Some(current.clone()) {
                                    None
                                } else {
                                    Some(current.clone())
                                };
                                open.set(next);
                                return;
                            }
                            if key == Key::Escape {
                                if open().is_some() {
                                    event.prevent_default();
                                    open.set(None);
                                    focus_after_frame(&item_dom_id(uid, &current));
                                }
                                return;
                            }
                            let nav = match key {
                                Key::ArrowUp => NavKey::Up,
                                Key::ArrowDown => NavKey::Down,
                                Key::ArrowLeft => NavKey::Left,
                                Key::ArrowRight => NavKey::Right,
                                Key::Home => NavKey::Home,
                                Key::End => NavKey::End,
                                _ => return,
                            };
                            event.prevent_default();
                            if let Some(next) = next_card(&nav_h, at, nav, tree) {
                                let next_id = nav_ids[next].clone();
                                roving.set(Some(next_id.clone()));
                                focus_after_frame(&item_dom_id(uid, &next_id));
                            }
                        },
                        for root in root_items {
                            {root}
                        }
                    }
                }
            }
        }
    }
}
