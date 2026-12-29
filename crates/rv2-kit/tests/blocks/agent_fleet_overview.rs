use crate::common::render;
use crate::{MIN, NOW};
use dioxus::prelude::*;
use rv2_kit::blocks::agent_fleet_overview::{
    ActivityPoint, AgentFleetOverview, AgentStatus, FleetAgent, InboxAction, InboxItem, InboxKind,
    Outcome, StatusFilter, activity_curve, activity_markers, activity_summary, child_count,
    inbox_item_visible, status_counts, wait_label,
};

fn fleet_agent(id: &str, parent: Option<&str>, status: AgentStatus, cost: f64) -> FleetAgent {
    FleetAgent {
        id: id.into(),
        name: id.into(),
        model_label: "m".into(),
        parent_id: parent.map(Into::into),
        status,
        cost_usd: cost,
        elapsed_secs: 60,
        current_task: "task".into(),
    }
}

fn fleet_fixture_agents() -> Vec<FleetAgent> {
    vec![
        fleet_agent("planner", None, AgentStatus::Running, 1.42),
        fleet_agent("support", None, AgentStatus::Running, 1.02),
        fleet_agent("clerk", None, AgentStatus::Waiting, 0.05),
        fleet_agent("research", Some("planner"), AgentStatus::Done, 0.31),
        fleet_agent("drafter", Some("planner"), AgentStatus::Running, 0.22),
        fleet_agent("publisher", Some("planner"), AgentStatus::Waiting, 0.08),
        fleet_agent("reply", Some("support"), AgentStatus::Failed, 0.12),
    ]
}

#[test]
fn fleet_summary_line_and_filter_counts_match_the_agents() {
    fn app() -> Element {
        rsx! {
            AgentFleetOverview {
                agents: fleet_fixture_agents(),
                inbox_items: vec![],
                activity: vec![],
                last_seen_at: 0,
                now_at: 7_200_000,
                heading_text: "Mission control",
            }
        }
    }
    let html = render(app);
    assert!(html.contains("3 leads · 4 sub-agents · 3 running · 2 waiting on you · $3.22"));
    for label in ["All 7", "Running 3", "Needs you 2", "Failed 1"] {
        assert!(html.contains(label), "{label}");
    }
    assert!(html.contains("Since you looked"));
}

#[test]
fn fleet_activity_has_one_marker_per_event_with_its_outcome() {
    let agents = fleet_fixture_agents();
    let activity = vec![
        ActivityPoint {
            at: 100,
            agent_id: "research".into(),
            outcome: Outcome::Done,
        },
        ActivityPoint {
            at: 200,
            agent_id: "clerk".into(),
            outcome: Outcome::NeedsYou,
        },
        ActivityPoint {
            at: 300,
            agent_id: "reply".into(),
            outcome: Outcome::Failed,
        },
    ];
    let markers = activity_markers(&activity, &agents, StatusFilter::default(), 0, 1000);
    assert_eq!(markers.len(), 3);
    assert_eq!(markers[1].2.word(), "needs you");
    assert!(markers[0].0 < markers[2].0, "markers run in time order");
}

fn timeline_app() -> Element {
    use rv2_kit::blocks::agent_fleet_overview::{AgentStatus, StatusFilter};
    use rv2_kit::blocks::agent_timeline_overview::{
        AgentTimelineOverview, TimelineAgent, TimelineEvent, TimelineSpan,
    };
    let agent = |id: &str, status: AgentStatus| TimelineAgent {
        id: id.into(),
        name: id.into(),
        model_label: "Mid model".into(),
        status,
    };
    let event = |at: u64, status: AgentStatus| TimelineEvent { at_ms: at, status };
    rsx! {
        AgentTimelineOverview {
            agents: vec![
                agent("planner", AgentStatus::Running),
                agent("scout", AgentStatus::Running),
                agent("drafter", AgentStatus::Done),
                agent("publisher", AgentStatus::Waiting),
                agent("support", AgentStatus::Running),
                agent("invoicer", AgentStatus::Failed),
                agent("monitor", AgentStatus::Waiting),
            ],
            spans: vec![TimelineSpan {
                id: "a".into(),
                agent_id: "planner".into(),
                label: "Outline the launch".into(),
                start_at: NOW - 25 * MIN,
                end_at: None,
                status: AgentStatus::Running,
                error_line: None,
            }],
            inbox_items: vec![],
            window_from: NOW - 30 * MIN,
            window_to: NOW,
            now_ms: NOW,
            last_seen_at: NOW - 25 * MIN,
            activity: vec![
                event(NOW - 3 * MIN, AgentStatus::Done),
                event(NOW - 10 * MIN, AgentStatus::Done),
                event(NOW - 8 * MIN, AgentStatus::Done),
                event(NOW - 15 * MIN, AgentStatus::Done),
                event(NOW - 9 * MIN, AgentStatus::Waiting),
                event(NOW - 5 * MIN, AgentStatus::Waiting),
                event(NOW - 6 * MIN, AgentStatus::Failed),
            ],
            status_filter: StatusFilter::All,
        }
    }
}

#[test]
fn timeline_draws_one_lane_per_agent_and_one_curve_dot_per_event() {
    let html = render(timeline_app);
    assert_eq!(html.matches("class=\"kit-tl__lane\"").count(), 7);
    assert_eq!(html.matches("class=\"kit-tl__dot\"").count(), 7);
    assert!(html.contains("4 done"));
    assert!(html.contains("2 waiting"));
    assert!(html.contains("1 failed"));
    assert!(html.contains("Waiting 2"));
    assert!(html.contains("All 7"));
}

#[test]
fn timeline_summary_states_when_the_look_started_and_its_elapsed_time() {
    let html = render(timeline_app);
    assert!(html.contains("Since you looked"));
    assert!(html.contains("Started 25 min ago"));
    assert!(html.contains("kit-tl__pill"));
}

fn idle_agent(id: &str, parent: Option<&str>, status: AgentStatus) -> FleetAgent {
    FleetAgent {
        elapsed_secs: 0,
        current_task: String::new(),
        ..fleet_agent(id, parent, status, 0.0)
    }
}

fn fleet() -> Vec<FleetAgent> {
    vec![
        idle_agent("lead", None, AgentStatus::Running),
        idle_agent("api", Some("lead"), AgentStatus::Running),
        idle_agent("ui", Some("lead"), AgentStatus::Failed),
        idle_agent("docs", None, AgentStatus::Waiting),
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
