use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::blocks::agent_team_session::{
    PlanStep, Recipients, StepStatus, TeamAgent, TeamMessage, mention_query, message_visible,
    plan_running_label, resolve_mentions, step_dimmed,
};

fn team_msg(id: &str, author: &str, to: Recipients) -> TeamMessage {
    TeamMessage {
        id: id.into(),
        author_id: author.into(),
        to,
        reply_to_id: None,
        at_label: "09:00".into(),
        text: "x".into(),
        tool_calls: vec![],
    }
}

#[test]
fn team_focus_keeps_author_and_addressed_messages_only() {
    let to_dev = team_msg("a", "pm", Recipients::Ids(vec!["dev".into()]));
    let everyone = team_msg("b", "pm", Recipients::Everyone);
    let by_dev = team_msg("c", "dev", Recipients::Everyone);
    assert!(message_visible(&to_dev, Some("dev")));
    assert!(!message_visible(&everyone, Some("dev")));
    assert!(message_visible(&by_dev, Some("dev")));
    assert!(message_visible(&everyone, None));
}

#[test]
fn team_plan_steps_dim_outside_the_focused_owner() {
    let step = PlanStep {
        id: "s".into(),
        title: "t".into(),
        owner_id: Some("qa".into()),
        status: StepStatus::Running,
        started_at_ms: Some(0),
        finished_at_ms: None,
        blocked_reason: None,
    };
    assert!(step_dimmed(&step, Some("dev")));
    assert!(!step_dimmed(&step, Some("qa")));
    assert!(!step_dimmed(&step, None));
}

#[test]
fn team_running_time_stops_when_every_started_step_finishes() {
    let done = PlanStep {
        id: "a".into(),
        title: "a".into(),
        owner_id: None,
        status: StepStatus::Done,
        started_at_ms: Some(0),
        finished_at_ms: Some(65_000),
        blocked_reason: None,
    };
    assert_eq!(
        plan_running_label(std::slice::from_ref(&done), 9_000_000),
        "1:05"
    );
    let running = PlanStep {
        id: "b".into(),
        title: "b".into(),
        owner_id: None,
        status: StepStatus::Running,
        started_at_ms: Some(0),
        finished_at_ms: None,
        blocked_reason: None,
    };
    assert_eq!(plan_running_label(&[done, running], 3_725_000), "1:02:05");
}

#[test]
fn team_mentions_resolve_and_query() {
    let agents = vec![TeamAgent {
        id: "dev".into(),
        name: "Dev".into(),
        model_label: "m".into(),
        role: "r".into(),
    }];
    assert_eq!(mention_query("ask @De"), Some("De"));
    assert_eq!(mention_query("ask @De now"), None);
    assert_eq!(
        resolve_mentions("@Dev please", &agents),
        vec!["dev".to_string()]
    );
}

#[test]
fn ssr_team_session_has_tabs_log_and_pause() {
    use rv2_kit::blocks::agent_team_session::{AgentTeamSession, ContextSegment, ContextUsage};
    fn app() -> Element {
        rsx! {
            AgentTeamSession {
                task_title: "Billing",
                team_name: "Checkout",
                agents: vec![TeamAgent { id: "dev".into(), name: "Dev".into(), model_label: "m".into(), role: "r".into() }],
                messages: vec![team_msg("a", "dev", Recipients::Everyone)],
                plan_steps: vec![],
                context_usage: ContextUsage { used_tokens: 50.0, limit_tokens: 100.0, segments: vec![ContextSegment { label: "Brief".into(), tokens: 50.0 }] },
                clock_ms: 0,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("role=\"tablist\""));
    assert!(html.contains("role=\"log\""));
    assert!(html.contains("Pause"));
    assert!(html.contains("50% used"));
}

fn plan_step(title: &str, status: StepStatus, started: Option<u64>) -> PlanStep {
    PlanStep {
        id: title.into(),
        title: title.into(),
        owner_id: None,
        status,
        started_at_ms: started,
        finished_at_ms: None,
        blocked_reason: None,
    }
}

#[test]
fn team_tabs_wrap_left_right_and_jump_home_end() {
    use rv2_kit::blocks::agent_team_session::tab_target;
    assert_eq!(tab_target(0, 3, &Key::ArrowLeft), Some(2));
    assert_eq!(tab_target(2, 3, &Key::ArrowRight), Some(0));
    assert_eq!(tab_target(1, 3, &Key::Home), Some(0));
    assert_eq!(tab_target(1, 3, &Key::End), Some(2));
    assert_eq!(tab_target(1, 3, &Key::Enter), None);
    assert_eq!(tab_target(0, 0, &Key::End), None);
}

#[test]
fn team_message_up_down_stop_at_the_ends() {
    use rv2_kit::blocks::agent_team_session::message_target;
    let ids = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    assert_eq!(message_target(&ids, "a", &Key::ArrowDown), Some("b".into()));
    assert_eq!(message_target(&ids, "c", &Key::ArrowDown), Some("c".into()));
    assert_eq!(message_target(&ids, "a", &Key::ArrowUp), Some("a".into()));
    assert_eq!(message_target(&ids, "b", &Key::ArrowUp), Some("a".into()));
    assert_eq!(message_target(&ids, "z", &Key::ArrowDown), None);
    assert_eq!(message_target(&ids, "b", &Key::Enter), None);
}

#[test]
fn team_step_live_text_changes_per_minute_not_per_tick() {
    use rv2_kit::blocks::agent_team_session::step_live_text;
    let steps = vec![
        plan_step("Plan", StepStatus::Done, Some(0)),
        plan_step("Build", StepStatus::Running, Some(10_000)),
        plan_step("Ship", StepStatus::Pending, None),
    ];
    assert_eq!(
        step_live_text(&steps, 20_000),
        "Step 2 of 3, Build: running under a minute"
    );
    assert_eq!(
        step_live_text(&steps, 125_000),
        step_live_text(&steps, 129_000)
    );
    assert_eq!(
        step_live_text(&steps, 130_000),
        "Step 2 of 3, Build: running 2 min"
    );
    let all_done = vec![
        plan_step("Plan", StepStatus::Done, Some(0)),
        plan_step("Build", StepStatus::Done, Some(10_000)),
    ];
    assert_eq!(step_live_text(&all_done, 500_000), "All 2 steps done");
    assert_eq!(step_live_text(&[], 0), "");
}

#[test]
fn ssr_team_plan_announces_running_step_in_a_status_region() {
    use rv2_kit::blocks::agent_team_session::{AgentTeamSession, ContextUsage};
    fn app() -> Element {
        rsx! {
            AgentTeamSession {
                task_title: "Billing",
                team_name: "Checkout",
                agents: vec![],
                messages: vec![],
                plan_steps: vec![plan_step("Build", StepStatus::Running, Some(0))],
                context_usage: ContextUsage { used_tokens: 0.0, limit_tokens: 100.0, segments: vec![] },
                clock_ms: 0,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("role=\"status\""));
    assert!(html.contains("Step 1 of 1, Build: running under a minute"));
}
