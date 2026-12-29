use crate::kit::screens::DAY;
use crate::kit::{Item, NOW_MS};
use dioxus::prelude::*;
use rv2_kit::screens::agent_memory_manager::{
    AgentMemoryManager, MemoryRecord, SourceInfo, SourceKind, UsageEntry,
};

fn demo_memory(
    id: &str,
    text: &str,
    project: Option<&str>,
    pending: bool,
    now: u64,
) -> MemoryRecord {
    MemoryRecord {
        id: id.into(),
        text: text.into(),
        project_id: project.map(str::to_string),
        source_info: SourceInfo {
            source_kind: SourceKind::Conversation,
            occurred_at: now - DAY,
            quote_text: None,
            question_text: None,
            file_name: None,
        },
        use_count: 3,
        last_used_at: Some(now - 2 * DAY),
        usage_log: vec![],
        is_pending_review: pending,
    }
}

#[component]
pub fn AgentMemoryManagerDemo() -> Element {
    let now = NOW_MS;
    let mut recalled = demo_memory("m1", "Prefers short weekly summaries", None, false, now);
    recalled.source_info.quote_text = Some("Keep it short, weekly.".into());
    recalled.use_count = 5;
    recalled.last_used_at = Some(now - 3_600_000);
    recalled.usage_log = vec![UsageEntry {
        task_name: "Weekly digest".into(),
        how: "summary length".into(),
        occurred_at: now - 3_600_000,
    }];
    let mut from_file = demo_memory("m2", "Launch date is 14 March", Some("Launch"), false, now);
    from_file.source_info.source_kind = SourceKind::File;
    from_file.source_info.occurred_at = now - 2 * DAY;
    from_file.source_info.file_name = Some("plan.md".into());
    from_file.use_count = 2;
    let mut pending = demo_memory("m3", "Hiring freeze until Q2", Some("Hiring"), true, now);
    pending.source_info.source_kind = SourceKind::Decision;
    pending.source_info.question_text = Some("Pause hiring?".into());
    pending.use_count = 0;
    pending.last_used_at = None;
    let mut memories = vec![recalled, from_file, pending];
    memories.extend([
        demo_memory("m4", "Works in Lisbon time", None, false, now),
        demo_memory("m5", "Signs off as Dee", None, false, now),
        demo_memory("m6", "Dislikes passive voice", None, false, now),
        demo_memory("m7", "Reviews drafts on Mondays", None, false, now),
        demo_memory(
            "m8",
            "Pricing freezes before launch",
            Some("Launch"),
            false,
            now,
        ),
        demo_memory("m9", "Beta list has 40 teams", Some("Launch"), false, now),
        demo_memory(
            "m10",
            "Two open engineering roles",
            Some("Hiring"),
            false,
            now,
        ),
        demo_memory(
            "m11",
            "Competitor X raised prices in May",
            Some("Research"),
            false,
            now,
        ),
        demo_memory(
            "m12",
            "Use the 2025 survey results",
            Some("Research"),
            true,
            now,
        ),
        demo_memory(
            "m13",
            "Panel interviews run 45 minutes",
            Some("Hiring"),
            false,
            now,
        ),
    ]);
    let mut memory_list = use_signal(move || memories.clone());
    let mut last = use_signal(|| "no callback yet".to_string());
    rsx! {
        Item { slug: "agent-memory-manager", name: "AgentMemoryManager",
            button {
                r#type: "button",
                class: "gl-btn",
                "data-out": "agent-memory-manager-recall",
                onclick: move |_| {
                    memory_list.with_mut(|list| {
                        if let Some(m) = list.iter_mut().find(|m| m.id == "m1") {
                            m.use_count += 1;
                            m.last_used_at = Some(now);
                        }
                    });
                },
                "Simulate a recall of m1"
            }
            div { style: "height: 720px; overflow: auto;",
                AgentMemoryManager {
                    memory_list: memory_list(),
                    project_names: vec!["Launch".to_string(), "Hiring".to_string(), "Research".to_string()],
                    initial_memory_id: Some("m1".to_string()),
                    clock_ms: Some(now),
                    on_select: move |id: String| last.set(format!("select {id}")),
                    on_create: move |created: MemoryRecord| {
                        last.set(format!("create {}", created.text));
                        memory_list.with_mut(|list| list.insert(0, created));
                    },
                    on_change: move |changed: MemoryRecord| last.set(format!("change {} {:?}", changed.id, changed.project_id)),
                    on_forget: move |id: String| last.set(format!("forget {id}")),
                    on_restore: move |(memory, index): (MemoryRecord, usize)| last.set(format!("restore {} at {index}", memory.id)),
                    on_keep: move |id: String| last.set(format!("keep {id}")),
                    on_open_source: move |memory: MemoryRecord| last.set(format!("open source {}", memory.id)),
                }
            }
            div { class: "gl-out", "data-out": "agent-memory-manager", "{last()}" }
        }
        Item { slug: "agent-memory-manager-empty", name: "AgentMemoryManager (empty)",
            div { style: "height: 640px; overflow: auto;",
                AgentMemoryManager { is_empty: true, clock_ms: Some(now) }
            }
        }
        Item { slug: "agent-memory-manager-loading", name: "AgentMemoryManager (loading)",
            div { style: "height: 640px; overflow: auto;",
                AgentMemoryManager { is_loading: true, clock_ms: Some(now) }
            }
        }
    }
}
