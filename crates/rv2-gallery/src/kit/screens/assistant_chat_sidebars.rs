use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick, frame};
use dioxus::prelude::*;
use rv2_kit::screens::assistant_chat_sidebars::{
    AssistantChatSidebars, ChatItem, ChatMessage, OutputFile, OutputKind as SidebarOutputKind,
    Project, SearchState, SearchStep, Section as RailSection,
};

#[component]
pub fn SidebarsDemo() -> Element {
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "none".to_string());
    let mut project = use_signal(|| None::<String>);
    let mut open_chat = use_signal(|| "c0".to_string());
    let mut extra = use_signal(Vec::<ChatMessage>::new);
    let sections = vec![
        RailSection {
            id: "chat".into(),
            entry_label: "Chat".into(),
            icon_key: "chat".into(),
        },
        RailSection {
            id: "folders".into(),
            entry_label: "Folders".into(),
            icon_key: "folder".into(),
        },
        RailSection {
            id: "reports".into(),
            entry_label: "Reports".into(),
            icon_key: "reports".into(),
        },
        RailSection {
            id: "integrations".into(),
            entry_label: "Integrations".into(),
            icon_key: "plug".into(),
        },
        RailSection {
            id: "settings".into(),
            entry_label: "Settings".into(),
            icon_key: "gear".into(),
        },
    ];
    let projects = vec![
        Project {
            id: "p1".into(),
            entry_name: "Growth".into(),
        },
        Project {
            id: "p2".into(),
            entry_name: "Operations".into(),
        },
        Project {
            id: "p3".into(),
            entry_name: "Finance".into(),
        },
    ];
    let chat = |id: &str, title: &str, project: Option<&str>, pinned: bool| ChatItem {
        id: id.into(),
        entry_title: title.into(),
        project_id: project.map(str::to_string),
        is_pinned: pinned,
        updated_at: "Mon".into(),
    };
    let chats = vec![
        chat("c0", "Hosting shortlist", None, true),
        chat("c1", "Hiring plan Q1", Some("p1"), false),
        chat("c2", "Churn analysis", Some("p1"), false),
        chat("c3", "Pricing tests", Some("p1"), false),
        chat("c4", "Vendor renewals", Some("p2"), false),
        chat("c5", "Office move", Some("p2"), false),
        chat("c6", "Budget review", Some("p3"), false),
        chat("c7", "Forecast notes", Some("p3"), false),
    ];
    let messages = vec![
        ChatMessage::User {
            id: "u1".into(),
            text: "Compare hosting plans for a ten-seat team.".into(),
        },
        ChatMessage::Assistant {
            id: "a1".into(),
            text: "Which region do you run in? I can narrow the list.".into(),
            searches: vec![],
            outputs: vec![],
        },
        ChatMessage::User {
            id: "u2".into(),
            text: "Europe, and we need single sign-on.".into(),
        },
        ChatMessage::Assistant {
            id: "a2".into(),
            text: "Two plans fit. The team plan costs 79 a month and includes single sign-on; the starter plan does not.".into(),
            searches: vec![
                SearchStep {
                    query: "hosting plans EU region price".into(),
                    state: SearchState::Done,
                    pages: 3,
                },
                SearchStep {
                    query: "single sign-on team plan".into(),
                    state: SearchState::Done,
                    pages: 2,
                },
                SearchStep {
                    query: "starter plan seat limits".into(),
                    state: SearchState::Done,
                    pages: 2,
                },
            ],
            outputs: vec!["hosting-summary.md".into(), "pricing-sheet.xlsx".into()],
        },
    ];
    let mut shown_messages = messages;
    shown_messages.extend(extra());
    let files = vec![
        OutputFile {
            entry_name: "hosting-summary.md".into(),
            output_kind: SidebarOutputKind::Document,
            content: "Plan A: 49 a month for up to five seats.\n\nPlan B: 79 a month for teams of up to 25, with single sign-on.".into(),
        },
        OutputFile {
            entry_name: "pricing-sheet.xlsx".into(),
            output_kind: SidebarOutputKind::Sheet,
            content: "Plan, Monthly, Seats, Region\nStarter, 49, 5, EU\nTeam, 79, 25, EU\nBusiness, 149, 80, EU\nEnterprise, 399, 500, EU".into(),
        },
    ];
    let open_tabs = vec![
        "pricing-sheet.xlsx".to_string(),
        "hosting-summary.md".to_string(),
    ];
    rsx! {
        Item { slug: "assistant-chat-sidebars", name: "AssistantChatSidebars",
            ModePick { slug: "assistant-chat-sidebars", mode, last: last() }
            {frame(760, rsx! {
                AssistantChatSidebars {
                    workspace_name: "Harbor lane",
                    account_name: "Ana",
                    section_list: sections,
                    active_section_id: "chat".to_string(),
                    project_list: projects,
                    selected_project_id: project(),
                    chat_list: chats,
                    active_chat_id: open_chat(),
                    active_chat: shown_messages,
                    output_list: files,
                    open_tab_list: open_tabs,
                    is_loading: mode() == Mode::Loading,
                    is_empty: mode() == Mode::Empty,
                    is_generating: false,
                    on_send: move |text: String| {
                        last.set(format!("send: {text}"));
                        let n = extra.peek().len();
                        extra.with_mut(|list| {
                            list.push(ChatMessage::User {
                                id: format!("q{n}"),
                                text: text.clone(),
                            });
                            list.push(ChatMessage::Assistant {
                                id: format!("r{n}"),
                                text: format!("Here is a reply to: {text}. It types out as it arrives."),
                                searches: vec![],
                                outputs: vec![],
                            });
                        });
                    },
                    on_stop: move |_: ()| last.set("stop".to_string()),
                    on_navigate: move |label: String| last.set(format!("navigate: {label}")),
                    on_select_chat: move |id: String| {
                        last.set(format!("select chat: {id}"));
                        open_chat.set(id);
                    },
                    on_select_project: move |pick: Option<String>| {
                        last.set(format!("project: {}", pick.clone().unwrap_or_else(|| "all".into())));
                        project.set(pick);
                    },
                    on_open_output: move |name: String| last.set(format!("open output: {name}")),
                }
            })}
        }
    }
}
