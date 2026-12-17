use crate::kit::Item;
use dioxus::prelude::*;
use rv2_kit::screens::agent_roster::{
    AgentRoster, AppRef, NewAgent, Provider, RecentTask, RosterEntry, RunState,
};

fn roster_entry(id: &str, name: &str, state: RunState) -> RosterEntry {
    RosterEntry {
        id: id.into(),
        display_name: name.into(),
        role_label: "Research".into(),
        identity_hue_token: Some("ok".into()),
        model_name: "Claude Sonnet".into(),
        model_provider: Provider::Anthropic,
        run_state: state,
        current_activity: Some("Reading the Q3 notes".into()),
        last_run_label: Some("12 min ago".into()),
        runs_this_week: 14,
        cost_this_week: Some(8.4),
        daily_run_counts: vec![1, 2, 0, 3, 4, 2, 2],
        owner_name: Some("Dana".into()),
        instruction_text: Some("Summarise new notes.\nKeep claims sourced.\nFlag anything unclear.\nAsk before publishing.".into()),
        skill_names: vec!["Summarise".into(), "Cite sources".into()],
        app_refs: vec![AppRef { id: "docs".into(), entry_name: "Docs".into() }],
        recent_tasks: vec![RecentTask { entry_title: "Q3 notes digest".into(), task_state: "done".into(), occurred_at: 0 }],
    }
}

#[component]
pub fn AgentRosterDemo() -> Element {
    let mut last = use_signal(|| "no callback yet".to_string());
    let mut entries = vec![
        roster_entry("ada", "Ada", RunState::Working),
        roster_entry("lin", "Lin", RunState::Idle),
        roster_entry("sam", "Sam", RunState::Paused),
        roster_entry("iris", "Iris", RunState::Working),
        roster_entry("omar", "Omar", RunState::Idle),
        roster_entry("pia", "Pia", RunState::Idle),
        roster_entry("ren", "Ren", RunState::Paused),
        roster_entry("tomas", "Tomas", RunState::Working),
    ];
    let hues = [
        "ok", "teal", "plum", "slate", "warn", "fault", "accent", "harbor-7",
    ];
    for (entry, hue) in entries.iter_mut().zip(hues) {
        entry.identity_hue_token = Some(hue.to_string());
    }
    let empty: Vec<RosterEntry> = Vec::new();
    let mut unpriced = roster_entry("kai", "Kai", RunState::Idle);
    unpriced.cost_this_week = None;
    let read_only_entries = vec![entries[0].clone(), unpriced];
    rsx! {
        Item { slug: "agent-roster", name: "AgentRoster",
            div { style: "height: 720px; overflow: auto;",
                AgentRoster {
                    roster_entries: entries,
                    initial_open_id: Some("ada".to_string()),
                    on_pause: move |(entry, paused): (RosterEntry, bool)| {
                        last.set(format!("pause {} {}", entry.id, paused));
                    },
                    on_message: move |entry: RosterEntry| last.set(format!("message {}", entry.id)),
                    on_create: move |agent: NewAgent| last.set(format!("create {}", agent.name)),
                    on_navigate: move |target: String| last.set(format!("navigate {target}")),
                }
            }
            div { class: "gl-out", "data-out": "agent-roster", "{last()}" }
            p { "Read only: no New agent and no detail panel. Kai's cost is unknown and shows —." }
            AgentRoster {
                roster_entries: read_only_entries,
                read_only: true,
                on_open: move |entry: RosterEntry| last.set(format!("open {} (read only)", entry.id)),
            }
        }
        Item { slug: "agent-roster-empty", name: "AgentRoster (empty)",
            div { style: "height: 640px; overflow: auto;",
                AgentRoster { roster_entries: empty, is_empty: true }
            }
        }
        Item { slug: "agent-roster-loading", name: "AgentRoster (loading)",
            div { style: "height: 640px; overflow: auto;",
                AgentRoster { roster_entries: Vec::new(), is_loading: true }
            }
        }
    }
}
