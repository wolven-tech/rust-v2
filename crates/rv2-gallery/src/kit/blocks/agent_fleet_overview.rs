use crate::kit::blocks::MIN;
use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn FleetItem() -> Element {
    use rv2_kit::blocks::agent_fleet_overview::*;
    let mut filter = use_signal(StatusFilter::default);
    let mut spot = use_signal(|| None::<String>);
    let agent = |id: &str,
                 name: &str,
                 model: &str,
                 parent: Option<&str>,
                 status: AgentStatus,
                 task: &str,
                 cost: f64,
                 secs: u64| FleetAgent {
        id: id.into(),
        name: name.into(),
        model_label: model.into(),
        parent_id: parent.map(Into::into),
        status,
        cost_usd: cost,
        elapsed_secs: secs,
        current_task: task.into(),
    };
    let agents = vec![
        agent(
            "planner",
            "Planner",
            "Large model",
            None,
            AgentStatus::Running,
            "Splitting the launch into three checks",
            1.42,
            1260,
        ),
        agent(
            "support",
            "Support lead",
            "Mid model",
            None,
            AgentStatus::Running,
            "Answering open tickets in the queue",
            1.02,
            1740,
        ),
        agent(
            "clerk",
            "Data clerk",
            "Small model",
            None,
            AgentStatus::Waiting,
            "Rotating the webhook secret",
            0.05,
            660,
        ),
        agent(
            "research",
            "Researcher",
            "Mid model",
            Some("planner"),
            AgentStatus::Done,
            "Comparing four rival listings",
            0.31,
            840,
        ),
        agent(
            "drafter",
            "Drafter",
            "Mid model",
            Some("planner"),
            AgentStatus::Running,
            "Writing three plan descriptions",
            0.22,
            540,
        ),
        agent(
            "publisher",
            "Publisher",
            "Small model",
            Some("planner"),
            AgentStatus::Waiting,
            "Waiting for approval to send",
            0.08,
            360,
        ),
        agent(
            "reply",
            "Reply writer",
            "Mid model",
            Some("support"),
            AgentStatus::Failed,
            "Reply draft blocked by policy check",
            0.12,
            240,
        ),
    ];
    let inbox = vec![
        InboxItem {
            id: "i1".into(),
            agent_id: "publisher".into(),
            kind: InboxKind::Decision,
            title: "Send the launch email to 240 accounts?".into(),
            detail: "The list is final and the send window opens at 10 AM.".into(),
            waiting_secs: 840,
            actions: vec![
                InboxAction {
                    id: "reject".into(),
                    label: "Reject".into(),
                },
                InboxAction {
                    id: "approve".into(),
                    label: "Approve".into(),
                },
            ],
        },
        InboxItem {
            id: "i2".into(),
            agent_id: "clerk".into(),
            kind: InboxKind::Decision,
            title: "Rotate the webhook secret now?".into(),
            detail: "The old secret stays valid for 24 hours after rotation.".into(),
            waiting_secs: 660,
            actions: vec![
                InboxAction {
                    id: "reject".into(),
                    label: "Reject".into(),
                },
                InboxAction {
                    id: "approve".into(),
                    label: "Approve".into(),
                },
            ],
        },
        InboxItem {
            id: "i3".into(),
            agent_id: "reply".into(),
            kind: InboxKind::Failure,
            title: "Reply draft blocked by policy check".into(),
            detail: "The draft quotes a price that is not in the approved list.".into(),
            waiting_secs: 360,
            actions: vec![
                InboxAction {
                    id: "retry".into(),
                    label: "Retry".into(),
                },
                InboxAction {
                    id: "dismiss".into(),
                    label: "Dismiss".into(),
                },
            ],
        },
    ];
    let event = |minutes: u64, agent: &str, outcome: Outcome| ActivityPoint {
        at: NOW_MS - minutes * MIN,
        agent_id: agent.into(),
        outcome,
    };
    let activity = vec![
        event(100, "research", Outcome::Done),
        event(80, "clerk", Outcome::NeedsYou),
        event(70, "reply", Outcome::Failed),
        event(40, "publisher", Outcome::NeedsYou),
        event(30, "support", Outcome::Done),
        event(20, "research", Outcome::Done),
        event(10, "support", Outcome::Done),
    ];
    let mut agents_sig = use_signal(|| agents.clone());
    let mut inbox_sig = use_signal(|| inbox.clone());
    rsx! {
        Item { slug: "agent-fleet-overview", name: "AgentFleetOverview",
            AgentFleetOverview {
                agents: agents_sig(),
                inbox_items: inbox_sig(),
                activity: activity,
                last_seen_at: NOW_MS - 120 * MIN,
                now_at: gallery_now(),
                heading_text: "Mission control",
                since_label: "Since 9:10 AM · 2h",
                range_labels: ("9:10 AM".to_string(), "Now".to_string()),
                status_filter: filter(),
                on_status_filter_change: move |f: StatusFilter| filter.set(f),
                spotlight_agent_id: spot(),
                on_spotlight_change: move |s: Option<String>| spot.set(s),
                on_inbox_answer: move |(item_id, _action): (String, String)| {
                    let answered = inbox_sig().into_iter().find(|i| i.id == item_id);
                    inbox_sig.write().retain(|i| i.id != item_id);
                    if let Some(item) = answered {
                        for a in agents_sig.write().iter_mut().filter(|a| a.id == item.agent_id) {
                            a.status = AgentStatus::Running;
                        }
                    }
                },
                on_clear_failed: move |id: String| {
                    agents_sig.write().retain(|a| a.id != id);
                    inbox_sig.write().retain(|i| i.agent_id != id);
                    if spot().as_deref() == Some(id.as_str()) {
                        spot.set(None);
                    }
                },
            }
        }
    }
}
