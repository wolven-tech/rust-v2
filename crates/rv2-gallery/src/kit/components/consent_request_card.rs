use crate::kit::{Item, NOW_MS};
use dioxus::prelude::*;

#[component]
pub fn ConsentRequestCardDemo() -> Element {
    use rv2_kit::components::consent_request_card::{
        ConsentRequestCard, ConsentRisk, DeclineCause, DetailRow, GrantOptions,
    };
    let mut last = use_signal(String::new);
    rsx! {
        Item { slug: "consent-request-card", name: "ConsentRequestCard",
            ConsentRequestCard {
                request_title: "Send weekly digest to 12 subscribers",
                context_line: "Requested by Digest agent. Uses the Monday template.",
                risk_level: Some(ConsentRisk::Medium),
                detail_rows: vec![
                    DetailRow { key_label: "Recipients".into(), value: "12 subscribers".into() },
                    DetailRow { key_label: "Template".into(), value: "Weekly digest v3".into() },
                    DetailRow { key_label: "Sends at".into(), value: "08:00 UTC".into() },
                ],
                timeout_seconds: Some(45),
                on_grant: move |o: GrantOptions| last.set(format!("grant keep={}", o.keep_for_action)),
                on_decline: move |c: DeclineCause| last.set(format!("decline {c:?}")),
                on_amend: move |_| last.set("amend".into()),
                on_timeout: move |_| last.set("timeout".into()),
                current_time: NOW_MS as i64 / 1000,
            }
            div { class: "gl-out", "data-out": "consent-request-card", "{last()}" }
        }
    }
}
