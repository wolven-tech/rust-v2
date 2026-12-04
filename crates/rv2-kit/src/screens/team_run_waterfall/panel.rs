//! Run panel body: the header facts, the decision strip for a waiting run or the failure
//! for a failed one, the steps with a finished-of-total heading, and the handoff links.
//!
//! Design choice: approve and reject appear only on a waiting run and only when their
//! handler is supplied; retry appears only on a failed run with `on_retry`.
//! Design choice: while loading, the body shows one placeholder line and no figures.

use dioxus::prelude::*;

use super::{Agent, Run, RunStatus, StepState, clock_text, elapsed_text, grouped_count, run_span};

/// The tab body for one run.
#[component]
pub(super) fn RunPanel(
    run: Run,
    agent: Option<Agent>,
    clock: f64,
    loading: bool,
    handoffs: Vec<(String, String)>,
    tab_id: String,
    panel_id: String,
    on_approve: Option<EventHandler<Run>>,
    on_reject: Option<EventHandler<Run>>,
    on_retry: Option<EventHandler<Run>>,
    on_open_handoff: EventHandler<String>,
) -> Element {
    let owner = agent
        .as_ref()
        .map_or_else(|| run.agent_id.clone(), |a| a.agent_name.clone());
    let model = agent
        .as_ref()
        .map_or_else(|| "No model recorded".to_string(), |a| a.model_name.clone());
    let (start, end) = run_span(&run, clock);
    let started = if run.run_status == RunStatus::Queued {
        format!("Starts {} UTC", clock_text(start))
    } else {
        format!("{} UTC", clock_text(start))
    };
    let elapsed = elapsed_text(end - start);
    let cost = run
        .cost_usd
        .map_or_else(|| "–".to_string(), |c| format!("${c:.2}"));
    let tokens = run
        .token_count
        .map_or_else(|| "–".to_string(), grouped_count);
    let done = run
        .steps
        .iter()
        .filter(|s| s.step_state == StepState::Done)
        .count();
    let total = run.steps.len();
    let steps: Vec<(String, &'static str)> = run
        .steps
        .iter()
        .map(|s| (s.step_label.clone(), s.step_state.word()))
        .collect();
    let question = run
        .decision_question
        .clone()
        .or_else(|| run.blocked_by.clone())
        .unwrap_or_else(|| "Waiting on a person".to_string());
    let reason = run
        .failure_reason
        .clone()
        .unwrap_or_else(|| "No reason recorded".to_string());
    let waiting = run.run_status == RunStatus::Waiting;
    let failed = run.run_status == RunStatus::Failed;
    let title = run.run_title.clone();
    let trigger = run.trigger.clone();
    let word = run.run_status.word();

    rsx! {
        div {
            class: "kit-twf__panel-body",
            role: "tabpanel",
            id: "{panel_id}",
            "aria-labelledby": "{tab_id}",
            "data-loading": loading.then_some("true"),
            h3 { class: "kit-twf__panel-title", "{title}" }
            if loading {
                p { class: "kit-twf__placeholder", "Loading run details" }
            } else {
                p { class: "kit-twf__panel-sub", "{owner} · {model}" }
                dl { class: "kit-twf__facts",
                    div { dt { "Status" } dd { "{word}" } }
                    div { dt { "Started" } dd { "{started}" } }
                    div { dt { "Elapsed" } dd { "{elapsed}" } }
                    div { dt { "Trigger" } dd { "{trigger}" } }
                    div { dt { "Cost" } dd { "{cost}" } }
                    div { dt { "Tokens" } dd { "{tokens}" } }
                }
                if waiting {
                    section { class: "kit-twf__decision", role: "group", "aria-label": "Decision needed",
                        p { class: "kit-twf__decision-text", "{question}" }
                        div { class: "kit-twf__actions",
                            if let Some(h) = on_approve {
                                button {
                                    r#type: "button",
                                    class: "kit-twf__btn kit-twf__btn--primary",
                                    onclick: {
                                        let r = run.clone();
                                        move |_| h.call(r.clone())
                                    },
                                    "Approve"
                                }
                            }
                            if let Some(h) = on_reject {
                                button {
                                    r#type: "button",
                                    class: "kit-twf__btn",
                                    onclick: {
                                        let r = run.clone();
                                        move |_| h.call(r.clone())
                                    },
                                    "Reject"
                                }
                            }
                        }
                    }
                }
                if failed {
                    div { class: "kit-twf__failure-block",
                        p { class: "kit-twf__failure", role: "alert", "{reason}" }
                        if let Some(h) = on_retry {
                            button {
                                r#type: "button",
                                class: "kit-twf__btn kit-twf__btn--primary",
                                onclick: {
                                    let r = run.clone();
                                    move |_| h.call(r.clone())
                                },
                                "Retry"
                            }
                        }
                    }
                }
                section { class: "kit-twf__section",
                    h4 { class: "kit-twf__heading", "Steps: {done} of {total} finished" }
                    if steps.is_empty() {
                        p { class: "kit-twf__muted", "No steps recorded" }
                    } else {
                        ol { class: "kit-twf__steps",
                            for (label, state) in steps {
                                li { key: "{label}", class: "kit-twf__step", "data-state": state,
                                    span { class: "kit-twf__step-label", "{label}" }
                                    span { class: "kit-twf__step-state", "{state}" }
                                }
                            }
                        }
                    }
                }
                section { class: "kit-twf__section",
                    h4 { class: "kit-twf__heading", "Handoffs" }
                    if handoffs.is_empty() {
                        p { class: "kit-twf__muted", "No handoffs" }
                    } else {
                        ul { class: "kit-twf__handoffs",
                            for (target, target_title) in handoffs {
                                li { key: "{target}",
                                    button {
                                        r#type: "button",
                                        class: "kit-twf__handoff",
                                        "aria-label": "Open {target_title} in a panel tab",
                                        onclick: {
                                            let id = target.clone();
                                            move |_| on_open_handoff.call(id.clone())
                                        },
                                        "{target_title}"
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
