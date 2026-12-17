use crate::kit::blocks::MIN;
use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn TimelineItem() -> Element {
    use rv2_kit::blocks::agent_fleet_overview::{
        AgentStatus, InboxAction, InboxItem, InboxKind, StatusFilter,
    };
    use rv2_kit::blocks::agent_timeline_overview::*;
    let mut filter = use_signal(StatusFilter::default);
    let mut spot = use_signal(|| None::<String>);
    let now = gallery_now();
    let mut window = use_signal(|| None::<(u64, u64)>);
    let (from, to) = window().unwrap_or((now - 30 * MIN, now));
    let agent = |id: &str, name: &str, model: &str, status: AgentStatus| TimelineAgent {
        id: id.into(),
        name: name.into(),
        model_label: model.into(),
        status,
    };
    let agents = vec![
        agent("planner", "Planner", "Large model", AgentStatus::Running),
        agent("scout", "Scout", "Mid model", AgentStatus::Running),
        agent("drafter", "Drafter", "Mid model", AgentStatus::Done),
        agent("publisher", "Publisher", "Mid model", AgentStatus::Waiting),
        agent("support", "Support", "Small model", AgentStatus::Running),
        agent("invoicer", "Invoicer", "Small model", AgentStatus::Failed),
        agent("monitor", "Monitor", "Small model", AgentStatus::Waiting),
    ];
    let span = |id: &str,
                agent: &str,
                label: &str,
                start: u64,
                end: Option<u64>,
                status: AgentStatus,
                error: Option<&str>| TimelineSpan {
        id: id.into(),
        agent_id: agent.into(),
        label: label.into(),
        start_at: start,
        end_at: end,
        status,
        error_line: error.map(Into::into),
    };
    let spans = vec![
        span(
            "a",
            "planner",
            "Outline the launch",
            NOW_MS - 25 * MIN,
            None,
            AgentStatus::Running,
            None,
        ),
        span(
            "b",
            "scout",
            "Compare vendor prices",
            NOW_MS - 18 * MIN,
            None,
            AgentStatus::Running,
            None,
        ),
        span(
            "c",
            "drafter",
            "Draft launch copy",
            NOW_MS - 20 * MIN,
            Some(NOW_MS - 8 * MIN),
            AgentStatus::Done,
            None,
        ),
        span(
            "d",
            "publisher",
            "Stage the release",
            NOW_MS - 9 * MIN,
            None,
            AgentStatus::Waiting,
            None,
        ),
        span(
            "e",
            "support",
            "Answer 38 tickets",
            NOW_MS - 25 * MIN,
            None,
            AgentStatus::Running,
            None,
        ),
        span(
            "f",
            "invoicer",
            "Send invoice batch",
            NOW_MS - 12 * MIN,
            Some(NOW_MS - 6 * MIN),
            AgentStatus::Failed,
            Some("Ledger rejected row 212: tax code missing"),
        ),
        span(
            "g",
            "monitor",
            "Watch the error budget",
            NOW_MS - 5 * MIN,
            None,
            AgentStatus::Waiting,
            None,
        ),
    ];
    let activity = vec![
        TimelineEvent {
            at_ms: NOW_MS - 3 * MIN,
            status: AgentStatus::Done,
        },
        TimelineEvent {
            at_ms: NOW_MS - 10 * MIN,
            status: AgentStatus::Done,
        },
        TimelineEvent {
            at_ms: NOW_MS - 8 * MIN,
            status: AgentStatus::Done,
        },
        TimelineEvent {
            at_ms: NOW_MS - 15 * MIN,
            status: AgentStatus::Done,
        },
        TimelineEvent {
            at_ms: NOW_MS - 9 * MIN,
            status: AgentStatus::Waiting,
        },
        TimelineEvent {
            at_ms: NOW_MS - 5 * MIN,
            status: AgentStatus::Waiting,
        },
        TimelineEvent {
            at_ms: NOW_MS - 6 * MIN,
            status: AgentStatus::Failed,
        },
    ];
    let inbox = vec![
        InboxItem {
            id: "i1".into(),
            agent_id: "publisher".into(),
            kind: InboxKind::Decision,
            title: "Ship the release notes?".into(),
            detail: "Copy passed review. Publish to the blog?".into(),
            waiting_secs: 14 * 60,
            actions: vec![
                InboxAction {
                    id: "approve".into(),
                    label: "Approve".into(),
                },
                InboxAction {
                    id: "reject".into(),
                    label: "Reject".into(),
                },
            ],
        },
        InboxItem {
            id: "i2".into(),
            agent_id: "invoicer".into(),
            kind: InboxKind::Failure,
            title: "Invoice batch stopped".into(),
            detail: "Ledger rejected row 212: tax code missing".into(),
            waiting_secs: 6 * 60,
            actions: vec![InboxAction {
                id: "retry".into(),
                label: "Retry".into(),
            }],
        },
        InboxItem {
            id: "i3".into(),
            agent_id: "monitor".into(),
            kind: InboxKind::Decision,
            title: "Raise the alert threshold?".into(),
            detail: "The error budget is at 80% for the week.".into(),
            waiting_secs: 11 * 60,
            actions: vec![
                InboxAction {
                    id: "approve".into(),
                    label: "Approve".into(),
                },
                InboxAction {
                    id: "reject".into(),
                    label: "Reject".into(),
                },
            ],
        },
    ];
    let mut agents_sig = use_signal(|| agents.clone());
    let mut spans_sig = use_signal(|| spans.clone());
    let mut inbox_sig = use_signal(|| inbox.clone());
    rsx! {
        Item { slug: "agent-timeline-overview", name: "AgentTimelineOverview",
            AgentTimelineOverview {
                agents: agents_sig(),
                spans: spans_sig(),
                inbox_items: inbox_sig(),
                window_from: from,
                window_to: to,
                now_ms: now,
                last_seen_at: NOW_MS - 25 * MIN,
                activity: activity.clone(),
                status_filter: filter(),
                on_status_filter_change: move |f: StatusFilter| filter.set(f),
                spotlight_agent_id: spot(),
                on_spotlight_change: move |s: Option<String>| spot.set(s),
                on_inbox_answer: move |(item_id, _action): (String, String)| {
                    let owner = inbox_sig().into_iter().find(|i| i.id == item_id).map(|i| i.agent_id);
                    inbox_sig.write().retain(|i| i.id != item_id);
                    if let Some(agent_id) = owner {
                        for s in spans_sig.write().iter_mut().filter(|s| s.agent_id == agent_id && s.status == AgentStatus::Waiting) {
                            s.status = AgentStatus::Done;
                            s.end_at = Some(now);
                        }
                        for a in agents_sig.write().iter_mut().filter(|a| a.id == agent_id) {
                            a.status = AgentStatus::Done;
                        }
                    }
                },
                on_window_change: move |w: (u64, u64)| window.set(Some(w)),
            }
        }
    }
}
