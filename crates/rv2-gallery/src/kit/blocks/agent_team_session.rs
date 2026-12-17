use crate::kit::blocks::MIN;
use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn TeamItem() -> Element {
    use rv2_kit::blocks::agent_team_session::*;
    let mut spot = use_signal(|| None::<String>);
    let mut paused = use_signal(|| false);
    let mut sent = use_signal(Vec::<TeamMessage>::new);
    let agents = vec![
        TeamAgent {
            id: "pm".into(),
            name: "Priya".into(),
            model_label: "Opus".into(),
            role: "Plans".into(),
        },
        TeamAgent {
            id: "dev".into(),
            name: "Dev".into(),
            model_label: "Sonnet".into(),
            role: "Builds".into(),
        },
        TeamAgent {
            id: "qa".into(),
            name: "Quinn".into(),
            model_label: "Sonnet".into(),
            role: "Tests".into(),
        },
    ];
    let mut messages = vec![
        TeamMessage {
            id: "m1".into(),
            author_id: "pm".into(),
            to: Recipients::Everyone,
            reply_to_id: None,
            at_label: "09:02".into(),
            text:
                "Ship the billing screen behind a flag. Dev takes the form, Quinn the edge cases."
                    .into(),
            tool_calls: vec![],
        },
        TeamMessage {
            id: "m2".into(),
            author_id: "dev".into(),
            to: Recipients::Ids(vec!["pm".into()]),
            reply_to_id: Some("m1".into()),
            at_label: "09:05".into(),
            text: "Form is in. Two validation rules still open.".into(),
            tool_calls: vec![ToolCallCount {
                name: "read_file".into(),
                count: 4,
            }],
        },
        TeamMessage {
            id: "m3".into(),
            author_id: "qa".into(),
            to: Recipients::Ids(vec!["dev".into()]),
            reply_to_id: None,
            at_label: "09:11".into(),
            text: "Empty VAT number passes validation. Please reject it.".into(),
            tool_calls: vec![ToolCallCount {
                name: "run_tests".into(),
                count: 1,
            }],
        },
    ];
    messages.extend(sent());
    let plan = vec![
        PlanStep {
            id: "s1".into(),
            title: "Form layout".into(),
            owner_id: Some("dev".into()),
            status: StepStatus::Done,
            started_at_ms: Some(NOW_MS - 30 * MIN),
            finished_at_ms: Some(NOW_MS - 12 * MIN),
            blocked_reason: None,
        },
        PlanStep {
            id: "s2".into(),
            title: "Validation rules".into(),
            owner_id: Some("dev".into()),
            status: StepStatus::Running,
            started_at_ms: Some(NOW_MS - 12 * MIN),
            finished_at_ms: None,
            blocked_reason: None,
        },
        PlanStep {
            id: "s3".into(),
            title: "Edge-case tests".into(),
            owner_id: Some("qa".into()),
            status: StepStatus::Blocked,
            started_at_ms: None,
            finished_at_ms: None,
            blocked_reason: Some("Waiting on the VAT fixture".into()),
        },
        PlanStep {
            id: "s4".into(),
            title: "Copy review".into(),
            owner_id: Some("pm".into()),
            status: StepStatus::Pending,
            started_at_ms: None,
            finished_at_ms: None,
            blocked_reason: None,
        },
    ];
    let usage = ContextUsage {
        used_tokens: 128_000.0,
        limit_tokens: 200_000.0,
        segments: vec![
            ContextSegment {
                label: "Brief".into(),
                tokens: 12_000.0,
            },
            ContextSegment {
                label: "Files".into(),
                tokens: 96_000.0,
            },
            ContextSegment {
                label: "Chat".into(),
                tokens: 20_000.0,
            },
        ],
    };
    rsx! {
        Item { slug: "agent-team-session", name: "AgentTeamSession",
            AgentTeamSession {
                task_title: "Billing screen behind a flag",
                team_name: "Checkout team",
                agents: agents,
                messages: messages,
                plan_steps: plan,
                context_usage: usage,
                clock_ms: gallery_now(),
                is_paused: paused(),
                on_toggle_pause: move |p: bool| paused.set(p),
                spotlight_agent_id: spot(),
                on_spotlight_change: move |s: Option<String>| spot.set(s),
                on_message_submit: move |s: ComposeSubmit| {
                    sent.with_mut(|list| list.push(TeamMessage { id: format!("sent-{}", list.len()), author_id: "pm".into(), to: if s.to_ids.is_empty() { Recipients::Everyone } else { Recipients::Ids(s.to_ids) }, reply_to_id: s.reply_to_id, at_label: "now".into(), text: s.text, tool_calls: vec![] }));
                },
                stream_height_cap: 360.0,
            }
        }
    }
}
