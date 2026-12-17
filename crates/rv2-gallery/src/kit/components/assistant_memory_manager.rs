use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn AssistantMemoryManagerDemo() -> Element {
    use rv2_kit::components::assistant_memory_manager::{
        AssistantMemoryManager, FooterAction, Memory,
    };
    let mut last = use_signal(String::new);
    let mem = |id: &str, text: &str, group: &str, source: &str, date: &str, paused: bool| Memory {
        memory_id: id.into(),
        memory_text: text.into(),
        memory_group: group.into(),
        source_label: Some(source.into()),
        date_label: Some(date.into()),
        is_paused: paused,
    };
    let items = vec![
        mem(
            "m1",
            "Prefers metric units in reports",
            "Preferences",
            "Chat",
            "Mar 3",
            false,
        ),
        mem(
            "m2",
            "Works in Berlin time, CET",
            "Preferences",
            "Settings",
            "Feb 27",
            false,
        ),
        mem(
            "m3",
            "Writes status updates on Fridays",
            "Preferences",
            "Chat",
            "Feb 19",
            true,
        ),
        mem(
            "m4",
            "Project Atlas launches 14 June",
            "Projects",
            "Chat",
            "Mar 12",
            false,
        ),
        mem(
            "m5",
            "Budget cap for Atlas is 40k EUR",
            "Projects",
            "Imported",
            "Mar 12",
            false,
        ),
        mem(
            "m6",
            "Dana reports to Priya Raman",
            "People",
            "Chat",
            "Apr 2",
            false,
        ),
    ];
    rsx! {
        Item { slug: "assistant-memory-manager", name: "AssistantMemoryManager",
            AssistantMemoryManager {
                memory_items: items,
                group_order: vec!["Preferences".to_string(), "Projects".to_string(), "People".to_string()],
                list_max_height: 460.0,
                on_forget: move |id: String| last.set(format!("forget {id}")),
                on_restore: move |m: Memory| last.set(format!("restore {}", m.memory_id)),
                on_pause_change: move |(id, p): (String, bool)| last.set(format!("pause {id} {p}")),
                on_text_edit: move |(id, t): (String, String)| last.set(format!("edit {id} {t}")),
                on_add: move |m: Memory| last.set(format!("add {}", m.memory_text)),
                on_use_change: move |v: bool| last.set(format!("use {v}")),
                footer_action: Some(FooterAction { action_label: "Manage all".into(), on_action: EventHandler::new(move |_| last.set("manage all".into())) }),
            }
            div { class: "gl-out", "data-out": "assistant-memory-manager", "{last()}" }
        }
    }
}
