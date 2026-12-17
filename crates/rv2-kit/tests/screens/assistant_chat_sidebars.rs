use crate::common::{render, rule_body};
use dioxus::prelude::*;
use rv2_kit::screens::assistant_chat_sidebars::{
    ApprovalMode, AssistantChatSidebars, ChatItem, ChatMessage, OutputFile, OutputKind,
    OutputKind as SidebarOutputKind, Project, SearchState, SearchStep, Section,
    Section as RailSection, cell_ref, clamp_work_width, control_target, group_chats, is_phone,
    policy_for, search_summary, sheet_rows, visible_chats,
};

fn sidebars_phone_rest() -> Element {
    let section = |id: &str, label: &str| Section {
        id: id.into(),
        entry_label: label.into(),
        icon_key: "chat".into(),
    };
    let chat = |id: &str, title: &str| ChatItem {
        id: id.into(),
        entry_title: title.into(),
        project_id: None,
        is_pinned: false,
        updated_at: "Mon".into(),
    };
    let output = |name: &str| OutputFile {
        entry_name: name.into(),
        output_kind: OutputKind::Document,
        content: "Plan A.".into(),
    };
    rsx! {
        AssistantChatSidebars {
            workspace_name: "Harbor lane",
            section_list: vec![section("chat", "Chat")],
            active_section_id: Some("chat".to_string()),
            chat_list: vec![chat("c1", "Hiring plan Q1")],
            active_chat_id: Some("c1".to_string()),
            active_chat: vec![
                ChatMessage::User { id: "u1".into(), text: "Plan the hiring round.".into() },
                ChatMessage::Assistant {
                    id: "a1".into(),
                    text: "Three roles, two interviews each.".into(),
                    searches: vec![],
                    outputs: vec!["hiring-plan.md".into(), "budget.md".into()],
                },
            ],
            output_list: vec![output("hiring-plan.md"), output("budget.md")],
            on_send: move |_: String| {},
        }
    }
}

fn sidebars_without_outputs() -> Element {
    rsx! {
        AssistantChatSidebars {
            workspace_name: "Harbor lane",
            on_send: move |_: String| {},
        }
    }
}

#[test]
fn phone_rest_markup_holds_top_bar_conversation_composer_and_work_control_only() {
    let html = render(sidebars_phone_rest);
    for marker in [
        "class=\"kit-sb__top\"",
        "class=\"kit-sb__title\"",
        "class=\"kit-sb__conversation\"",
        "class=\"kit-sb__composer\"",
        "class=\"kit-sb__work-toggle\"",
    ] {
        assert!(html.contains(marker), "missing {marker}: {html}");
    }
    for absent in [
        "class=\"kit-sb__scrim\"",
        "class=\"kit-sb__work\"",
        "class=\"kit-sb__sheet-close\"",
        "inert",
    ] {
        assert!(!html.contains(absent), "unexpected {absent}: {html}");
    }
}

#[test]
fn drawer_control_is_named_open_navigation_and_the_title_carries_the_full_chat_name() {
    let html = render(sidebars_phone_rest);
    assert!(html.contains("aria-label=\"Open navigation\""), "{html}");
    assert!(html.contains("title=\"Hiring plan Q1\""), "{html}");
}

#[test]
fn work_control_carries_the_output_count_and_starts_collapsed() {
    let html = render(sidebars_phone_rest);
    let at = html
        .find("class=\"kit-sb__work-toggle\"")
        .expect("work control");
    let tag = &html[at..];
    let tag = &tag[..tag.find('>').expect("tag closes")];
    assert!(tag.contains("aria-label=\"Work area, 2 outputs\""), "{tag}");
    assert!(tag.contains("aria-expanded=\"false\""), "{tag}");
    assert!(tag.contains("aria-controls="), "{tag}");
}

#[test]
fn work_control_is_absent_with_no_outputs_and_no_open_tab() {
    let html = render(sidebars_without_outputs);
    assert!(!html.contains("class=\"kit-sb__work-toggle\""), "{html}");
}

#[test]
fn work_control_opens_the_first_output_only_when_no_tab_is_open() {
    let outputs = vec![
        OutputFile {
            entry_name: "hiring-plan.md".into(),
            output_kind: OutputKind::Document,
            content: String::new(),
        },
        OutputFile {
            entry_name: "budget.md".into(),
            output_kind: OutputKind::Document,
            content: String::new(),
        },
    ];
    assert_eq!(
        control_target(&[], &outputs),
        Some("hiring-plan.md".to_string())
    );
    assert_eq!(control_target(&["budget.md".to_string()], &outputs), None);
    assert_eq!(control_target(&[], &[]), None);
}

#[test]
fn phone_width_is_assumed_until_measured_and_ends_at_640() {
    assert!(is_phone(None));
    assert!(is_phone(Some((0.0, 390.0))));
    assert!(is_phone(Some((0.0, 640.0))));
    assert!(!is_phone(Some((0.0, 641.0))));
}

#[test]
fn phone_rest_thread_scrolls_from_the_newest_message() {
    let css = include_str!("../../assets/assistant-chat-sidebars.css");
    let phone = css
        .find("@media (max-width: 640px) {")
        .expect("phone block");
    let thread = css[phone..]
        .find(".kit-sb__thread {")
        .map(|at| phone + at)
        .expect("phone thread rule");
    let body = rule_body(&css[thread..], ".kit-sb__thread {");
    assert!(body.contains("flex-direction: column-reverse"), "{body}");
}

#[test]
fn top_bar_and_work_control_are_hidden_outside_the_narrow_layout() {
    let css = include_str!("../../assets/assistant-chat-sidebars.css");
    assert!(rule_body(css, ".kit-sb__top {").contains("display: none"));
    let narrow = css
        .find("@media (max-width: 959px) {")
        .expect("narrow block");
    assert!(css[narrow..].contains(".kit-sb__top {"));
}

#[test]
fn work_sheet_at_phone_width_is_a_sheet_and_on_desktop_a_column() {
    use rv2_kit::screens::assistant_chat_sidebars::sheet_presented;
    assert!(sheet_presented(true, None));
    assert!(sheet_presented(true, Some((0.0, 390.0))));
    assert!(!sheet_presented(true, Some((0.0, 1280.0))));
    assert!(!sheet_presented(false, Some((0.0, 390.0))));
}

#[test]
fn long_output_name_keeps_its_extension_and_cuts_the_middle() {
    use rv2_kit::screens::assistant_chat_sidebars::middle_truncate;
    let short = middle_truncate("quarterly-revenue-forecast-final-v2.xlsx", 26);
    assert_eq!(short.chars().count(), 26);
    assert!(short.starts_with("quarterly-"));
    assert!(short.ends_with(".xlsx"));
    assert!(short.contains('…'));
    assert_eq!(middle_truncate("notes.md", 26), "notes.md");
}

#[test]
fn open_work_sheet_puts_close_first_and_marks_the_rail_list_and_conversation_inert() {
    use rv2_kit::screens::assistant_chat_sidebars::{
        AssistantChatSidebars, OutputFile, OutputKind,
    };
    fn app() -> Element {
        rsx! {
            AssistantChatSidebars {
                workspace_name: "Ledger",
                output_list: vec![OutputFile {
                    entry_name: "Q3 report.xlsx".into(),
                    output_kind: OutputKind::Sheet,
                    content: "region,total\nNorth,12".into(),
                }],
                open_tab_list: vec!["Q3 report.xlsx".to_string()],
                on_send: |_: String| {},
            }
        }
    }
    let html = render(app);
    assert_eq!(html.matches("inert=\"true\"").count(), 3);
    assert!(html.contains("kit-sb__scrim"));
    let close = html.find("kit-sb__sheet-close").expect("close control");
    let tabs = html.find("kit-sb__tabs").expect("tab row");
    assert!(close < tabs);
}

fn sidebars_at_rest() -> Element {
    let section = |id: &str, label: &str, icon: &str| RailSection {
        id: id.into(),
        entry_label: label.into(),
        icon_key: icon.into(),
    };
    let project = |id: &str, name: &str| Project {
        id: id.into(),
        entry_name: name.into(),
    };
    let chat = |id: &str, title: &str, group: Option<&str>, pinned: bool| ChatItem {
        id: id.into(),
        entry_title: title.into(),
        project_id: group.map(str::to_string),
        is_pinned: pinned,
        updated_at: "Mon".into(),
    };
    let search = |query: &str| SearchStep {
        query: query.into(),
        state: SearchState::Done,
        pages: 2,
    };
    rsx! {
        AssistantChatSidebars {
            workspace_name: "Harbor lane",
            section_list: vec![
                section("chat", "Chat", "chat"),
                section("folders", "Folders", "folder"),
                section("reports", "Reports", "reports"),
                section("integrations", "Integrations", "plug"),
                section("settings", "Settings", "gear"),
            ],
            active_section_id: "chat".to_string(),
            project_list: vec![project("p1", "Growth"), project("p2", "Operations"), project("p3", "Finance")],
            chat_list: vec![
                chat("c0", "Hosting shortlist", None, true),
                chat("c1", "Hiring plan Q1", Some("p1"), false),
                chat("c2", "Churn analysis", Some("p1"), false),
                chat("c3", "Pricing tests", Some("p1"), false),
                chat("c4", "Vendor renewals", Some("p2"), false),
                chat("c5", "Office move", Some("p2"), false),
                chat("c6", "Budget review", Some("p3"), false),
                chat("c7", "Forecast notes", Some("p3"), false),
            ],
            active_chat: vec![
                ChatMessage::User { id: "u1".into(), text: "Compare hosting plans.".into() },
                ChatMessage::Assistant {
                    id: "a1".into(),
                    text: "Which region do you run in?".into(),
                    searches: vec![],
                    outputs: vec![],
                },
                ChatMessage::User { id: "u2".into(), text: "Europe.".into() },
                ChatMessage::Assistant {
                    id: "a2".into(),
                    text: "Two plans fit.".into(),
                    searches: vec![search("hosting EU price"), search("single sign-on"), search("seat limits")],
                    outputs: vec!["hosting-summary.md".into(), "pricing-sheet.xlsx".into()],
                },
            ],
            output_list: vec![
                OutputFile {
                    entry_name: "hosting-summary.md".into(),
                    output_kind: SidebarOutputKind::Document,
                    content: "Plan A.\n\nPlan B.".into(),
                },
                OutputFile {
                    entry_name: "pricing-sheet.xlsx".into(),
                    output_kind: SidebarOutputKind::Sheet,
                    content: "Plan, Monthly, Seats, Region\nStarter, 49, 5, EU\nTeam, 79, 25, EU\nBusiness, 149, 80, EU\nEnterprise, 399, 500, EU".into(),
                },
            ],
            open_tab_list: vec!["pricing-sheet.xlsx".to_string(), "hosting-summary.md".to_string()],
            on_send: move |_: String| {},
        }
    }
}

#[test]
fn sidebars_at_rest_shows_five_sections_with_one_current() {
    let html = render(sidebars_at_rest);
    assert_eq!(html.matches("class=\"kit-sb__icon\"").count(), 5, "{html}");
    assert_eq!(html.matches("aria-current=\"page\"").count(), 1, "{html}");
}

#[test]
fn sidebars_at_rest_lists_one_pinned_chat_above_three_project_groups_of_seven() {
    let html = render(sidebars_at_rest);
    assert_eq!(html.matches("class=\"kit-sb__chat\"").count(), 8, "{html}");
    assert_eq!(
        html.matches("class=\"kit-sb__heading\"").count(),
        4,
        "{html}"
    );
    let pinned = html.find(">Pinned<").expect("pinned heading");
    let growth = html.find(">Growth<").expect("growth heading");
    assert!(pinned < growth, "{html}");
}

#[test]
fn sidebars_at_rest_conversation_holds_four_messages_with_folded_searches_and_two_chips() {
    let html = render(sidebars_at_rest);
    assert_eq!(html.matches("kit-sb__msg--user").count(), 2, "{html}");
    assert_eq!(html.matches("kit-sb__msg--assistant").count(), 2, "{html}");
    assert_eq!(html.matches("class=\"kit-sb__chip\"").count(), 2, "{html}");
    assert!(html.contains("Searched the web, 3 searches"), "{html}");
}

#[test]
fn sidebars_at_rest_work_area_shows_sheet_tab_active_beside_document_tab() {
    let html = render(sidebars_at_rest);
    assert_eq!(html.matches("role=\"tab\"").count(), 2, "{html}");
    assert!(html.contains("aria-selected=\"true\""), "{html}");
    assert_eq!(html.matches("class=\"kit-sb__sheet\"").count(), 1, "{html}");
    assert_eq!(html.matches("<th>").count(), 4, "{html}");
    assert_eq!(html.matches("<td").count(), 16, "{html}");
    assert!(html.contains("class=\"kit-sb__formula\""), "{html}");
    assert!(html.contains("A2"), "{html}");
}

#[test]
fn a_sheet_reads_its_rows_and_names_a_cell_by_column_and_row() {
    let rows = sheet_rows("Plan, Monthly\nStarter, 49");
    assert_eq!(rows[0], vec!["Plan".to_string(), "Monthly".to_string()]);
    assert_eq!(rows[1], vec!["Starter".to_string(), "49".to_string()]);
    assert_eq!(cell_ref(1, 0), "A2");
    assert_eq!(cell_ref(3, 2), "C4");
}

#[test]
fn chat_filters_group_under_projects() {
    let chat = |id: &str, project: Option<&str>, pinned: bool| ChatItem {
        id: id.into(),
        entry_title: id.into(),
        project_id: project.map(str::to_string),
        is_pinned: pinned,
        updated_at: "09:00".into(),
    };
    let chats = vec![
        chat("a", Some("p1"), false),
        chat("b", Some("p2"), false),
        chat("c", None, false),
    ];
    let refs: Vec<&ChatItem> = chats.iter().collect();
    assert_eq!(visible_chats(&chats, Some("p1")).len(), 1);
    assert_eq!(visible_chats(&chats, None).len(), 3);
    let projects = vec![
        Project {
            id: "p1".into(),
            entry_name: "Sales".into(),
        },
        Project {
            id: "p2".into(),
            entry_name: "Ops".into(),
        },
    ];
    let groups = group_chats(&refs, &projects);
    let headings: Vec<&str> = groups.iter().map(|(h, _)| h.as_str()).collect();
    assert_eq!(headings, vec!["Sales", "Ops", "No project"]);
    assert_eq!(search_summary(3), "Searched the web, 3 searches");
    assert_eq!(search_summary(1), "Searched the web, 1 search");
}

#[test]
fn work_area_width_and_approval_mapping() {
    assert_eq!(clamp_work_width(100.0, 1000.0), 280.0);
    assert_eq!(clamp_work_width(900.0, 1000.0), 600.0);
    assert_eq!(
        policy_for(ApprovalMode::Approve),
        rv2_kit::components::prompt_input_bar::ApprovalPolicy::ConfirmEach
    );
    assert_eq!(
        policy_for(ApprovalMode::Auto),
        rv2_kit::components::prompt_input_bar::ApprovalPolicy::AutoSafe
    );
}

#[test]
fn section_rail_glyphs_by_key_and_falls_back_to_none() {
    use rv2_kit::screens::assistant_chat_sidebars::section_glyph;
    assert!(section_glyph("chat").is_some());
    assert!(section_glyph("folder").is_some());
    assert!(section_glyph("reports").is_some());
    assert_eq!(section_glyph("ch"), None);
}
