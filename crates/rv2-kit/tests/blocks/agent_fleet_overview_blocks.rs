use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::blocks::agent_fleet_overview::{
    ActivityPoint, AgentFleetOverview, AgentStatus, FleetAgent, InboxAction, InboxItem, InboxKind,
    Outcome, StatusFilter, activity_curve, activity_summary, child_count, inbox_item_visible,
    status_counts, wait_label,
};

fn fleet_agent(id: &str, parent: Option<&str>, status: AgentStatus) -> FleetAgent {
    FleetAgent {
        id: id.into(),
        name: id.into(),
        model_label: "m".into(),
        parent_id: parent.map(Into::into),
        status,
        cost_usd: 0.0,
        elapsed_secs: 0,
        current_task: String::new(),
    }
}

fn fleet() -> Vec<FleetAgent> {
    vec![
        fleet_agent("lead", None, AgentStatus::Running),
        fleet_agent("api", Some("lead"), AgentStatus::Running),
        fleet_agent("ui", Some("lead"), AgentStatus::Failed),
        fleet_agent("docs", None, AgentStatus::Waiting),
    ]
}

#[test]
fn fleet_counts_and_child_count_ignore_the_filter() {
    let agents = fleet();
    assert_eq!(status_counts(&agents), [4, 2, 1, 1]);
    assert_eq!(child_count(&agents, "lead"), 2);
}

#[test]
fn fleet_activity_outside_the_filter_is_not_counted() {
    let agents = fleet();
    let points = vec![
        ActivityPoint {
            at: 10,
            agent_id: "ui".into(),
            outcome: Outcome::Failed,
        },
        ActivityPoint {
            at: 20,
            agent_id: "docs".into(),
            outcome: Outcome::NeedsYou,
        },
        ActivityPoint {
            at: 30,
            agent_id: "api".into(),
            outcome: Outcome::Done,
        },
    ];
    assert_eq!(
        activity_summary(&points, &agents, StatusFilter::Failed),
        (0, 0, 1)
    );
    assert_eq!(
        activity_summary(&points, &agents, StatusFilter::All),
        (1, 1, 1)
    );
    assert_eq!(
        activity_curve(&points, &agents, StatusFilter::Failed, 0, 40).len(),
        1
    );
}

#[test]
fn fleet_inbox_follows_its_agent_status() {
    let agents = fleet();
    let item = InboxItem {
        id: "i".into(),
        agent_id: "ui".into(),
        kind: InboxKind::Failure,
        title: "t".into(),
        detail: "d".into(),
        waiting_secs: 90,
        actions: vec![InboxAction {
            id: "retry".into(),
            label: "Retry".into(),
        }],
    };
    assert!(inbox_item_visible(&item, &agents, StatusFilter::Failed));
    assert!(!inbox_item_visible(&item, &agents, StatusFilter::Running));
    assert_eq!(wait_label(90), "1 min");
}

#[test]
fn fleet_renders_tree_roles_and_filter_empty_message() {
    fn app() -> Element {
        rsx! { AgentFleetOverview { agents: fleet(), inbox_items: vec![], activity: vec![], last_seen_at: 0, now_at: 100, status_filter: StatusFilter::Failed } }
    }
    let html = render(app);
    assert!(html.contains("role=\"tree\""));
    assert!(html.contains("Nothing needs you right now."));
    assert!(html.contains("aria-label=\"ui\""));
    assert!(!html.contains("aria-label=\"api\""));
}
