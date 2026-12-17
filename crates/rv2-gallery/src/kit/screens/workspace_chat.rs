use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick, domains, frame};
use dioxus::prelude::*;
use rv2_kit::screens::assistant_chat_sidebars::ApprovalMode;
use rv2_kit::screens::workspace_chat::{
    ActivityEntry, AgentMessage, AgentState, AgentStatus, Brief, BriefField, BriefFile, FieldType,
    FileKind, Product, WorkspaceChat,
};
use rv2_kit::screens::workspace_frame_inset::{
    Artifact as FileArtifact, ArtifactKind as FileArtifactKind,
};

#[component]
pub fn WorkspaceChatDemo() -> Element {
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "none".to_string());
    let agents = vec![
        AgentStatus {
            id: "r".into(),
            entry_name: "Researcher".into(),
            node_role: "Worker".into(),
            entry_state: AgentState::Working,
            current_step: Some("Reading three price pages".into()),
        },
        AgentStatus {
            id: "w".into(),
            entry_name: "Writer".into(),
            node_role: "Worker".into(),
            entry_state: AgentState::Working,
            current_step: Some("Drafting the channel copy".into()),
        },
        AgentStatus {
            id: "a".into(),
            entry_name: "Analyst".into(),
            node_role: "Worker".into(),
            entry_state: AgentState::Working,
            current_step: Some("Checking the margins".into()),
        },
        AgentStatus {
            id: "b".into(),
            entry_name: "Budget analyst".into(),
            node_role: "Worker".into(),
            entry_state: AgentState::Done,
            current_step: Some("Budget table delivered".into()),
        },
        AgentStatus {
            id: "d".into(),
            entry_name: "Designer".into(),
            node_role: "Worker".into(),
            entry_state: AgentState::Waiting,
            current_step: Some("Needs a palette choice".into()),
        },
    ];
    let messages = vec![
        AgentMessage::User {
            id: "m1".into(),
            text: "Plan the Q1 launch and draft the copy for each channel.".into(),
        },
        AgentMessage::Agent {
            id: "m2".into(),
            author: "Orchestrator".into(),
            text: "Understood. I will split the launch across five workers.".into(),
            work_time: Some("Worked for 2 min".into()),
            step_list: Vec::new(),
        },
        AgentMessage::Agent {
            id: "m3".into(),
            author: "Orchestrator".into(),
            text: "Which selling angle should the copy lead with: price, speed or support?".into(),
            work_time: None,
            step_list: Vec::new(),
        },
    ];
    let initial_brief = Brief {
        entry_title: "Q1 launch brief".into(),
        product: Some(Product {
            entry_name: "Harbor Pro".into(),
            entry_price: "49 a month".into(),
            sales_line: "312 sold in October, 41 of them to small teams".into(),
            is_top_seller: true,
        }),
        field_list: vec![
            BriefField {
                id: "angle".into(),
                entry_label: "Selling angle".into(),
                entry_value: "Speed".into(),
                field_type: FieldType::Choice,
                option_list: domains(&["Price", "Speed", "Support"]),
            },
            BriefField {
                id: "audience".into(),
                entry_label: "Audience".into(),
                entry_value: "Small teams".into(),
                field_type: FieldType::Chips,
                option_list: domains(&["Small teams", "Agencies", "Solo founders", "Enterprise"]),
            },
            BriefField {
                id: "channels".into(),
                entry_label: "Channels".into(),
                entry_value: "Email, Social".into(),
                field_type: FieldType::Switches,
                option_list: domains(&["Email", "Social", "Search"]),
            },
            BriefField {
                id: "palette".into(),
                entry_label: "Palette".into(),
                entry_value: String::new(),
                field_type: FieldType::Swatches,
                option_list: domains(&["Harbor", "Dune", "Fern", "Ink"]),
            },
            BriefField {
                id: "formats".into(),
                entry_label: "Formats".into(),
                entry_value: "Long form".into(),
                field_type: FieldType::Choice,
                option_list: domains(&["Long form", "Short form", "Carousel"]),
            },
            BriefField {
                id: "launch".into(),
                entry_label: "Launch date".into(),
                entry_value: "2027-01-12".into(),
                field_type: FieldType::Date,
                option_list: Vec::new(),
            },
            BriefField {
                id: "markets".into(),
                entry_label: "Markets".into(),
                entry_value: "DACH".into(),
                field_type: FieldType::MultiChoice,
                option_list: domains(&["DACH", "UK", "Nordics"]),
            },
            BriefField {
                id: "budget".into(),
                entry_label: "Budget".into(),
                entry_value: "6000".into(),
                field_type: FieldType::Number,
                option_list: Vec::new(),
            },
        ],
        file_list: vec![
            BriefFile {
                entry_name: "launch-plan.md".into(),
                file_kind: FileKind::Document,
            },
            BriefFile {
                entry_name: "pricing-sheet.xlsx".into(),
                file_kind: FileKind::Sheet,
            },
            BriefFile {
                entry_name: "channel-copy.docx".into(),
                file_kind: FileKind::Document,
            },
        ],
        activity_log: vec![
            ActivityEntry {
                at: "09:42".into(),
                text: "Budget analyst delivered the table".into(),
            },
            ActivityEntry {
                at: "09:38".into(),
                text: "Researcher read three pricing pages".into(),
            },
            ActivityEntry {
                at: "09:31".into(),
                text: "Orchestrator split the brief".into(),
            },
        ],
    };
    let mut fields = use_signal(|| initial_brief.field_list.clone());
    let brief = Brief {
        field_list: fields(),
        ..initial_brief.clone()
    };
    let artifacts = vec![
        FileArtifact {
            name: "launch-plan.md".into(),
            kind: FileArtifactKind::Document,
            body: "Goal: ten trials in the first month.\n\nAngle: speed for small teams.".into(),
        },
        FileArtifact {
            name: "pricing-sheet.xlsx".into(),
            kind: FileArtifactKind::Sheet,
            body: "Plan, Monthly, Seats\nStarter, 49, 5\nTeam, 79, 12".into(),
        },
    ];
    rsx! {
        Item { slug: "workspace-chat", name: "WorkspaceChat",
            ModePick { slug: "workspace-chat", mode, last: last() }
            {frame(720, rsx! {
                WorkspaceChat {
                    message_list: messages,
                    agent_status_list: agents,
                    orchestrator_status: "Orchestrator: splits the goal, checks each worker's output and asks you the open questions.",
                    brief_record: Some(brief),
                    artifact_list: artifacts,
                    generate_eta: "Usually takes a few minutes.".to_string(),
                    approval_mode: ApprovalMode::Auto,
                    is_loading: mode() == Mode::Loading,
                    is_empty: mode() == Mode::Empty,
                    on_send: move |text: String| last.set(format!("send: {text}")),
                    on_field_change: move |(key, value): (String, String)| {
                        let mut list = fields.peek().clone();
                        for field in list.iter_mut().filter(|f| f.id == key) {
                            field.entry_value = value.clone();
                        }
                        fields.set(list);
                        last.set(format!("field {key}: {value}"));
                    },
                    on_generate: move |_| last.set("generate".to_string()),
                    on_open_file: move |name: String| last.set(format!("open file: {name}")),
                    on_navigate: move |label: String| last.set(format!("navigate: {label}")),
                }
            })}
        }
    }
}
