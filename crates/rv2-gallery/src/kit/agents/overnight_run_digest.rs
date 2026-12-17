use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn OvernightRunDigestDemo() -> Element {
    use rv2_kit::agents::overnight_run_digest::{
        ActFuture, ActionWhich, DigestEvent, DigestLane, MainAction, OvernightRunDigest,
    };
    let mut last = use_signal(String::new);
    let mut reverted = use_signal(Vec::<String>::new);
    let ev = |key: &str,
              hours_ago: u64,
              lane: DigestLane,
              title: &str,
              detail: &str,
              action: Option<&str>| {
        DigestEvent {
            event_key: key.into(),
            happened_at: Some(NOW_MS - hours_ago * 3_600_000),
            event_lane: lane,
            event_title: title.into(),
            event_detail: Some(detail.into()),
            repeat_count: None,
            main_action: action.map(|a| MainAction {
                action_label: a.into(),
            }),
            inspect_available: true,
            past_tense_label: Some("Applied".into()),
            reversible: true,
        }
    };
    let mut billing = ev(
        "e1",
        4,
        DigestLane::Errored,
        "Sync billing events",
        "Upstream returned 503 and the retries ran out",
        Some("Retry"),
    );
    billing.repeat_count = Some(2);
    let events = vec![
        ev(
            "d1",
            7,
            DigestLane::AwaitingDecision,
            "Merge 3 duplicate contacts",
            "Same email address in the CRM and billing exports",
            Some("Merge"),
        ),
        ev(
            "d2",
            5,
            DigestLane::AwaitingDecision,
            "Send renewal emails to 14 accounts",
            "Drafted by the outreach agent; needs your sign-off",
            Some("Approve"),
        ),
        ev(
            "d3",
            3,
            DigestLane::AwaitingDecision,
            "Publish the pricing page draft",
            "Copy reviewed; waiting for the go-ahead",
            Some("Publish"),
        ),
        ev(
            "d4",
            9,
            DigestLane::AwaitingDecision,
            "Rotate the staging API key",
            "Expires in 6 days; the old key still works",
            Some("Rotate"),
        ),
        billing,
        ev(
            "e2",
            2,
            DigestLane::Errored,
            "Export to CSV failed",
            "Timed out after 240 s at 38,000 rows",
            Some("Retry"),
        ),
        ev(
            "c1",
            6,
            DigestLane::Completed,
            "Applied 3 label rules",
            "Rules ran over the support inbox",
            None,
        ),
        ev(
            "c2",
            1,
            DigestLane::Completed,
            "Generated weekly metrics",
            "Revenue, usage and churn tables for the week",
            None,
        ),
    ];
    rsx! {
        Item { slug: "overnight-run-digest", name: "OvernightRunDigest",
            OvernightRunDigest {
                digest_events: events,
                away_since: NOW_MS - 8 * 3_600_000,
                now_at: Some(gallery_now()),
                replay_on_open: false,
                acted_keys: Some(vec!["c1".to_string()]),
                reverted_keys: Some(reverted()),
                on_act: move |(e, w): (DigestEvent, ActionWhich)| {
                    last.set(format!("act {} {w:?}", e.event_key));
                    Box::pin(async { Ok(()) }) as ActFuture
                },
                on_revert: move |e: DigestEvent| {
                    last.set(format!("revert {}", e.event_key));
                    reverted.with_mut(|list| list.push(e.event_key));
                },
                on_reapply: move |e: DigestEvent| {
                    last.set(format!("reapply {}", e.event_key));
                    reverted.with_mut(|list| list.retain(|key| *key != e.event_key));
                },
            }
            div { class: "gl-out", "data-out": "overnight-run-digest", "{last()}" }
        }
    }
}
