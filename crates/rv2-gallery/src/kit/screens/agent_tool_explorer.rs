use crate::kit::screens::call;
use crate::kit::{Item, gallery_now};
use dioxus::prelude::*;
use rv2_kit::screens::agent_tool_explorer::{
    Access, AgentInfo, AgentToolExplorer, CallRecord, CallState, ChartLayout, Param, TimeRange,
    ToolInfo,
};

fn tool_from(id: &str, name: &str, access: Access, source: &str) -> ToolInfo {
    ToolInfo {
        id: id.into(),
        entry_name: name.into(),
        function_name: format!("{id}_call"),
        source_label: source.into(),
        entry_description: format!("Lets the agent use {name}."),
        access_mode: access,
        parameter_list: vec![Param {
            entry_name: "query".into(),
            type_name: "string".into(),
            is_required: true,
        }],
    }
}

#[component]
pub fn AgentToolExplorerDemo() -> Element {
    let now = gallery_now();
    let mut tools = use_signal(|| {
        vec![
            tool_from("docs", "Docs", Access::Auto, "Built-in"),
            tool_from("mail", "Mail", Access::Ask, "Connected"),
            tool_from("crm", "CRM", Access::Off, "Connected"),
            tool_from("calendar", "Calendar", Access::Auto, "Built-in"),
            tool_from("sheets", "Sheets", Access::Auto, "Own"),
            tool_from("web", "Web search", Access::Ask, "Built-in"),
            tool_from("files", "Files", Access::Auto, "Built-in"),
        ]
    });
    let mut calls = use_signal(|| {
        vec![
            call("c1", "docs", CallState::Running, now - 4_000, None),
            call("c2", "mail", CallState::Waiting, now - 20_000, None),
            call("c3", "web", CallState::Failed, now - 90_000, Some(1200)),
            call("c4", "docs", CallState::Done, now - 200_000, Some(480)),
            call("c5", "crm", CallState::Rejected, now - 300_000, None),
            call("c6", "calendar", CallState::Done, now - 540_000, Some(350)),
            call("c7", "sheets", CallState::Done, now - 840_000, Some(910)),
            call("c8", "files", CallState::Done, now - 1_500_000, Some(260)),
            call("c9", "docs", CallState::Done, now - 2_400_000, Some(610)),
        ]
    });
    let mut last = use_signal(|| "no callback yet".to_string());
    let mut last_compact = use_signal(|| "no callback yet".to_string());
    let mut last_canvas = use_signal(|| "no callback yet".to_string());
    let agent = || AgentInfo {
        id: "ada".into(),
        entry_name: "Ada".into(),
        task_name: "Support summary".into(),
        model_name: "Claude Sonnet".into(),
        is_paused: false,
    };
    rsx! {
        Item { slug: "agent-tool-explorer", name: "AgentToolExplorer",
            div { style: "height: 760px; overflow: auto;",
                AgentToolExplorer {
                    agent_info: Some(agent()),
                    tool_list: tools(),
                    call_log: calls(),
                    now_at: now,
                    is_live: true,
                    time_range: TimeRange::SevenDays,
                    on_select: move |id: Option<String>| last.set(format!("select {}", id.unwrap_or_else(|| "agent".into()))),
                    on_pause: move |paused: bool| last.set(format!("pause {paused}")),
                    on_add_tool: move |_: ()| last.set("connect tool".to_string()),
                    on_resolve: move |(call, approve): (CallRecord, bool)| {
                        last.set(format!("{} {}", if approve { "approve" } else { "reject" }, call.id));
                        calls.with_mut(|list| {
                            if let Some(c) = list.iter_mut().find(|c| c.id == call.id) {
                                c.call_state = if approve { CallState::Done } else { CallState::Rejected };
                            }
                        });
                    },
                    on_access_change: move |(tool_id, access): (String, Access)| {
                        last.set(format!("access {tool_id} {}", access.key()));
                    },
                    on_disconnect: move |tool_id: String| {
                        last.set(format!("disconnect {tool_id}"));
                        tools.with_mut(|list| list.retain(|t| t.id != tool_id));
                    },
                }
            }
            div { class: "gl-out", "data-out": "agent-tool-explorer", "{last()}" }
        }
        Item { slug: "agent-tool-explorer-compact", name: "AgentToolExplorer (compact)",
            div { style: "height: 760px; overflow: auto;",
                AgentToolExplorer {
                    agent_info: Some(agent()),
                    tool_list: tools(),
                    call_log: calls(),
                    now_at: now,
                    is_live: true,
                    chart_layout: ChartLayout::Compact,
                    on_select: move |id: Option<String>| last_compact.set(format!("select {}", id.unwrap_or_else(|| "agent".into()))),
                    on_pause: move |paused: bool| last_compact.set(format!("pause {paused}")),
                    on_access_change: move |(tool_id, access): (String, Access)| {
                        last_compact.set(format!("access {tool_id} {}", access.key()));
                    },
                }
            }
            div { class: "gl-out", "data-out": "agent-tool-explorer-compact", "{last_compact()}" }
        }
        Item { slug: "agent-tool-explorer-canvas", name: "AgentToolExplorer (canvas)",
            div { style: "height: 760px; overflow: auto;",
                AgentToolExplorer {
                    agent_info: Some(agent()),
                    tool_list: tools(),
                    call_log: calls(),
                    now_at: now,
                    is_live: true,
                    chart_layout: ChartLayout::Canvas,
                    on_select: move |id: Option<String>| last_canvas.set(format!("select {}", id.unwrap_or_else(|| "agent".into()))),
                    on_pause: move |paused: bool| last_canvas.set(format!("pause {paused}")),
                    on_access_change: move |(tool_id, access): (String, Access)| {
                        last_canvas.set(format!("access {tool_id} {}", access.key()));
                    },
                }
            }
            div { class: "gl-out", "data-out": "agent-tool-explorer-canvas", "{last_canvas()}" }
        }
        Item { slug: "agent-tool-explorer-empty", name: "AgentToolExplorer (empty)",
            div { style: "height: 760px; overflow: auto;",
                AgentToolExplorer {
                    agent_info: Some(agent()),
                    now_at: now,
                    is_empty: true,
                    on_add_tool: move |_: ()| last.set("connect tool".to_string()),
                }
            }
        }
        Item { slug: "agent-tool-explorer-loading", name: "AgentToolExplorer (loading)",
            div { style: "height: 760px; overflow: auto;",
                AgentToolExplorer { is_loading: true, now_at: now }
            }
        }
    }
}
