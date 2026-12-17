use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn AgentToolReachMapDemo() -> Element {
    use rv2_kit::components::agent_tool_reach_map::{
        AccessTool, AgentState, AgentToolReachMap, CallState, Grant, MapAgent, ReplayInput,
        ToolCall,
    };
    let mut last = use_signal(String::new);
    let mut selected = use_signal(|| Some("a3".to_string()));
    let call = |id: &str, state: CallState| ToolCall {
        call_id: id.into(),
        call_state: state,
        call_input: "{\"q\":\"pricing\"}".into(),
        call_output: Some("3 results".into()),
        call_error: None,
        called_at: 1.0,
        duration: Some(0.4),
        is_replay: false,
    };
    let agents = vec![
        MapAgent {
            agent_id: "a1".into(),
            agent_name: "Research".into(),
            model_name: Some("model A".into()),
            agent_mark: None,
            agent_state: AgentState::Running,
            agent_task: Some("Collect pricing".into()),
            granted_tools: vec![
                Grant {
                    tool_id: "search".into(),
                    call_list: vec![
                        call("c1", CallState::Done),
                        call("c2", CallState::Failed),
                        call("c3", CallState::Running),
                    ],
                },
                Grant {
                    tool_id: "mail".into(),
                    call_list: vec![],
                },
            ],
        },
        MapAgent {
            agent_id: "a2".into(),
            agent_name: "Writer".into(),
            model_name: None,
            agent_mark: None,
            agent_state: AgentState::Queued,
            agent_task: None,
            granted_tools: vec![],
        },
        MapAgent {
            agent_id: "a3".into(),
            agent_name: "Reviewer".into(),
            model_name: Some("model B".into()),
            agent_mark: None,
            agent_state: AgentState::Waiting,
            agent_task: Some("Check citations".into()),
            granted_tools: vec![
                Grant {
                    tool_id: "search".into(),
                    call_list: vec![call("c3", CallState::Done), call("c4", CallState::Failed)],
                },
                Grant {
                    tool_id: "mail".into(),
                    call_list: vec![call("c6", CallState::Done)],
                },
                Grant {
                    tool_id: "docs".into(),
                    call_list: vec![call("c5", CallState::Running)],
                },
                Grant {
                    tool_id: "crm".into(),
                    call_list: vec![call("c7", CallState::Done), call("c8", CallState::Done)],
                },
                Grant {
                    tool_id: "calendar".into(),
                    call_list: vec![call("c9", CallState::Done)],
                },
                Grant {
                    tool_id: "sheets".into(),
                    call_list: vec![],
                },
            ],
        },
    ];
    let tool = |id: &str, name: &str, summary: Option<&str>| AccessTool {
        tool_id: id.into(),
        tool_name: name.into(),
        tool_mark: None,
        tool_summary: summary.map(str::to_string),
    };
    let catalog = vec![
        tool("search", "Web search", Some("Public web")),
        tool("mail", "Mail", None),
        tool("docs", "Docs", Some("Team drive")),
        tool("crm", "CRM", None),
        tool("calendar", "Calendar", None),
        tool("sheets", "Sheets", None),
        tool("drive", "Drive", Some("Team drive")),
        tool("tickets", "Tickets", None),
        tool("billing", "Billing", None),
    ];
    rsx! {
        Item { slug: "agent-tool-reach-map", name: "AgentToolReachMap",
            AgentToolReachMap {
                agent_list: agents,
                tool_catalog: catalog,
                selected_agent_id: selected(),
                on_agent_pick: move |id: String| {
                    last.set(format!("pick {id}"));
                    selected.set(Some(id));
                },
                on_replay: move |(c, _, t, a): (ToolCall, ReplayInput, AccessTool, MapAgent)| {
                    last.set(format!("replay {} {} {}", c.call_id, t.tool_id, a.agent_id));
                },
                board_title: "Tool access",
            }
            div { class: "gl-out", "data-out": "agent-tool-reach-map", "{last()}" }
        }
    }
}
