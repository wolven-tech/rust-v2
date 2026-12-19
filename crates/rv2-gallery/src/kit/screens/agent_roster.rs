use crate::kit::Item;
use dioxus::prelude::*;
use rv2_kit::screens::agent_roster::{
    AgentRoster, AppRef, NewAgent, Provider, RecentTask, RosterEntry, RosterView, RunState,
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

/// Lucide-style icons as element lists: each element is a tag and its attributes, so a
/// host can keep circles, rects and lines, not only path data.
type IconElements = &'static [(&'static str, &'static [(&'static str, &'static str)])];

const ROLE_ICONS: &[(&str, IconElements)] = &[
    (
        "ada",
        &[
            ("circle", &[("cx", "11"), ("cy", "11"), ("r", "8")]),
            ("path", &[("d", "m21 21-4.3-4.3")]),
        ],
    ),
    (
        "lin",
        &[
            (
                "rect",
                &[
                    ("x", "3"),
                    ("y", "4"),
                    ("width", "18"),
                    ("height", "16"),
                    ("rx", "2"),
                ],
            ),
            (
                "line",
                &[("x1", "3"), ("y1", "10"), ("x2", "21"), ("y2", "10")],
            ),
        ],
    ),
    (
        "sam",
        &[
            ("path", &[("d", "M12 20h9")]),
            (
                "path",
                &[("d", "M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z")],
            ),
        ],
    ),
];

fn attribute(attributes: &[(&str, &'static str)], name: &str) -> &'static str {
    attributes
        .iter()
        .find(|(key, _)| *key == name)
        .map_or("", |(_, value)| *value)
}

fn role_icon(id: String) -> Element {
    let Some((_, elements)) = ROLE_ICONS.iter().find(|(key, _)| *key == id) else {
        return rsx! {};
    };
    rsx! {
        svg {
            view_box: "0 0 24 24",
            width: "16",
            height: "16",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            for (index, (tag, attrs)) in elements.iter().enumerate() {
                match *tag {
                    "circle" => rsx! { circle { key: "{index}", cx: attribute(attrs, "cx"), cy: attribute(attrs, "cy"), r: attribute(attrs, "r") } },
                    "rect" => rsx! { rect { key: "{index}", x: attribute(attrs, "x"), y: attribute(attrs, "y"), width: attribute(attrs, "width"), height: attribute(attrs, "height"), rx: attribute(attrs, "rx") } },
                    "line" => rsx! { line { key: "{index}", x1: attribute(attrs, "x1"), y1: attribute(attrs, "y1"), x2: attribute(attrs, "x2"), y2: attribute(attrs, "y2") } },
                    _ => rsx! { path { key: "{index}", d: attribute(attrs, "d") } },
                }
            }
        }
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
    let compact_entries = vec![entries[0].clone(), entries[1].clone(), entries[2].clone()];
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
            p { "Compact and bare, as a host with its own heading mounts it: one row per agent, a badge only when not idle, and each mark drawn by the host from an element list." }
            AgentRoster {
                roster_entries: compact_entries,
                initial_view: RosterView::Compact,
                read_only: true,
                bare: true,
                mark_icon: Callback::new(role_icon),
                on_open: move |entry: RosterEntry| last.set(format!("open {} (compact)", entry.id)),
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
