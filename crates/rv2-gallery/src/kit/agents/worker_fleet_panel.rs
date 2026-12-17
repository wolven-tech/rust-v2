use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn WorkerFleetPanelDemo() -> Element {
    use rv2_kit::agents::worker_fleet_panel::{
        FleetState, LeadAgent, RespondAction, SubAgent, ToolMark, WorkItem, WorkState,
        WorkerFleetPanel,
    };
    let mut last = use_signal(String::new);
    let mut expanded = use_signal(|| Some("lead-1".to_string()));
    let sub = |id: &str,
               name: &str,
               state: FleetState,
               spend: Option<f64>,
               work_items: Vec<WorkItem>,
               question: Option<&str>| SubAgent {
        id: id.into(),
        name: name.into(),
        assignment: format!("{name} task"),
        model_label: Some("model B".into()),
        state,
        work_items,
        spend,
        question: question.map(|q| q.to_string()),
        failure_text: None,
        children: Vec::new(),
    };
    let item = |label: &str, state: Option<WorkState>, tool: &str, secs: Option<u64>| WorkItem {
        label: label.into(),
        state,
        tool_name: Some(tool.into()),
        duration: secs.map(|s| s * 1_000),
    };
    let leads = vec![
        LeadAgent {
            id: "lead-1".into(),
            name: "Research lead".into(),
            assignment: "Competitor scan".into(),
            model_label: Some("model A".into()),
            picture: None,
            tool_marks: vec![ToolMark {
                mark_source: None,
                caption: "Search".into(),
            }],
            state: FleetState::Running,
            spend: Some(0.42),
            started_at_ms: Some(NOW_MS - 300_000),
            ended_at_ms: None,
            sub_agents: vec![
                {
                    let mut pricing = sub(
                        "s1",
                        "Pricing",
                        FleetState::Running,
                        Some(0.08),
                        vec![
                            item("Pull price pages", None, "fetch", Some(38)),
                            item(
                                "Compare tiers",
                                Some(WorkState::Running),
                                "search",
                                Some(74),
                            ),
                            item("Write price table", Some(WorkState::Queued), "sheets", None),
                        ],
                        None,
                    );
                    let mut ad = sub(
                        "s4",
                        "Ad copy",
                        FleetState::Failed,
                        Some(0.03),
                        vec![item(
                            "Draft headlines",
                            Some(WorkState::Failed),
                            "model",
                            Some(21),
                        )],
                        None,
                    );
                    ad.failure_text = Some("Rate limit hit after 3 retries".into());
                    pricing.children = vec![ad];
                    pricing
                },
                sub(
                    "s2",
                    "Reviews",
                    FleetState::Waiting,
                    Some(0.05),
                    vec![item(
                        "Pull app store reviews",
                        Some(WorkState::Waiting),
                        "fetch",
                        Some(52),
                    )],
                    Some("Include app store reviews?"),
                ),
                sub(
                    "s3",
                    "Traffic",
                    FleetState::Done,
                    Some(0.04),
                    vec![item("Read analytics export", None, "analytics", Some(96))],
                    None,
                ),
            ],
        },
        LeadAgent {
            id: "lead-2".into(),
            name: "Writer lead".into(),
            assignment: "Draft the report".into(),
            model_label: None,
            picture: None,
            tool_marks: vec![],
            state: FleetState::Queued,
            spend: None,
            started_at_ms: None,
            ended_at_ms: None,
            sub_agents: vec![
                sub("s6", "Outline", FleetState::Queued, None, vec![], None),
                sub("s7", "Draft", FleetState::Queued, None, vec![], None),
            ],
        },
        LeadAgent {
            id: "lead-3".into(),
            name: "Data lead".into(),
            assignment: "Clean the price history".into(),
            model_label: Some("model B".into()),
            picture: None,
            tool_marks: vec![],
            state: FleetState::Done,
            spend: Some(0.19),
            started_at_ms: Some(NOW_MS - 900_000),
            ended_at_ms: Some(NOW_MS - 120_000),
            sub_agents: vec![sub(
                "s5",
                "Dedupe",
                FleetState::Done,
                Some(0.06),
                vec![item("Merge duplicates", None, "sheets", Some(12))],
                None,
            )],
        },
        LeadAgent {
            id: "lead-4".into(),
            name: "Ops lead".into(),
            assignment: "Watch the price feeds".into(),
            model_label: Some("model A".into()),
            picture: None,
            tool_marks: vec![],
            state: FleetState::Running,
            spend: Some(0.11),
            started_at_ms: Some(NOW_MS - 240_000),
            ended_at_ms: None,
            sub_agents: vec![
                sub(
                    "s8",
                    "Monitor",
                    FleetState::Running,
                    Some(0.07),
                    vec![item(
                        "Check uptime",
                        Some(WorkState::Running),
                        "fetch",
                        Some(9),
                    )],
                    None,
                ),
                sub("s9", "Alerts", FleetState::Queued, None, vec![], None),
            ],
        },
    ];
    rsx! {
        Item { slug: "worker-fleet-panel", name: "WorkerFleetPanel",
            WorkerFleetPanel {
                lead_agents: leads,
                expanded_id: expanded(),
                on_expand_change: move |id: Option<String>| {
                    last.set(format!("expand {id:?}"));
                    expanded.set(id);
                },
                on_pick: move |s: SubAgent| last.set(format!("pick {}", s.name)),
                on_respond: move |(s, a): (SubAgent, RespondAction)| last.set(format!("{a:?} {}", s.name)),
                clock_now_ms: Some(gallery_now()),
            }
            div { class: "gl-out", "data-out": "worker-fleet-panel", "{last()}" }
        }
    }
}
