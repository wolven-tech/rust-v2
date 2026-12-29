use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::blocks::run_tree_inspector::{
    CallKind, CallStatus, RunAgent, RunCall, RunInfo, RunStatus, RunTreeInspector, bar_percent,
    duration_label, error_count, token_label, tree_order,
};

#[test]
fn run_tree_header_counts_agents_and_running_ones() {
    fn app() -> Element {
        let agent = |id: &str, status: RunStatus, parent: Option<&str>| RunAgent {
            id: id.into(),
            name: id.into(),
            model_label: "m".into(),
            status,
            parent_id: parent.map(Into::into),
            cost_usd: 0.1,
            elapsed_secs: 10.0,
            current_step: None,
            faded: false,
        };
        rsx! {
            RunTreeInspector {
                run: RunInfo {
                    id: "r".into(),
                    title: "Run".into(),
                    status: RunStatus::Running,
                    duration_secs: 520.0,
                    cost_usd: 0.31,
                    token_count: 96_000,
                    model_call_count: 4,
                    tool_call_count: 6,
                },
                agents: vec![
                    agent("planner", RunStatus::Running, None),
                    agent("budget", RunStatus::Running, None),
                    agent("writer", RunStatus::Waiting, Some("planner")),
                ],
                calls: vec![RunCall {
                    id: "c".into(),
                    agent_id: "planner".into(),
                    kind: CallKind::Tool,
                    name: "Search".into(),
                    status: CallStatus::Error,
                    duration_secs: 2.0,
                    error_message: None,
                }],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("3 agents · 2 running"));
    assert!(html.contains("96k"));
    assert!(
        html.contains("Waiting"),
        "the writer card shows a waiting status"
    );
    assert!(
        html.contains("kit-rti__status-mark"),
        "call rows carry a status mark"
    );
    assert_eq!(token_label(96_000), "96k");
}

fn run_app() -> Element {
    use rv2_kit::blocks::run_tree_inspector::{
        CallKind, CallStatus, RunAgent, RunCall, RunInfo, RunStatus, RunTreeInspector,
    };
    rsx! {
        RunTreeInspector {
            run: RunInfo {
                id: "r".into(),
                title: "Ship the spring newsletter".into(),
                status: RunStatus::Running,
                duration_secs: 520.0,
                cost_usd: 0.31,
                token_count: 96_000,
                model_call_count: 4,
                tool_call_count: 6,
            },
            agents: vec![RunAgent {
                id: "planner".into(),
                name: "Planner".into(),
                model_label: "Large model".into(),
                status: RunStatus::Running,
                parent_id: None,
                cost_usd: 0.19,
                elapsed_secs: 520.0,
                current_step: None,
                faded: false,
            }],
            calls: vec![RunCall {
                id: "c1".into(),
                agent_id: "planner".into(),
                kind: CallKind::Model,
                name: "Draft the send plan".into(),
                status: CallStatus::Ok,
                duration_secs: 96.0,
                error_message: None,
            }],
        }
    }
}

#[test]
fn run_tree_at_rest_marks_no_call_as_an_error_and_counts_zero_errors() {
    let html = render(run_app);
    assert_eq!(html.matches("data-status=\"error\"").count(), 0);
    assert!(html.contains("Errors"));
    assert!(
        html.contains("kit-rti__more"),
        "each card footer carries its disclosure count"
    );
    assert!(html.contains("kit-rti__foot"));
}

#[test]
fn run_tree_call_names_stay_on_at_most_two_lines_by_clamp_not_by_letter() {
    let css = include_str!("../../assets/run-tree-inspector.css");
    let rule = crate::common::css_rule(css, ".kit-rti__call-name");
    assert!(rule.contains("-webkit-line-clamp: 2"));
    assert!(!rule.contains("break-all") && !rule.contains("anywhere"));
}

fn run_call(id: &str, status: CallStatus, secs: f64) -> RunCall {
    RunCall {
        id: id.into(),
        agent_id: "a".into(),
        kind: CallKind::Tool,
        name: id.into(),
        status,
        duration_secs: secs,
        error_message: None,
    }
}

#[test]
fn run_error_count_matches_error_calls() {
    let calls = vec![
        run_call("x", CallStatus::Error, 1.0),
        run_call("y", CallStatus::Ok, 2.0),
        run_call("z", CallStatus::Error, 3.0),
    ];
    assert_eq!(error_count(&calls), 2);
    assert!((bar_percent(2.0, 4.0) - 50.0).abs() < 1e-9);
    assert_eq!(duration_label(65.0), "1 min 5 s");
}

#[test]
fn run_tree_order_is_depth_first() {
    let agent = |id: &str, parent: Option<&str>| RunAgent {
        id: id.into(),
        name: id.into(),
        model_label: "m".into(),
        status: RunStatus::Completed,
        parent_id: parent.map(Into::into),
        cost_usd: 0.0,
        elapsed_secs: 0.0,
        current_step: None,
        faded: false,
    };
    let agents = vec![
        agent("root", None),
        agent("kid", Some("root")),
        agent("grandkid", Some("kid")),
        agent("other", None),
    ];
    assert_eq!(
        tree_order(&agents),
        vec!["root", "kid", "grandkid", "other"]
    );
}

#[test]
fn ssr_run_tree_is_a_tree_with_error_count() {
    use rv2_kit::blocks::run_tree_inspector::{RunAgent, RunCall, RunInfo, RunTreeInspector};
    fn app() -> Element {
        rsx! {
            RunTreeInspector {
                run: RunInfo { id: "r".into(), title: "Run".into(), status: RunStatus::Error, duration_secs: 1.0, cost_usd: 0.0, token_count: 0, model_call_count: 0, tool_call_count: 1 },
                agents: vec![RunAgent { id: "a".into(), name: "Root".into(), model_label: "m".into(), status: RunStatus::Error, parent_id: None, cost_usd: 0.0, elapsed_secs: 1.0, current_step: None, faded: false }],
                calls: vec![RunCall { id: "c".into(), agent_id: "a".into(), kind: CallKind::Tool, name: "t".into(), status: CallStatus::Error, duration_secs: 1.0, error_message: None }],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("role=\"tree\""));
    assert!(html.contains("role=\"treeitem\""));
    assert!(html.contains("aria-expanded=\"true\""));
}

#[test]
fn run_tree_hover_finds_the_parent_of_the_hovered_card() {
    use rv2_kit::blocks::run_tree_inspector::parent_of_hovered;
    let agent = |id: &str, parent: Option<&str>| RunAgent {
        id: id.into(),
        name: id.into(),
        model_label: "m".into(),
        status: RunStatus::Running,
        parent_id: parent.map(Into::into),
        cost_usd: 0.0,
        elapsed_secs: 1.0,
        current_step: None,
        faded: false,
    };
    let agents = vec![agent("lead", None), agent("ui", Some("lead"))];
    assert_eq!(parent_of_hovered(&agents, Some("ui")), Some("lead".into()));
    assert_eq!(parent_of_hovered(&agents, Some("lead")), None);
    assert_eq!(parent_of_hovered(&agents, None), None);
    assert_eq!(parent_of_hovered(&agents, Some("gone")), None);
}

#[test]
fn ssr_run_tree_nested_cards_announce_their_own_level() {
    use rv2_kit::blocks::run_tree_inspector::{RunAgent, RunInfo, RunTreeInspector};
    fn app() -> Element {
        let agent = |id: &str, parent: Option<&str>| RunAgent {
            id: id.into(),
            name: id.into(),
            model_label: "m".into(),
            status: RunStatus::Error,
            parent_id: parent.map(Into::into),
            cost_usd: 0.0,
            elapsed_secs: 1.0,
            current_step: None,
            faded: false,
        };
        rsx! {
            RunTreeInspector {
                run: RunInfo { id: "r".into(), title: "Run".into(), status: RunStatus::Error, duration_secs: 1.0, cost_usd: 0.0, token_count: 0, model_call_count: 0, tool_call_count: 0 },
                agents: vec![agent("lead", None), agent("ui", Some("lead")), agent("css", Some("ui"))],
                calls: vec![],
            }
        }
    }
    let html = render(app);
    assert_eq!(html.matches("aria-level=\"1\"").count(), 1, "{html}");
    assert_eq!(html.matches("aria-level=\"2\"").count(), 1);
    assert_eq!(html.matches("aria-level=\"3\"").count(), 1);
}

#[test]
fn run_tree_level_stops_at_a_parent_loop() {
    use rv2_kit::blocks::run_tree_inspector::tree_level;
    let agent = |id: &str, parent: Option<&str>| RunAgent {
        id: id.into(),
        name: id.into(),
        model_label: "m".into(),
        status: RunStatus::Running,
        parent_id: parent.map(Into::into),
        cost_usd: 0.0,
        elapsed_secs: 1.0,
        current_step: None,
        faded: false,
    };
    let agents = vec![
        agent("a", None),
        agent("b", Some("a")),
        agent("x", Some("y")),
        agent("y", Some("x")),
    ];
    assert_eq!(tree_level(&agents, "a"), 1);
    assert_eq!(tree_level(&agents, "b"), 2);
    assert!(tree_level(&agents, "x") <= agents.len() + 1);
}
