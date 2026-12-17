use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn AgentContextMapDemo() -> Element {
    use rv2_kit::components::agent_context_map::{
        AgentContextMap, AgentNode, ItemKind, Memory, SourceArtifact, Tool,
    };
    let mut last = use_signal(String::new);
    let memory = |id: &str, text: &str, outdated: bool, source: (&str, &str)| Memory {
        memory_id: id.into(),
        memory_text: text.into(),
        memory_kind: Some("Preference".into()),
        memory_source_line: Some("Learned from you".into()),
        source_artifact: SourceArtifact {
            artifact_name: source.0.into(),
            artifact_kind: Some(source.1.into()),
            artifact_mark: None,
            artifact_link: None,
        },
        learned_via_tool_id: None,
        replaces_memory_id: None,
        is_outdated: outdated,
        related_memory_ids: vec![],
        learned_at: Some(NOW_MS as f64),
        use_count: 3,
        is_disabled: false,
    };
    let tool = |id: &str, name: &str| Tool {
        tool_id: id.into(),
        tool_mark: None,
        tool_name: name.into(),
        access_level: "Read".into(),
        scope_text: "Workspace".into(),
        last_activity_text: "2 min ago".into(),
        last_used_at: Some(NOW_MS as f64),
        call_count: 7,
        is_disabled: false,
    };
    rsx! {
        Item { slug: "agent-context-map", name: "AgentContextMap",
            AgentContextMap {
                agent_node: AgentNode { agent_id: "writer".into(), agent_name: "Writer".into(), agent_subtitle: "Drafts copy".into(), agent_mark: None },
                memory_items: vec![
                    memory("m1", "Prefers short sentences", false, ("Chat, Mar 3", "Chat")),
                    memory("m2", "Old pricing tier", true, ("Pricing sheet", "Sheet")),
                    {
                        let mut replacing = memory("m3", "Pricing tier: Team", false, ("Pricing sheet", "Sheet"));
                        replacing.replaces_memory_id = Some("m2".into());
                        replacing
                    },
                    memory("m4", "Signs off as Maya", false, ("Style guide", "Doc")),
                ],
                tool_items: vec![
                    tool("t1", "Docs search"),
                    tool("t2", "Calendar"),
                    tool("t3", "Mail"),
                    tool("t4", "CRM"),
                    tool("t5", "Sheets"),
                ],
                active_tool_ids: vec!["t1".to_string()],
                recalled_memory_ids: vec!["m1".to_string()],
                available_tools: vec![tool("t6", "Drive")],
                heading_text: "Writer context",
                clock_ms: Some(gallery_now() as f64),
                on_switch_change: move |(k, id, on): (ItemKind, String, bool)| last.set(format!("switch {k:?} {id} {on}")),
                on_forget: move |m: Memory| last.set(format!("forget {}", m.memory_id)),
                on_add_tool: move |t: Tool| last.set(format!("add tool {}", t.tool_id)),
                on_select_memory: move |m: Option<Memory>| last.set(format!("select {}", m.map(|x| x.memory_id).unwrap_or("none".into()))),
            }
            div { class: "gl-out", "data-out": "agent-context-map", "{last()}" }
        }
    }
}
