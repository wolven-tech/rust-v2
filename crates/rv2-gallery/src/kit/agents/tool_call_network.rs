use crate::kit::{Item, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn ToolCallNetworkDemo() -> Element {
    use rv2_kit::agents::tool_call_network::{
        Condition, Entity, Exchange, ExchangeResult, NodeRole, ToolCallNetwork,
    };
    let mut last = use_signal(String::new);
    let now = gallery_now();
    let ent = |id: &str,
               name: &str,
               role: NodeRole,
               cond: Condition,
               centre: bool,
               activity: Option<&str>| Entity {
        id: id.into(),
        name: name.into(),
        node_role: role,
        compact_label: None,
        glyph: None,
        summary_line: None,
        condition: cond,
        activity: activity.map(|a| a.into()),
        spend: Some(0.05),
        is_centre: centre,
    };
    let entities = vec![
        ent(
            "orchestrator",
            "Orchestrator",
            NodeRole::Agent,
            Condition::Working,
            true,
            Some("Planning the brief"),
        ),
        ent(
            "researcher",
            "Researcher",
            NodeRole::Agent,
            Condition::Working,
            false,
            Some("Reading competitor pages"),
        ),
        ent(
            "analyst",
            "Analyst",
            NodeRole::Agent,
            Condition::Waiting,
            false,
            Some("Needs a threshold decision"),
        ),
        ent(
            "coder",
            "Coder",
            NodeRole::Agent,
            Condition::Idle,
            false,
            None,
        ),
        ent(
            "search",
            "Web search",
            NodeRole::Tool,
            Condition::Idle,
            false,
            None,
        ),
        ent(
            "notion",
            "Notion",
            NodeRole::Tool,
            Condition::Idle,
            false,
            None,
        ),
        ent(
            "database",
            "Database",
            NodeRole::Tool,
            Condition::Error,
            false,
            None,
        ),
        ent(
            "calendar",
            "Calendar",
            NodeRole::Tool,
            Condition::Idle,
            false,
            None,
        ),
        ent(
            "github",
            "GitHub",
            NodeRole::Tool,
            Condition::Idle,
            false,
            None,
        ),
        ent(
            "slack",
            "Slack",
            NodeRole::Tool,
            Condition::Done,
            false,
            None,
        ),
        ent("you", "You", NodeRole::User, Condition::Idle, false, None),
    ];
    let exchange = |id: &str,
                    from: &str,
                    to: &str,
                    ago_ms: u64,
                    result: ExchangeResult,
                    caption: &str,
                    latency: Option<u64>| Exchange {
        id: id.into(),
        from_id: from.into(),
        to_id: to.into(),
        sent_at_ms: now - ago_ms,
        result,
        caption: Some(caption.into()),
        latency_ms: latency,
    };
    let exchanges = vec![
        exchange(
            "x1",
            "orchestrator",
            "researcher",
            40_000,
            ExchangeResult::Ok,
            "brief",
            Some(1_800),
        ),
        exchange(
            "x2",
            "researcher",
            "search",
            30_000,
            ExchangeResult::Ok,
            "query",
            Some(640),
        ),
        exchange(
            "x3",
            "analyst",
            "database",
            12_000,
            ExchangeResult::Error,
            "select",
            Some(4_200),
        ),
        exchange(
            "x4",
            "coder",
            "github",
            20_000,
            ExchangeResult::Ok,
            "open PR",
            Some(2_400),
        ),
        exchange(
            "x5",
            "orchestrator",
            "researcher",
            3_000,
            ExchangeResult::Pending,
            "follow-up",
            None,
        ),
    ];
    rsx! {
        Item { slug: "tool-call-network", name: "ToolCallNetwork",
            ToolCallNetwork {
                entities,
                links: [
                    ("orchestrator", "researcher"),
                    ("orchestrator", "analyst"),
                    ("orchestrator", "coder"),
                    ("orchestrator", "you"),
                    ("researcher", "search"),
                    ("researcher", "notion"),
                    ("analyst", "database"),
                    ("analyst", "calendar"),
                    ("coder", "github"),
                    ("coder", "slack"),
                ]
                .map(|(from, to)| (from.to_string(), to.to_string()))
                .to_vec(),
                exchanges,
                clock_now_ms: Some(now),
                on_focus_node: move |e: Option<Entity>| last.set(format!("focus {}", e.map(|x| x.id).unwrap_or("none".into()))),
            }
            div { class: "gl-out", "data-out": "tool-call-network", "{last()}" }
        }
    }
}
