//! Delegated run chat: one prompt handed to a small team of agents. The conversation
//! sits in a narrow column beside a canvas that draws the team as it works. An agent
//! that cannot continue without the person says so in the chat and on its card, and
//! either answer moves the run on in both places.
//!
//! Design choice: each agent's state word is derived from its steps and the blocks open
//! on it, so the host supplies facts and the screen states them in words.
//! Design choice: an answer hides its block at once, in the chat and on the card, adds
//! a line to the chat, then calls `on_resolve`. An answer with id `skip` closes the
//! working step; any other answer starts the agent's next waiting step.
//! Design choice: the canvas roves focus. Tab reaches one agent card, Left and Right
//! move along its tier, Up goes to the orchestrator and Down comes back to the first agent.
//! Design choice: the canvas pans by dragging its background. Zoom is CSS `zoom` on the
//! stage, so the scroll area follows the zoomed size.
//! Design choice: below 900 px the chat and the canvas are two tabs; the Agents tab
//! carries the attention mark while a block is open.
//! Design choice: the folded sidebar keeps its icon rail as a column.
//! Design choice: `prompt` is read at mount; later prompts are the person's own sends.
//! Design choice: `reply`, `assistant_name`, `section_list` and `on_mode_change` are
//! not in the functional data list; they carry the assistant's text, the header name,
//! the app's section entries and the composer's mode choice.
//! Not implemented: slash commands and attachments; the buttons are present and disabled.
//! Not implemented: phone-width navigation; the sidebar is hidden below 600 px.
//! Browser checks: Tab from the composer reaches one agent card; Left, Right and Up move
//! focus; Enter opens and closes the steps panel; Esc closes it and returns focus to the
//! card; a block opened off screen glides the canvas and glows its card once; the reply
//! streams word by word unless reduced motion is set; at 320 px the page has no
//! horizontal scroll and the tabs switch the two columns.

use dioxus::prelude::*;

use crate::internal::{
    KIT_CSS, class_list, focus_after_frame, next_id, sleep, use_element_width, use_pin_to_end,
};

const CSS: Asset = asset!("/assets/delegated-run-chat.css");

/// Time between revealed words of the streamed reply, in ms.
const WORD_MS: u32 = 60;
/// How long a card keeps its one glow, in ms. Matches the CSS keyframes.
const GLOW_MS: u32 = 1200;
const TAB_NAMES: [&str; 2] = ["Chat", "Agents"];
const OFFER: &str =
    "Describe the goal. I will split it across the team and bring back anything that needs you.";

mod dom;
mod logic;
mod parts;

pub use logic::*;
use parts::{AnswerGroup, SideItem, StepsPanel, StreamedReply, TeamNode};

fn card_dom(root_id: &str, agent_id: &str) -> String {
    format!("{root_id}-card-{agent_id}")
}

fn orch_dom(root_id: &str) -> String {
    format!("{root_id}-orch")
}

fn icon_letter(label: &str) -> String {
    label
        .chars()
        .next()
        .map(|ch| ch.to_uppercase().collect::<String>())
        .unwrap_or_default()
}

fn navigate(on_navigate: Option<EventHandler<String>>, label: &str) {
    if let Some(handler) = on_navigate {
        handler.call(label.to_string());
    }
}

fn send_prompt(
    mut sent: Signal<Vec<String>>,
    mut draft: Signal<String>,
    on_prompt: EventHandler<String>,
) {
    let text = draft.peek().clone();
    if !can_send(&text) {
        return;
    }
    sent.write().push(text.clone());
    draft.set(String::new());
    on_prompt.call(text);
}

fn resolve_block(
    mut answered: Signal<Vec<(String, String, String)>>,
    mut records: Signal<Vec<String>>,
    on_resolve: Option<EventHandler<(String, String, String)>>,
    block: &Block,
    answer: &Answer,
) {
    answered
        .write()
        .push((block.id.clone(), block.agent_id.clone(), answer.id.clone()));
    records
        .write()
        .push(format!("Answered: {}", answer.full_label));
    if let Some(handler) = on_resolve {
        handler.call((block.agent_id.clone(), block.id.clone(), answer.id.clone()));
    }
}

fn glide(canvas_id: &str, card_id: &str, mut glow: Signal<Option<String>>, agent_id: String) {
    dom::glide(canvas_id, card_id);
    glow.set(Some(agent_id.clone()));
    spawn(async move {
        sleep(GLOW_MS).await;
        if glow.peek().as_deref() == Some(agent_id.as_str()) {
            glow.set(None);
        }
    });
}

/// One agent as the canvas draws it, derived once per render.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeView {
    agent: Agent,
    state: AgentState,
    open_blocks: Vec<Block>,
    /// Identity colour index, 1 to 6.
    colour: usize,
    selected: bool,
    roving: bool,
    glow: bool,
    prev: Option<String>,
    next: Option<String>,
}
/// The run as a chat beside a team canvas. The agents and blocks come from the host;
/// the screen keeps the composer draft, the answered blocks, the zoom and the open panel.
#[component]
pub fn DelegatedRunChat(
    #[props(default, into)] prompt: String,
    on_prompt: EventHandler<String>,
    #[props(default)] on_resolve: Option<EventHandler<(String, String, String)>>,
    #[props(default)] chats: Vec<Chat>,
    #[props(default)] loading: bool,
    #[props(default)] empty: bool,
    #[props(default = "Harbor Co".to_string(), into)] workspace: String,
    #[props(default)] on_navigate: Option<EventHandler<String>>,
    #[props(default, into)] class_name: String,
    orchestrator: Agent,
    #[props(default)] agents: Vec<Agent>,
    #[props(default)] blocks: Vec<Block>,
    #[props(default, into)] reply: String,
    #[props(default = "Assistant".to_string(), into)] assistant_name: String,
    #[props(default)] section_list: Vec<String>,
    #[props(default)] on_mode_change: Option<EventHandler<String>>,
) -> Element {
    let uid = use_hook(next_id);
    let root_id = format!("kit-drc-{uid}");
    let canvas_id = format!("{root_id}-canvas");
    let thread_id = format!("{root_id}-thread");
    let panel_id = format!("{root_id}-panel");
    let orch_id = format!("{root_id}-orch");

    let sent = use_signal(|| {
        if empty || prompt.trim().is_empty() {
            Vec::new()
        } else {
            vec![prompt.clone()]
        }
    });
    let mut draft = use_signal(String::new);
    let mut folded = use_signal(|| true);
    let mut tab = use_signal(|| 0usize);
    let open_agent = use_signal(|| None::<String>);
    let mut last_open = use_signal(|| None::<String>);
    let mut roving = use_signal(|| None::<String>);
    let answered = use_signal(Vec::<(String, String, String)>::new);
    let records = use_signal(Vec::<String>::new);
    let mut zoom = use_signal(|| 1.0_f64);
    let mut fitted = use_signal(|| false);
    let glow = use_signal(|| None::<String>);
    let initial_pairs: Vec<(String, String)> = blocks
        .iter()
        .map(|block| (block.id.clone(), block.agent_id.clone()))
        .collect();
    let mut open_sig = use_signal(|| initial_pairs.clone());
    let mut seen = use_signal(|| {
        initial_pairs
            .iter()
            .map(|(block, _)| block.clone())
            .collect::<Vec<String>>()
    });

    let answered_now = answered();
    let answered_ids: Vec<String> = answered_now
        .iter()
        .map(|(block, _, _)| block.clone())
        .collect();
    let open_blocks: Vec<Block> = if empty {
        Vec::new()
    } else {
        blocks
            .iter()
            .filter(|block| !answered_ids.contains(&block.id))
            .cloned()
            .collect()
    };
    let team: Vec<Agent> = agents
        .iter()
        .map(|agent| {
            if empty {
                return Agent {
                    step_list: Vec::new(),
                    ..agent.clone()
                };
            }
            answered_now
                .iter()
                .filter(|(_, who, _)| *who == agent.id)
                .fold(agent.clone(), |acc, (_, _, answer)| {
                    resume_agent(&acc, answer)
                })
        })
        .collect();
    let states: Vec<AgentState> = team
        .iter()
        .map(|agent| agent_state(agent, &blocks_for(&open_blocks, &agent.id)))
        .collect();
    let done = states
        .iter()
        .filter(|state| **state == AgentState::Done)
        .count();
    let phase = run_phase(empty, loading, open_blocks.len(), done, team.len());
    let orch_state = match phase {
        RunPhase::Empty | RunPhase::Loading => AgentState::Idle,
        RunPhase::Complete => AgentState::Done,
        RunPhase::Waiting | RunPhase::Running => AgentState::Working,
    };
    let count_text = progress_text(phase, done, team.len());
    let attention = !open_blocks.is_empty();
    let run_prompt = sent().last().cloned().unwrap_or_default();
    let roving_id = roving().or_else(|| first_agent(&team)).unwrap_or_default();
    let open_now = open_agent();
    let glow_now = glow();
    let stage_natural = stage_width(&team);
    let canvas_width = use_element_width(canvas_id.clone());
    if !*fitted.peek() && canvas_width.is_some() {
        fitted.set(true);
        zoom.set(fit_zoom(canvas_width, stage_natural));
    }

    let mut rows: Vec<(u8, Vec<NodeView>)> = Vec::new();
    for (tier, indices) in tier_rows(&team) {
        let ids: Vec<String> = indices.iter().map(|&i| team[i].id.clone()).collect();
        let row: Vec<NodeView> = indices
            .iter()
            .enumerate()
            .map(|(position, &i)| {
                let agent = team[i].clone();
                NodeView {
                    open_blocks: blocks_for(&open_blocks, &agent.id),
                    state: states[i],
                    colour: i % 6 + 1,
                    selected: open_now.as_deref() == Some(agent.id.as_str()),
                    roving: agent.id == roving_id,
                    glow: glow_now.as_deref() == Some(agent.id.as_str()),
                    prev: position.checked_sub(1).map(|p| ids[p].clone()),
                    next: ids.get(position + 1).cloned(),
                    agent,
                }
            })
            .collect();
        rows.push((tier, row));
    }
    let open_view: Option<NodeView> = open_now.as_ref().and_then(|id| {
        rows.iter()
            .flat_map(|(_, row)| row.iter())
            .find(|view| view.agent.id == *id)
            .cloned()
    });

    // Focus follows the steps panel: into it when it opens, back to its card when it closes.
    {
        let panel = panel_id.clone();
        let root = root_id.clone();
        use_effect(move || {
            let current = open_agent();
            let previous = last_open.peek().clone();
            if current == previous {
                return;
            }
            last_open.set(current.clone());
            match current {
                Some(_) => focus_after_frame(&panel),
                None => {
                    if let Some(old) = previous {
                        focus_after_frame(&card_dom(&root, &old));
                    }
                }
            }
        });
    }

    // A block that opens on a card glides the canvas to it when the card is off screen.
    let open_pairs: Vec<(String, String)> = open_blocks
        .iter()
        .map(|block| (block.id.clone(), block.agent_id.clone()))
        .collect();
    if *open_sig.peek() != open_pairs {
        open_sig.set(open_pairs);
    }
    {
        let canvas = canvas_id.clone();
        let root = root_id.clone();
        use_effect(move || {
            let pairs = open_sig();
            let ids: Vec<String> = pairs.iter().map(|(block, _)| block.clone()).collect();
            let known = seen.peek().clone();
            seen.set(ids.clone());
            let fresh = newly_open(&ids, &known);
            let agent = fresh
                .last()
                .and_then(|block| pairs.iter().find(|(id, _)| id == block))
                .map(|(_, agent)| agent.clone());
            if let Some(agent) = agent {
                glide(&canvas, &card_dom(&root, &agent), glow, agent);
            }
        });
    }
    {
        let canvas = canvas_id.clone();
        use_effect(move || dom::install_pan(&canvas));
    }
    use_pin_to_end(thread_id.clone());

    let folded_now = folded();
    let folded_key = if folded_now { "true" } else { "false" };
    let fold_label = if folded_now {
        "Open sidebar"
    } else {
        "Fold sidebar"
    };
    let fold_expanded = if folded_now { "false" } else { "true" };
    let fold_glyph = if folded_now { "»" } else { "«" };
    let tab_now = tab();
    let tab_key = tab_now.to_string();
    let loading_attr = loading.then_some("true");
    let root_class = class_list("kit-drc", &class_name);
    let draft_now = draft();
    let sent_now = sent();
    let records_now = records();
    let zoom_now = zoom();
    let zoom_style = format!("zoom: {zoom_now:.2};");
    let zoom_text = format!("{:.0}%", zoom_now * 100.0);
    let zoom_out_off = loading || zoom_now <= ZOOM_MIN;
    let zoom_in_off = loading || zoom_now >= ZOOM_MAX;
    let orch_word = orch_state.word();
    let orch_key = orch_state.key();
    let orch_label = format!("{}, {}", orchestrator.role, orch_word.to_lowercase());
    let orch_role = orchestrator.role.clone();
    let orch_model = orchestrator.model_label.clone();
    let orch_desc = orchestrator.description.clone();
    let assistant = assistant_name.clone();
    let reply_show = !reply.is_empty() && !sent_now.is_empty();
    let root_tabs = root_id.clone();
    let root_for_orch = root_id.clone();
    let first_id = first_agent(&team);

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        div {
            id: "{root_id}",
            class: "{root_class}",
            "data-folded": folded_key,
            "data-tab": tab_key,
            "data-loading": loading_attr,
            "aria-busy": loading_attr,
            nav { class: "kit-drc__side", "aria-label": "Workspace",
                div { class: "kit-drc__side-head",
                    span { class: "kit-drc__ws", "{workspace}" }
                    button {
                        r#type: "button",
                        class: "kit-drc__fold",
                        "aria-label": "{fold_label}",
                        "aria-expanded": fold_expanded,
                        disabled: loading,
                        onclick: move |_| folded.set(!folded()),
                        "{fold_glyph}"
                    }
                }
                ul { class: "kit-drc__side-list", "aria-label": "Chats",
                    for chat in chats.iter().cloned() {
                        {
                            let key = chat.id.clone();
                            rsx! {
                                SideItem {
                                    key: "{key}",
                                    label: chat.title.clone(),
                                    disabled: loading,
                                    on_navigate: on_navigate,
                                }
                            }
                        }
                    }
                }
                if !section_list.is_empty() {
                    p { class: "kit-drc__side-heading", "Sections" }
                    ul { class: "kit-drc__side-list", "aria-label": "Sections",
                        for (index, name) in section_list.iter().cloned().enumerate() {
                            SideItem {
                                key: "{index}",
                                label: name,
                                disabled: loading,
                                on_navigate: on_navigate,
                            }
                        }
                    }
                }
            }
            div { class: "kit-drc__tabs", role: "tablist", "aria-label": "Chat and agents",
                for (index, name) in TAB_NAMES.iter().copied().enumerate() {
                    {
                        let key = format!("tab-{index}");
                        let dom = format!("{root_tabs}-tab-{index}");
                        let selected = if tab_now == index { "true" } else { "false" };
                        let stop = if tab_now == index { "0" } else { "-1" };
                        let mark = index == 1 && attention;
                        let root_inner = root_tabs.clone();
                        rsx! {
                            button {
                                key: "{key}",
                                id: "{dom}",
                                r#type: "button",
                                role: "tab",
                                class: "kit-drc__tab",
                                "aria-selected": selected,
                                tabindex: stop,
                                onclick: move |_| tab.set(index),
                                onkeydown: move |event: KeyboardEvent| {
                                    if matches!(event.key(), Key::ArrowLeft | Key::ArrowRight) {
                                        event.prevent_default();
                                        let next = 1 - index;
                                        tab.set(next);
                                        focus_after_frame(&format!("{root_inner}-tab-{next}"));
                                    }
                                },
                                "{name}"
                                if mark {
                                    span { class: "kit-drc__attn", "aria-hidden": "true" }
                                    span { class: "kit-sr", "needs you" }
                                }
                            }
                        }
                    }
                }
            }
            section { class: "kit-drc__chat", role: "tabpanel", "aria-label": "Conversation",
                header { class: "kit-drc__chat-head",
                    h2 { class: "kit-drc__assistant", "{assistant}" }
                    div { class: "kit-drc__head-actions",
                        button {
                            r#type: "button",
                            class: "kit-drc__icon-btn",
                            "aria-label": "New chat",
                            disabled: loading,
                            onclick: move |_| navigate(on_navigate, "New chat"),
                            "+"
                        }
                        button {
                            r#type: "button",
                            class: "kit-drc__icon-btn",
                            "aria-label": "Run history",
                            disabled: loading,
                            onclick: move |_| navigate(on_navigate, "Run history"),
                            "↺"
                        }
                    }
                }
                div { id: "{thread_id}", class: "kit-drc__thread", role: "log", "aria-live": "polite", "aria-relevant": "additions",
                    if loading {
                        div { class: "kit-drc__ph kit-drc__ph--line", "aria-hidden": "true" }
                        div { class: "kit-drc__ph kit-drc__ph--block", "aria-hidden": "true" }
                    } else if empty && sent_now.is_empty() {
                        p { class: "kit-drc__offer", "{OFFER}" }
                    } else {
                        for (index, text) in sent_now.iter().cloned().enumerate() {
                            div { key: "{index}", class: "kit-drc__msg kit-drc__msg--user",
                                p { "{text}" }
                            }
                        }
                        if reply_show {
                            StreamedReply { text: reply.clone(), streaming: phase == RunPhase::Running }
                        }
                        for block in open_blocks.iter().cloned() {
                            {
                                let key = block.id.clone();
                                let role = role_of(&team, &block.agent_id);
                                let group = format!("Answers for {role}");
                                let picked = block.clone();
                                rsx! {
                                    div { key: "{key}", class: "kit-drc__msg kit-drc__msg--assistant",
                                        AnswerGroup {
                                            group_label: group,
                                            chip: Some(role),
                                            message: block.message.clone(),
                                            tone: block.tone,
                                            answer_list: block.answer_list.clone(),
                                            short: false,
                                            tabbable: true,
                                            on_answer: move |answer: Answer| {
                                                resolve_block(answered, records, on_resolve, &picked, &answer)
                                            },
                                        }
                                    }
                                }
                            }
                        }
                        for (index, line) in records_now.iter().cloned().enumerate() {
                            p { key: "{index}", class: "kit-drc__record", "{line}" }
                        }
                    }
                }
                div { class: "kit-drc__composer",
                    textarea {
                        class: "kit-drc__input",
                        "aria-label": "Message the team",
                        placeholder: "Give the team a goal",
                        rows: "2",
                        value: "{draft_now}",
                        oninput: move |event: FormEvent| draft.set(event.value()),
                        onkeydown: move |event: KeyboardEvent| {
                            if event.key() == Key::Enter && !event.modifiers().shift() {
                                event.prevent_default();
                                send_prompt(sent, draft, on_prompt);
                            }
                        },
                    }
                    div { class: "kit-drc__composer-row",
                        button { r#type: "button", class: "kit-drc__icon-btn", "aria-label": "Slash commands", disabled: true, "/" }
                        button { r#type: "button", class: "kit-drc__icon-btn", "aria-label": "Attach file", disabled: true, "+" }
                        select {
                            class: "kit-drc__mode",
                            "aria-label": "Run mode",
                            onchange: move |event: FormEvent| {
                                if let Some(handler) = on_mode_change {
                                    handler.call(event.value());
                                }
                            },
                            option { value: "Auto", "Auto" }
                            option { value: "Ask first", "Ask first" }
                        }
                        button {
                            r#type: "button",
                            class: "kit-drc__send",
                            "aria-label": "Send",
                            disabled: !can_send(&draft_now),
                            onclick: move |_| send_prompt(sent, draft, on_prompt),
                            "Send"
                        }
                    }
                }
            }
            section { class: "kit-drc__canvas-col", role: "tabpanel", "aria-label": "Team",
                header { class: "kit-drc__run-bar",
                    if loading {
                        div { class: "kit-drc__ph kit-drc__ph--bar", "aria-hidden": "true" }
                    } else {
                        p { class: "kit-drc__run-prompt", "{run_prompt}" }
                        span { class: "kit-drc__count", role: "status", "aria-live": "polite", "{count_text}" }
                        if attention {
                            span { class: "kit-drc__tag", "data-tone": "attention", "Needs you" }
                        }
                    }
                }
                div { class: "kit-drc__canvas-wrap",
                    div { id: "{canvas_id}", class: "kit-drc__canvas", role: "region", "aria-label": "Team canvas",
                        div { class: "kit-drc__stage", style: "{zoom_style}",
                            if loading {
                                div { class: "kit-drc__ph kit-drc__ph--card", "aria-hidden": "true" }
                                div { class: "kit-drc__ph kit-drc__ph--card", "aria-hidden": "true" }
                                div { class: "kit-drc__ph kit-drc__ph--card", "aria-hidden": "true" }
                            } else {
                                div {
                                    id: "{orch_id}",
                                    class: "kit-drc__orch",
                                    role: "group",
                                    tabindex: "-1",
                                    "aria-label": "{orch_label}",
                                    "data-state": orch_key,
                                    style: "--drc-id: var(--kit-id-1);",
                                    onkeydown: move |event: KeyboardEvent| {
                                        if event.key() == Key::ArrowDown {
                                            event.prevent_default();
                                            if let Some(first) = first_id.clone() {
                                                roving.set(Some(first.clone()));
                                                focus_after_frame(&card_dom(&root_for_orch, &first));
                                            }
                                        }
                                    },
                                    span { class: "kit-drc__card-head",
                                        span { class: "kit-drc__mark", "aria-hidden": "true" }
                                        span { class: "kit-drc__role", "{orch_role}" }
                                        span { class: "kit-drc__state", "data-state": orch_key, "{orch_word}" }
                                    }
                                    span { class: "kit-drc__model", "{orch_model}" }
                                    span { class: "kit-drc__desc", "{orch_desc}" }
                                }
                                span { class: "kit-drc__stem", "aria-hidden": "true" }
                                for (tier, row) in rows.iter().cloned() {
                                    div { key: "{tier}", class: "kit-drc__tier", "data-tier": "{tier}",
                                        for view in row.into_iter() {
                                            {
                                                let key = view.agent.id.clone();
                                                rsx! {
                                                    TeamNode {
                                                        key: "{key}",
                                                        view: view,
                                                        root_id: root_id.clone(),
                                                        roving: roving,
                                                        open_agent: open_agent,
                                                        answered: answered,
                                                        records: records,
                                                        on_resolve: on_resolve,
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "kit-drc__controls", role: "group", "aria-label": "Canvas controls",
                        span { class: "kit-drc__zoom-value", "{zoom_text}" }
                        button {
                            r#type: "button",
                            class: "kit-drc__ghost",
                            disabled: zoom_out_off,
                            onclick: move |_| zoom.set(zoom_step(zoom(), -1)),
                            "Zoom out"
                        }
                        button {
                            r#type: "button",
                            class: "kit-drc__ghost",
                            disabled: zoom_in_off,
                            onclick: move |_| zoom.set(zoom_step(zoom(), 1)),
                            "Zoom in"
                        }
                        button {
                            r#type: "button",
                            class: "kit-drc__ghost",
                            disabled: loading,
                            onclick: move |_| zoom.set(fit_zoom(canvas_width, stage_natural)),
                            "Fit team"
                        }
                        button {
                            r#type: "button",
                            class: "kit-drc__ghost",
                            disabled: loading,
                            onclick: move |_| zoom.set(1.0),
                            "Reset"
                        }
                    }
                    if let Some(view) = open_view {
                        StepsPanel {
                            view: view,
                            panel_id: panel_id.clone(),
                            open_agent: open_agent,
                            answered: answered,
                            records: records,
                            on_resolve: on_resolve,
                        }
                    }
                }
            }
        }
    }
}

fn role_of(team: &[Agent], agent_id: &str) -> String {
    team.iter()
        .find(|agent| agent.id == agent_id)
        .map(|agent| agent.role.clone())
        .unwrap_or_default()
}
