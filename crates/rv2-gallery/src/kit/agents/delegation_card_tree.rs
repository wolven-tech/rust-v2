use crate::kit::{Item, gallery_now};
use dioxus::prelude::*;

/// One demo card: a state, a model, an activity line, context used out of a
/// 200k window, tool marks and the last hand-off received.
#[expect(clippy::too_many_arguments)]
fn tree_card(
    id: &str,
    name: &str,
    state: rv2_kit::agents::delegation_card_tree::AgentState,
    model: &str,
    doing: &str,
    used_tokens: u64,
    tools: &[(&str, &str)],
    received: Option<(&str, &str)>,
    started_minutes_ago: u64,
    sub_agents: Vec<rv2_kit::agents::delegation_card_tree::Agent>,
) -> rv2_kit::agents::delegation_card_tree::Agent {
    use rv2_kit::agents::delegation_card_tree::{Agent, LastTransfer, ToolName};
    let now = gallery_now();
    Agent {
        id: id.into(),
        name: name.into(),
        state,
        doing_text: Some(doing.into()),
        load_ratio: None,
        load_capacity_tokens: Some(200_000),
        load_used_tokens: Some(used_tokens),
        model_label: Some(model.into()),
        model_mark: None,
        tool_names: tools
            .iter()
            .map(|(mark, tool)| ToolName {
                mark: Some((*mark).into()),
                name: (*tool).into(),
            })
            .collect(),
        last_transfer: received.map(|(from, text)| LastTransfer {
            from_name: from.into(),
            text: text.into(),
        }),
        assignment: Some(doing.into()),
        started_at: Some(now.saturating_sub(started_minutes_ago * 60_000)),
        ended_at: None,
        spend: Some(used_tokens as f64 * 0.000_008),
        tokens: Some(used_tokens),
        identity_mark: None,
        sub_agents,
    }
}

#[component]
pub fn DelegationCardTreeDemo() -> Element {
    use rv2_kit::agents::delegation_card_tree::{
        AgentState, CommandAction, DelegationCardTree, Transfer, Workspace,
    };
    let mut last = use_signal(String::new);
    let mut workspace = use_signal(|| Some("main".to_string()));
    let summariser = tree_card(
        "a4",
        "Summariser",
        AgentState::Paused,
        "Fast",
        "Paused until the research lands",
        24_000,
        &[("RD", "Read"), ("DF", "Diff")],
        Some(("Planner", "Changelog batch 2")),
        22,
        vec![],
    );
    let researcher = tree_card(
        "a3",
        "Researcher",
        AgentState::Done,
        "Large",
        "Read 14 changelog entries",
        56_000,
        &[("WB", "Web"), ("SE", "Search"), ("RD", "Read")],
        Some(("Planner", "Find breaking changes since 2.4")),
        19,
        vec![],
    );
    let planner = tree_card(
        "a2",
        "Planner",
        AgentState::Active,
        "Large",
        "Drafting the order of the release steps",
        82_000,
        &[("SE", "Search"), ("DC", "Docs")],
        Some(("Orchestrator", "Release brief v3")),
        17,
        vec![researcher, summariser],
    );
    let test_runner = tree_card(
        "a6",
        "Test runner",
        AgentState::Failed,
        "Fast",
        "Two empty-cart cases failed twice",
        194_000,
        &[("SH", "Shell"), ("TS", "Test")],
        Some(("Coder", "Run the cart suite")),
        12,
        vec![],
    );
    let coder = tree_card(
        "a5",
        "Coder",
        AgentState::Waiting,
        "Large",
        "Needs your approval to run the migration",
        166_000,
        &[
            ("SH", "Shell"),
            ("GT", "Git"),
            ("ED", "Edit"),
            ("TS", "Test"),
            ("DF", "Diff"),
        ],
        Some(("Orchestrator", "Guard empty carts")),
        14,
        vec![test_runner],
    );
    let reviewer = tree_card(
        "a7",
        "Reviewer",
        AgentState::Idle,
        "Fast",
        "Waiting for the diff",
        12_000,
        &[("DF", "Diff"), ("DC", "Docs")],
        Some(("Coder", "Diff ready for review")),
        9,
        vec![],
    );
    let top = tree_card(
        "a1",
        "Orchestrator",
        AgentState::Active,
        "Large",
        "Splitting checkout work across three agents",
        124_000,
        &[
            ("PL", "Plan"),
            ("RT", "Route"),
            ("NT", "Notes"),
            ("SE", "Search"),
            ("GT", "Git"),
        ],
        None,
        31,
        vec![planner, coder, reviewer],
    );
    let transfers = vec![Transfer {
        id: "t1".into(),
        source_id: "a1".into(),
        target_id: "a5".into(),
        note: Some("Guard empty carts".into()),
    }];
    let workspaces = vec![
        Workspace {
            id: "main".into(),
            name: "main".into(),
            active_count: Some(3),
            attention_count: Some(1),
        },
        Workspace {
            id: "docs".into(),
            name: "docs".into(),
            active_count: Some(0),
            attention_count: None,
        },
    ];
    rsx! {
        Item { slug: "delegation-card-tree", name: "DelegationCardTree",
            DelegationCardTree {
                top_agent: top,
                transfers,
                workspaces,
                active_workspace: workspace(),
                on_workspace_change: move |w: String| {
                    last.set(format!("workspace {w}"));
                    workspace.set(Some(w));
                },
                on_open: move |a: rv2_kit::agents::delegation_card_tree::Agent| last.set(format!("open {}", a.name)),
                on_command: move |(a, c, _): (rv2_kit::agents::delegation_card_tree::Agent, CommandAction, Option<String>)| last.set(format!("{c:?} {}", a.name)),
                clock_ms: Some(gallery_now()),
            }
            div { class: "gl-out", "data-out": "delegation-card-tree", "{last()}" }
        }
    }
}
