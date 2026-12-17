use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn SessionPackingPlannerDemo() -> Element {
    use rv2_kit::components::session_packing_planner::{
        PackMode, ScheduledTask, SessionPackingPlanner, Slot,
    };
    let mut last = use_signal(String::new);
    let task = |id: &str, title: &str, agent: &str, share: f64, slot: Option<Slot>| ScheduledTask {
        task_id: id.into(),
        task_title: title.into(),
        usage_share: share,
        agent_name: Some(agent.into()),
        task_detail: None,
        agent_logo: None,
        pinned_slot: slot,
    };
    rsx! {
        Item { slug: "session-packing-planner", name: "SessionPackingPlanner",
            SessionPackingPlanner {
                task_queue: vec![
                    task("t1", "Model migration", "Planner", 0.9, None),
                    task("t2", "Weekly report", "Writer", 0.9, None),
                    task("t3", "Re-embed archive", "Indexer", 1.9, None),
                    task("t4", "Code review", "Reviewer", 0.9, None),
                    task("t5", "Invoice audit", "Auditor", 0.9, None),
                    task("t6", "Weekly digest", "Writer", 0.9, None),
                    task("t7", "Data sync", "Exporter", 0.9, None),
                    task("t8", "Full reindex", "Indexer", 1.8, None),
                    task("t9", "Quarterly audit", "Auditor", 1.4, None),
                    task("t10", "Archive restore", "Indexer", 1.6, None),
                    task("t11", "Data export", "Exporter", 0.9, Some(Slot { day_index: 3, session_index: 0 })),
                ],
                day_headers: vec!["Mon".to_string(), "Tue".to_string(), "Wed".to_string(), "Thu".to_string()],
                row_headers: vec!["07:00".to_string(), "12:00".to_string(), "17:00".to_string()],
                current_slot: Some(Slot { day_index: 0, session_index: 1 }),
                now_fraction: 0.35,
                smallest_fragment: 0.2,
                initial_mode: PackMode::Auto,
                auto_delay: 0,
                note: "Auto slotting has finished.",
                title: "Session plan",
                on_plan_settled: move |p: Vec<rv2_kit::components::session_packing_planner::PlacedPart>| last.set(format!("settled {} parts", p.len())),
                on_drop: move |(id, _): (String, Vec<rv2_kit::components::session_packing_planner::PlacedPart>)| last.set(format!("drop {id}")),
            }
            div { class: "gl-out", "data-out": "session-packing-planner", "{last()}" }
        }
    }
}
