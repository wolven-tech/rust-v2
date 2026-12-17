use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn WorkspaceTerritoryMapDemo() -> Element {
    use rv2_kit::components::workspace_territory_map::{
        AgentAction, Change, RepoAgent, RepoFile, WorkspaceTerritoryMap,
    };
    let last = use_signal(String::new);
    let change = |agent: &str, added: u32, removed: u32| Change {
        agent_id: agent.into(),
        lines_added: Some(added),
        lines_removed: Some(removed),
    };
    let file = |path: &str, lines: u32, change_log: Vec<Change>| RepoFile {
        file_path: path.into(),
        line_count: lines,
        change_log,
    };
    let files = vec![
        file("api/routes.ts", 120, vec![]),
        file("api/auth.ts", 90, vec![]),
        file("api/webhooks.ts", 60, vec![]),
        file("api/session.ts", 70, vec![]),
        file("api/rates.ts", 55, vec![]),
        file("api/quotes.ts", 95, vec![]),
        file(
            "payments/rounding.ts",
            180,
            vec![change("store", 8, 2), change("payments", 10, 4)],
        ),
        file("payments/invoice.ts", 240, vec![change("payments", 12, 4)]),
        file("payments/ledger.ts", 200, vec![]),
        file("payments/refunds.ts", 130, vec![]),
        file("payments/tax.ts", 110, vec![]),
        file("store/cursor.rs", 150, vec![change("store", 30, 2)]),
        file("store/retry.rs", 110, vec![change("store", 9, 1)]),
        file("store/pool.rs", 80, vec![]),
        file("store/schema.rs", 300, vec![]),
        file(
            "checks/rounding.test.ts",
            140,
            vec![change("payments", 22, 3)],
        ),
        file("checks/invoice.test.ts", 95, vec![]),
        file("checks/ledger.test.ts", 120, vec![]),
        file("checks/fixtures.json", 40, vec![]),
        file("checks/setup.ts", 30, vec![]),
        file(
            "notes/rounding-note.md",
            90,
            vec![Change {
                agent_id: "notes".into(),
                lines_added: Some(14),
                lines_removed: None,
            }],
        ),
        file("notes/billing.md", 58, vec![]),
        file("notes/api.md", 40, vec![]),
    ];
    let agent = |id: &str, name: &str, mark: &str, file: &str| RepoAgent {
        agent_id: id.into(),
        agent_name: name.into(),
        agent_mark: Some(mark.into()),
        current_file: Some(file.into()),
        read_file: None,
        agent_action: AgentAction::Edit,
        agent_task: None,
    };
    let mut agents = vec![
        agent("payments", "Payments agent", "P", "payments/rounding.ts"),
        agent("notes", "Notes agent", "N", "payments/rounding.ts"),
        agent("store", "Store agent", "S", "store/retry.rs"),
    ];
    agents[0].read_file = Some("api/quotes.ts".into());
    rsx! {
        Item { slug: "workspace-territory-map", name: "WorkspaceTerritoryMap",
            WorkspaceTerritoryMap {
                file_list: files,
                agent_list: agents,
                repo_name: "tally-service",
                branch_name: Some("fix/cent-rounding".to_string()),
                folder_depth: 2,
            }
            div { class: "gl-out", "data-out": "workspace-territory-map", "{last()}" }
        }
    }
}
