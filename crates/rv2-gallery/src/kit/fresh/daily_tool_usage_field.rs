use std::collections::BTreeMap;

use dioxus::prelude::*;
use rv2_kit::components::daily_tool_usage_field::{DailyToolUsageField, DayUsage, ToolUsage};

const DAY_LABELS: [&str; 14] = [
    "Nov 20", "Nov 21", "Nov 22", "Nov 23", "Nov 24", "Nov 25", "Nov 26", "Nov 27", "Nov 28",
    "Nov 29", "Nov 30", "Dec 1", "Dec 2", "Dec 3",
];

fn sample_tools() -> Vec<ToolUsage> {
    vec![
        ToolUsage {
            id: "run".into(),
            name: "Code runner".into(),
            color: None,
        },
        ToolUsage {
            id: "docs".into(),
            name: "Doc search".into(),
            color: None,
        },
        ToolUsage {
            id: "fetch".into(),
            name: "Web fetch".into(),
            color: None,
        },
        ToolUsage {
            id: "cal".into(),
            name: "Calendar read".into(),
            color: Some("var(--kit-series-3)".into()),
        },
        ToolUsage {
            id: "tests".into(),
            name: "Test sweep".into(),
            color: None,
        },
        ToolUsage {
            id: "sum".into(),
            name: "Summariser".into(),
            color: None,
        },
    ]
}

/// Fourteen days of made-up counts. Each tool has its own rhythm, and one of them barely runs.
fn sample_days() -> Vec<DayUsage> {
    let tools = sample_tools();
    DAY_LABELS
        .iter()
        .enumerate()
        .map(|(d, label)| {
            let counts: BTreeMap<String, u64> = tools
                .iter()
                .enumerate()
                .map(|(t, tool)| {
                    let base = ((d * 7 + t * 13) % 23) as u64;
                    let calls = if tool.id == "cal" {
                        u64::from(d % 5 == 0)
                    } else {
                        base * (t as u64 + 1)
                    };
                    (tool.id.clone(), calls)
                })
                .collect();
            DayUsage {
                label: (*label).to_string(),
                counts,
            }
        })
        .collect()
}

fn log_burst(days: &mut [DayUsage]) {
    if let Some(today) = days.last_mut() {
        for (id, calls) in [("run", 18_u64), ("docs", 9), ("sum", 4)] {
            *today.counts.entry(id.to_string()).or_insert(0) += calls;
        }
    }
}

#[component]
pub fn DailyToolUsageFieldDemo() -> Element {
    let mut days = use_signal(sample_days);
    let mut note = use_signal(String::new);
    let tools = sample_tools();
    let current_days = days();
    let last_note = note();

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 12px; max-width: 720px;",
            DailyToolUsageField {
                tools: tools,
                days: current_days,
                title: "Agent tool use",
                unit: "calls",
                on_action: EventHandler::new(move |_: ()| note.set("Opened the usage details".to_string())),
                action_label: "Details",
            }
            div { style: "display: flex; gap: 8px; align-items: center;",
                button {
                    r#type: "button",
                    onclick: move |_| days.with_mut(|list| log_burst(list)),
                    "Log a burst of calls"
                }
                span { role: "status", "{last_note}" }
            }
        }
    }
}
