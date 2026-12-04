//! Components of the delegated run chat: the answer group, the streamed reply, the sidebar item, the agent card and the steps panel.

use dioxus::prelude::*;

use super::*;
use crate::internal::{focus_after_frame, sleep};

/// An answer group: the message, its tone and the answer buttons. Chat and card
/// render the same group; `short` picks the card's wording.
#[component]
pub fn AnswerGroup(
    group_label: String,
    #[props(default)] chip: Option<String>,
    message: String,
    tone: BlockTone,
    answer_list: Vec<Answer>,
    short: bool,
    tabbable: bool,
    on_answer: EventHandler<Answer>,
) -> Element {
    let (tone_key, tone_word) = match tone {
        BlockTone::Wait => ("wait", "Needs you"),
        BlockTone::Error => ("error", "Failed"),
    };
    let stop = if tabbable { "0" } else { "-1" };
    rsx! {
        div { class: "kit-drc__block", role: "group", "aria-label": "{group_label}", "data-tone": tone_key,
            if let Some(name) = chip {
                span { class: "kit-drc__chip", "{name}" }
            }
            p { class: "kit-drc__block-tag", "{tone_word}" }
            p { class: "kit-drc__block-text", "{message}" }
            div { class: "kit-drc__answers",
                for answer in answer_list.iter().cloned() {
                    {
                        let key = answer.id.clone();
                        let label = if short {
                            answer.short_label.clone()
                        } else {
                            answer.full_label.clone()
                        };
                        let picked = answer.clone();
                        rsx! {
                            button {
                                key: "{key}",
                                r#type: "button",
                                class: "kit-drc__answer",
                                tabindex: stop,
                                onclick: move |_| on_answer.call(picked.clone()),
                                "{label}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The reply that reveals word by word while the run streams. Only the settled text
/// sits in the live region; the streaming copy is outside announcements.
#[component]
pub fn StreamedReply(text: String, streaming: bool) -> Element {
    let total = count_words(&text);
    let mut shown = use_signal(|| 0usize);
    let mut motion = use_signal(|| false);
    use_hook(move || {
        spawn(async move {
            motion.set(dom::motion_allowed());
            while *shown.peek() < total {
                sleep(WORD_MS).await;
                shown += 1;
            }
        })
    });
    let visible = if streaming && motion() {
        reveal_prefix(&text, shown())
    } else {
        text.as_str()
    };
    if streaming {
        rsx! {
            div { class: "kit-drc__msg kit-drc__msg--assistant", "aria-live": "off",
                p { class: "kit-drc__reply", "{visible}" }
            }
        }
    } else {
        rsx! {
            div { class: "kit-drc__msg kit-drc__msg--assistant",
                p { class: "kit-drc__reply", "{text}" }
            }
        }
    }
}

#[component]
pub fn SideItem(
    label: String,
    disabled: bool,
    on_navigate: Option<EventHandler<String>>,
) -> Element {
    let glyph = icon_letter(&label);
    let target = label.clone();
    rsx! {
        li {
            button {
                r#type: "button",
                class: "kit-drc__side-item",
                "aria-label": "{label}",
                disabled: disabled,
                onclick: move |_| navigate(on_navigate, &target),
                span { class: "kit-drc__side-icon", "aria-hidden": "true", "{glyph}" }
                span { class: "kit-drc__side-label", "{label}" }
            }
        }
    }
}

/// An agent card and the block open on it, joined by a connector from the team bar.
#[component]
pub fn TeamNode(
    view: NodeView,
    root_id: String,
    roving: Signal<Option<String>>,
    open_agent: Signal<Option<String>>,
    answered: Signal<Vec<(String, String, String)>>,
    records: Signal<Vec<String>>,
    on_resolve: Option<EventHandler<(String, String, String)>>,
) -> Element {
    let mut roving = roving;
    let mut open_agent = open_agent;
    let agent = view.agent.clone();
    let id = agent.id.clone();
    let card_id = card_dom(&root_id, &id);
    let state = view.state;
    let waiting = view
        .open_blocks
        .first()
        .map(|block| block.waiting_for.clone());
    let label = card_label(&agent.role, state, waiting.as_deref());
    let style = format!("--drc-id: var(--kit-id-{});", view.colour);
    let expanded = if view.selected { "true" } else { "false" };
    let stop = if view.roving { "0" } else { "-1" };
    let state_word = state.word();
    let state_key = state.key();
    let idle_text = idle_line(&agent);
    let idle_attr = (state == AgentState::Idle).then_some("true");
    let open_attr = (!view.open_blocks.is_empty()).then_some("true");
    let glow_attr = view.glow.then_some("true");
    let light = state == AgentState::Working;
    let role = agent.role.clone();
    let model = agent.model_label.clone();
    let description = agent.description.clone();
    let prev = view.prev.clone();
    let next = view.next.clone();
    let (key_id, key_root) = (id.clone(), root_id.clone());

    rsx! {
        div { class: "kit-drc__node", style: "{style}", "data-state": "{state_key}", "data-open": open_attr, "data-glow": glow_attr,
            button {
                id: "{card_id}",
                r#type: "button",
                class: "kit-drc__card",
                tabindex: stop,
                "aria-label": "{label}",
                "aria-expanded": expanded,
                "data-idle": idle_attr,
                onfocus: {
                    let key = key_id.clone();
                    move |_| roving.set(Some(key.clone()))
                },
                onclick: {
                    let key = key_id.clone();
                    move |_| {
                        let next_open = if open_agent.peek().as_deref() == Some(key.as_str()) {
                            None
                        } else {
                            Some(key.clone())
                        };
                        open_agent.set(next_open);
                    }
                },
                onkeydown: move |event: KeyboardEvent| {
                    let target = match event.key() {
                        Key::ArrowLeft => {
                            event.prevent_default();
                            prev.clone()
                        }
                        Key::ArrowRight => {
                            event.prevent_default();
                            next.clone()
                        }
                        Key::ArrowUp => {
                            event.prevent_default();
                            focus_after_frame(&orch_dom(&key_root));
                            return;
                        }
                        _ => return,
                    };
                    if let Some(target) = target {
                        roving.set(Some(target.clone()));
                        focus_after_frame(&card_dom(&key_root, &target));
                    }
                },
                span { class: "kit-drc__card-head",
                    span { class: "kit-drc__mark", "aria-hidden": "true" }
                    span { class: "kit-drc__role", "{role}" }
                    span { class: "kit-drc__state", "data-state": "{state_key}", "{state_word}" }
                }
                span { class: "kit-drc__model", "{model}" }
                span { class: "kit-drc__desc", "{description}" }
                if state == AgentState::Idle {
                    p { class: "kit-drc__idle", "{idle_text}" }
                } else {
                    ol { class: "kit-drc__steps",
                        for (index, step) in agent.step_list.iter().cloned().enumerate() {
                            {
                                let step_key = step.state.key();
                                let glyph = step.state.glyph();
                                let word = step.state.word();
                                let text = step.label.clone();
                                rsx! {
                                    li { key: "{index}", class: "kit-drc__step", "data-state": "{step_key}",
                                        span { class: "kit-drc__glyph", "aria-hidden": "true", "{glyph}" }
                                        span { class: "kit-drc__step-label", "{text}" }
                                        span { class: "kit-drc__step-word", "{word}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if light {
                span { class: "kit-drc__light", "aria-hidden": "true" }
            }
            for block in view.open_blocks.iter().cloned() {
                {
                    let key = block.id.clone();
                    let group = format!("Answers for {}", agent.role);
                    let picked = block.clone();
                    let tabbable = view.roving;
                    rsx! {
                        AnswerGroup {
                            key: "{key}",
                            group_label: group,
                            message: block.message.clone(),
                            tone: block.tone,
                            answer_list: block.answer_list.clone(),
                            short: true,
                            tabbable: tabbable,
                            on_answer: move |answer: Answer| {
                                resolve_block(answered, records, on_resolve, &picked, &answer)
                            },
                        }
                    }
                }
            }
        }
    }
}

/// The slide-over with one agent's steps and its open block.
#[component]
pub fn StepsPanel(
    view: NodeView,
    panel_id: String,
    open_agent: Signal<Option<String>>,
    answered: Signal<Vec<(String, String, String)>>,
    records: Signal<Vec<String>>,
    on_resolve: Option<EventHandler<(String, String, String)>>,
) -> Element {
    let mut open_agent = open_agent;
    let agent = view.agent.clone();
    let title_id = format!("{panel_id}-title");
    let state_word = view.state.word();
    let state_key = view.state.key();
    let count = steps_summary(agent.step_list.len());
    let idle = idle_line(&agent);
    let show_idle = view.state == AgentState::Idle;
    let style = format!("--drc-id: var(--kit-id-{});", view.colour);
    let role = agent.role.clone();
    let model = agent.model_label.clone();
    let description = agent.description.clone();

    rsx! {
        section {
            id: "{panel_id}",
            class: "kit-drc__panel",
            style: "{style}",
            role: "region",
            "aria-labelledby": "{title_id}",
            tabindex: "-1",
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape {
                    event.prevent_default();
                    open_agent.set(None);
                }
            },
            header { class: "kit-drc__panel-head",
                div { class: "kit-drc__panel-name",
                    h3 { id: "{title_id}", class: "kit-drc__panel-title", "{role}" }
                    span { class: "kit-drc__state", "data-state": "{state_key}", "{state_word}" }
                }
                button {
                    r#type: "button",
                    class: "kit-drc__ghost",
                    onclick: move |_| open_agent.set(None),
                    "Close steps"
                }
            }
            p { class: "kit-drc__meta", "{model}" }
            p { class: "kit-drc__desc", "{description}" }
            p { class: "kit-drc__meta", "{count}" }
            if show_idle {
                p { class: "kit-drc__idle", "{idle}" }
            }
            ol { class: "kit-drc__panel-steps",
                for (index, step) in agent.step_list.iter().cloned().enumerate() {
                    {
                        let step_key = step.state.key();
                        let glyph = step.state.glyph();
                        let word = step.state.word();
                        let text = step.label.clone();
                        rsx! {
                            li { key: "{index}", class: "kit-drc__step", "data-state": "{step_key}",
                                span { class: "kit-drc__glyph", "aria-hidden": "true", "{glyph}" }
                                span { class: "kit-drc__step-label", "{text}" }
                                span { class: "kit-drc__step-word", "{word}" }
                            }
                        }
                    }
                }
            }
            for block in view.open_blocks.iter().cloned() {
                {
                    let key = block.id.clone();
                    let group = format!("Answers for {}", agent.role);
                    let picked = block.clone();
                    rsx! {
                        AnswerGroup {
                            key: "{key}",
                            group_label: group,
                            message: block.message.clone(),
                            tone: block.tone,
                            answer_list: block.answer_list.clone(),
                            short: true,
                            tabbable: true,
                            on_answer: move |answer: Answer| {
                                resolve_block(answered, records, on_resolve, &picked, &answer)
                            },
                        }
                    }
                }
            }
        }
    }
}
