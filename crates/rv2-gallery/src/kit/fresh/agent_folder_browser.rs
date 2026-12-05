use dioxus::prelude::*;

use rv2_kit::agents::agent_folder_browser::{
    AgentFolderBrowser, FinderAction, FinderAgent, FinderEntry, FinderFile, FinderStatus,
    ItemPosition,
};

use crate::kit::Item;

#[component]
pub fn AgentFolderBrowserDemo() -> Element {
    let mut last = use_signal(String::new);
    let agents = demo_agents();
    rsx! {
        Item { slug: "agent-folder-browser", name: "AgentFolderBrowser",
            AgentFolderBrowser {
                agents,
                title: "Release 2.4",
                subtitle: "Started this morning · running for 2 h 5 min",
                on_open: Some(EventHandler::new(move |agent: FinderAgent| {
                    last.set(format!("open {}", agent.name));
                })),
                on_open_file: Some(EventHandler::new(move |(file, _): (FinderFile, FinderAgent)| {
                    last.set(format!("quick look {}", file.name));
                })),
                on_select: Some(EventHandler::new(move |(agent, file): (Option<FinderAgent>, Option<FinderFile>)| {
                    last.set(select_text(agent, file));
                })),
                on_action: Some(EventHandler::new(move |(action, agent, _): (FinderAction, FinderAgent, Option<FinderFile>)| {
                    last.set(format!("{} {}", action.as_str(), agent.name));
                })),
                on_arrange: Some(EventHandler::new(move |(positions, _): (Vec<ItemPosition>, Option<FinderAgent>)| {
                    last.set(format!("arranged {} items", positions.len()));
                })),
            }
            div { class: "gl-out", "data-out": "agent-folder-browser", "{last()}" }
        }
    }
}

fn select_text(agent: Option<FinderAgent>, file: Option<FinderFile>) -> String {
    match (agent, file) {
        (Some(agent), Some(file)) => format!("select {} in {}", file.name, agent.name),
        (Some(agent), None) => format!("select {}", agent.name),
        _ => "select none".to_string(),
    }
}

fn demo_agents() -> Vec<FinderAgent> {
    let brief = FinderFile {
        kind: Some("PDF document".to_string()),
        tool: Some("Document builder".to_string()),
        size: Some(212 * 1024),
        duration: Some(1.4),
        request: Some("{\n  \"parent\": \"PLAN-17\",\n  \"title\": \"Launch brief\"\n}".to_string()),
        response: Some(
            "1. Confirm scope\n2. Draft the timeline\n3. Name an owner per workstream\n4. Review open risks\n5. Sign off with the sponsor"
                .to_string(),
        ),
        ..FinderFile::new("brief", "Brief.pdf")
    };
    let issue = FinderFile {
        tool: Some("Issue tracker read".to_string()),
        size: Some(6 * 1024),
        duration: Some(0.3),
        ..FinderFile::new("issue", "ISSUE-482.json")
    };
    let researcher = FinderAgent {
        status: Some(FinderStatus::Done),
        children: ["Sources.md", "Notes.md", "Quotes.md"]
            .iter()
            .enumerate()
            .map(|(i, name)| FinderEntry::File(FinderFile::new(format!("note-{i}"), *name)))
            .collect(),
        ..FinderAgent::new("researcher", "Researcher")
    };
    let spec_writer = FinderAgent {
        status: Some(FinderStatus::Done),
        ..FinderAgent::new("spec-writer", "Spec Writer")
    };
    let planner = FinderAgent {
        status: Some(FinderStatus::Running),
        progress: Some(0.45),
        model: Some("Model A".to_string()),
        tokens: Some(51_954),
        cost: Some(0.31),
        task: Some("Turns the brief into a plan".to_string()),
        children: vec![
            FinderEntry::Agent(researcher),
            FinderEntry::Agent(spec_writer),
            FinderEntry::File(brief),
            FinderEntry::File(issue),
        ],
        ..FinderAgent::new("planner", "Planner")
    };
    let coder = FinderAgent {
        status: Some(FinderStatus::Running),
        progress: Some(0.2),
        ..FinderAgent::new("coder", "Coder")
    };
    let writer = FinderAgent {
        status: Some(FinderStatus::Waiting),
        ..FinderAgent::new("writer", "Writer")
    };
    let reviewer = FinderAgent {
        status: Some(FinderStatus::Failed),
        ..FinderAgent::new("reviewer", "Reviewer")
    };
    let publisher = FinderAgent {
        status: Some(FinderStatus::Done),
        ..FinderAgent::new("publisher", "Publisher")
    };
    let support = FinderAgent {
        status: Some(FinderStatus::Idle),
        ..FinderAgent::new("support", "Support Agent")
    };
    vec![planner, coder, writer, reviewer, publisher, support]
}
