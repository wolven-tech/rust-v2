//! The details panel of the call log waterfall: identity and timing, the error,
//! and tabs for the request, the response and the earlier attempts.

use dioxus::prelude::*;

use super::logic::{
    Call, DetailTab, abbreviate, attempt_text, elapsed_text, format_duration, kind_phrase,
    payload_text, status_word, tab_dom,
};
use crate::internal::{copy_to_clipboard, focus_after_frame};

/// The details of one call: identity and timing, the error, and tabs for the
/// request, the response and the earlier attempts.
#[component]
pub(super) fn CallDetails(
    call: Call,
    agent: String,
    now: u64,
    base: String,
    tab: DetailTab,
    on_tab: EventHandler<DetailTab>,
    on_close: EventHandler<()>,
) -> Element {
    let panel_id = format!("{base}-panel");
    let active_tab_id = tab_dom(&base, tab);
    let tabs: Vec<(DetailTab, String, &'static str)> = DetailTab::ALL
        .into_iter()
        .map(|t| (t, tab_dom(&base, t), t.label()))
        .collect();
    let attempts: Vec<String> = call
        .retries
        .iter()
        .enumerate()
        .map(|(i, retry)| attempt_text(i, retry))
        .collect();
    let tab_base = base.clone();
    let title = call.name.clone();
    let meta = format!(
        "{} by {agent}, {}",
        kind_phrase(call.kind),
        status_word(call.status)
    );
    let elapsed = elapsed_text(&call, now);
    let started = format_duration(call.start);
    let ended = call.end.map(format_duration);
    let tokens = match (call.tokens_in, call.tokens_out) {
        (None, None) => None,
        (tokens_in, tokens_out) => Some(format!(
            "in {}, out {}",
            tokens_in.map_or("–".to_string(), abbreviate),
            tokens_out.map_or("–".to_string(), abbreviate)
        )),
    };
    let bytes = call.bytes.map(|b| format!("{} bytes", abbreviate(b)));
    let code = call.code.clone();
    let error = call.error.clone();
    let request = call.request.as_ref().map(payload_text).unwrap_or_default();
    let response = call.response.as_ref().map(payload_text).unwrap_or_default();
    let has_request = call.request.is_some();
    let has_response = call.response.is_some();
    let final_text = format!(
        "Final attempt: {} after {}",
        status_word(call.status),
        elapsed
    );

    rsx! {
        aside {
            class: "kit-cw__details",
            "aria-label": "Call details: {title}",
            header { class: "kit-cw__details-head",
                div { class: "kit-cw__details-title",
                    h3 { class: "kit-cw__details-name", title: "{title}", "{title}" }
                    p { class: "kit-cw__details-meta", "{meta}" }
                }
                button {
                    r#type: "button",
                    class: "kit-cw__close",
                    "aria-label": "Close details",
                    onclick: move |_| on_close.call(()),
                    "×"
                }
            }
            if let Some(error) = error {
                p { class: "kit-cw__error", "{error}" }
            }
            dl { class: "kit-cw__facts",
                dt { "Started" }
                dd { "{started}" }
                dt { "Elapsed" }
                dd { "{elapsed}" }
                if let Some(ended) = ended {
                    dt { "Ended" }
                    dd { "{ended}" }
                }
                if let Some(tokens) = tokens {
                    dt { "Tokens" }
                    dd { "{tokens}" }
                }
                if let Some(bytes) = bytes {
                    dt { "Size" }
                    dd { "{bytes}" }
                }
                if let Some(code) = code {
                    dt { "Code" }
                    dd { "{code}" }
                }
            }
            div {
                class: "kit-cw__tabs",
                role: "tablist",
                "aria-label": "Call details",
                onkeydown: move |event: KeyboardEvent| {
                    let step: i64 = match event.key() {
                        Key::ArrowRight => 1,
                        Key::ArrowLeft => -1,
                        _ => return,
                    };
                    event.prevent_default();
                    let at = DetailTab::ALL.iter().position(|t| *t == tab).unwrap_or(0) as i64;
                    let next = DetailTab::ALL[(at + step).rem_euclid(DetailTab::ALL.len() as i64) as usize];
                    on_tab.call(next);
                    focus_after_frame(&tab_dom(&tab_base, next));
                },
                for (t, id, label) in tabs {
                    button {
                        r#type: "button",
                        role: "tab",
                        id: "{id}",
                        "aria-selected": if t == tab { "true" } else { "false" },
                        "aria-controls": "{panel_id}",
                        tabindex: if t == tab { "0" } else { "-1" },
                        onclick: move |_| on_tab.call(t),
                        "{label}"
                    }
                }
            }
            div { class: "kit-cw__panel", role: "tabpanel", id: "{panel_id}", "aria-labelledby": "{active_tab_id}",
                if tab == DetailTab::Request {
                    PayloadBlock { label: "request", has_text: has_request, text: request }
                }
                if tab == DetailTab::Response {
                    PayloadBlock { label: "response", has_text: has_response, text: response }
                }
                if tab == DetailTab::Retries {
                    ol { class: "kit-cw__attempts",
                        if attempts.is_empty() {
                            li { class: "kit-cw__attempt", "No earlier attempts." }
                        }
                        for line in attempts {
                            li { class: "kit-cw__attempt", "{line}" }
                        }
                        li { class: "kit-cw__attempt kit-cw__attempt--final", "{final_text}" }
                    }
                }
            }
        }
    }
}

/// A request or response body with its copy action. The copied text is the text shown.
#[component]
fn PayloadBlock(#[props(into)] label: String, has_text: bool, text: String) -> Element {
    let copy = text.clone();
    rsx! {
        if has_text {
            div { class: "kit-cw__block-wrap",
                button {
                    r#type: "button",
                    class: "kit-cw__copy",
                    "aria-label": "Copy {label}",
                    onclick: move |_| copy_to_clipboard(&copy),
                    "Copy"
                }
                pre { class: "kit-cw__block", tabindex: "0", "aria-label": "{label}", "{text}" }
            }
        } else {
            p { class: "kit-cw__none", "No {label} recorded." }
        }
    }
}
