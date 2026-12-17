use crate::kit::{Item, NOW_MS};
use dioxus::prelude::*;

#[component]
pub fn PendingDecisionStackDemo() -> Element {
    use rv2_kit::components::pending_decision_stack::{
        DecisionItem, PendingDecisionStack, RequestKind, RequestStatus, Resolution,
    };
    let mut last = use_signal(String::new);
    let item = |id: &str,
                requester: &str,
                mark: &str,
                summary: &str,
                kind: RequestKind,
                status: RequestStatus,
                waited_secs: i64| DecisionItem {
        id: id.into(),
        requester: requester.into(),
        requester_mark: Some(mark.into()),
        request_kind: kind,
        request_summary: summary.into(),
        request_reason: format!("{summary} is the next step in the migration."),
        request_status: status,
        requested_at: Some(NOW_MS as i64 / 1000 - waited_secs),
        decided_ago: String::new(),
        request_payload: Some("rm -rf build/".into()),
        change_lines: vec![],
        touched_paths: vec!["build/".into()],
        prior_steps: vec!["Compiled".into()],
        waiting_steps: vec!["Deploy".into()],
        person_note: None,
    };
    let items = vec![
        item(
            "d1",
            "Ops agent",
            "OA",
            "Delete build output",
            RequestKind::Tool,
            RequestStatus::Open,
            120,
        ),
        item(
            "d2",
            "Sales agent",
            "SA",
            "Message the vendor",
            RequestKind::Message,
            RequestStatus::Open,
            480,
        ),
        item(
            "d3",
            "Finance agent",
            "FA",
            "Edit pricing sheet",
            RequestKind::File,
            RequestStatus::Open,
            900,
        ),
        item(
            "d4",
            "Release agent",
            "RA",
            "Run cleanup job",
            RequestKind::Agent,
            RequestStatus::Approved,
            1_500,
        ),
        item(
            "d5",
            "Docs agent",
            "DA",
            "Publish changelog",
            RequestKind::File,
            RequestStatus::Edited,
            2_100,
        ),
        item(
            "d6",
            "Mail agent",
            "MA",
            "Send test email",
            RequestKind::Message,
            RequestStatus::Rejected,
            2_700,
        ),
    ];
    rsx! {
        Item { slug: "pending-decision-stack", name: "PendingDecisionStack",
            PendingDecisionStack {
                decision_items: items,
                run_subject: "Migration run",
                is_running: true,
                on_resolve: move |r: Resolution| last.set(format!("{} {:?}", r.id, r.outcome)),
            }
            div { class: "gl-out", "data-out": "pending-decision-stack", "{last()}" }
        }
    }
}
