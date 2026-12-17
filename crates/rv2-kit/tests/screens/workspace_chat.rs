use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::workspace_chat::{
    ActivityEntry, AgentMessage, AgentState, AgentStatus, Brief, BriefField, BriefFile, FieldType,
    FileKind, Product, WorkspaceChat, empty_section_line, is_selected, steps_summary, tab_title,
    toggle_option,
};

const WORKSPACE_CHAT_CSS: &str = include_str!("../../assets/workspace-chat.css");

fn chat_app() -> Element {
    use rv2_kit::screens::workspace_chat::{
        ActivityEntry, AgentMessage, AgentState, AgentStatus, Brief, BriefField, BriefFile,
        FieldType, FileKind, WorkspaceChat,
    };
    rsx! {
        WorkspaceChat {
            message_list: vec![AgentMessage::User { id: "u1".into(), text: "Launch the spring offer".into() }],
            agent_status_list: vec![AgentStatus {
                id: "research".into(),
                entry_name: "Researcher".into(),
                node_role: "Worker".into(),
                entry_state: AgentState::Working,
                current_step: Some("Reading price pages".into()),
            }],
            orchestrator_status: "Orchestrator: splits the goal and checks each worker.",
            brief_record: Some(Brief {
                entry_title: "Spring offer".into(),
                product: None,
                field_list: vec![BriefField {
                    id: "goal".into(),
                    entry_label: "Goal".into(),
                    entry_value: "Ten trials".into(),
                    field_type: FieldType::Text,
                    option_list: vec![],
                }],
                file_list: vec![BriefFile { entry_name: "launch-plan.md".into(), file_kind: FileKind::Document }],
                activity_log: vec![ActivityEntry { at: "10:02".into(), text: "Started".into() }],
            }),
            on_send: move |_: String| {},
        }
    }
}

fn open_tag<'a>(html: &'a str, class: &str) -> &'a str {
    let at = html
        .find(&format!("class=\"{class}\""))
        .unwrap_or_else(|| panic!("no element with class {class}"));
    let start = html[..at].rfind('<').expect("tag start");
    let end = at + html[at..].find('>').expect("tag end");
    &html[start..=end]
}

fn css_block<'a>(css: &'a str, selector: &str) -> &'a str {
    let at = css
        .find(&format!("{selector} {{"))
        .unwrap_or_else(|| panic!("no rule {selector}"));
    let body = &css[at..];
    &body[..body.find('}').expect("rule end")]
}

#[test]
fn the_top_bar_control_names_the_three_fixed_work_tabs_at_first_paint() {
    let html = render(chat_app);
    assert!(html.contains("Work tabs: 3 open"));
}

#[test]
fn the_top_bar_control_comes_before_the_conversation_in_reading_order() {
    let html = render(chat_app);
    assert!(html.find("kit-wc__top").unwrap() < html.find("kit-wc__conversation").unwrap());
}

#[test]
fn the_root_reports_the_phone_sheet_closed_at_first_paint() {
    let html = render(chat_app);
    assert!(html.contains("data-sheet=\"closed\""));
}

#[test]
fn the_conversation_is_not_hidden_from_assistive_technology_at_rest() {
    let html = render(chat_app);
    let tag = open_tag(&html, "kit-wc__conversation");
    assert!(
        !tag.contains("aria-hidden") && !tag.contains("inert"),
        "{tag}"
    );
}

#[test]
fn the_work_area_sheet_has_a_close_control_named_for_the_sheet() {
    let html = render(chat_app);
    assert!(html.contains("aria-label=\"Close work area\""));
}

#[test]
fn the_orchestrator_line_and_the_composer_follow_the_thread_inside_the_conversation() {
    let html = render(chat_app);
    let thread = html.find("kit-wc__thread").unwrap();
    let status = html.find("kit-wc__status").unwrap();
    let composer = html.find("kit-wc__composer").unwrap();
    assert!(thread < status && status < composer);
}

#[test]
fn each_worker_chip_keeps_its_name_and_its_state_word() {
    let html = render(chat_app);
    assert!(html.contains(">Researcher<"));
    assert!(html.contains(">Working<"));
}

#[test]
fn the_phone_layout_gives_the_conversation_row_the_height_left_under_the_top_bar() {
    assert!(WORKSPACE_CHAT_CSS.contains("grid-template-rows: auto minmax(0, 1fr);"));
}

#[test]
fn the_phone_work_area_is_out_of_the_layout_until_the_sheet_is_open() {
    assert!(WORKSPACE_CHAT_CSS.contains(".kit-wc__work {\n    display: none;"));
    let open = css_block(
        WORKSPACE_CHAT_CSS,
        r#".kit-wc[data-sheet="open"] .kit-wc__work"#,
    );
    assert!(
        open.contains("display: flex") && open.contains("top: 0") && open.contains("bottom: 0")
    );
}

#[test]
fn the_sheet_body_scrolls_so_generate_and_the_files_list_stay_reachable() {
    assert!(css_block(WORKSPACE_CHAT_CSS, ".kit-wc__panel").contains("overflow: auto;"));
}

#[test]
fn the_sheet_tab_row_scrolls_inside_itself_when_its_tabs_exceed_its_width() {
    assert!(css_block(WORKSPACE_CHAT_CSS, ".kit-wc__tabs").contains("overflow-x: auto;"));
}

#[test]
fn the_composer_and_the_orchestrator_line_do_not_shrink_when_the_thread_grows() {
    assert!(css_block(WORKSPACE_CHAT_CSS, ".kit-wc__composer").contains("flex: none;"));
    assert!(css_block(WORKSPACE_CHAT_CSS, ".kit-wc__status").contains("flex: none;"));
}

#[test]
fn the_working_pulse_stops_under_reduced_motion_while_the_state_word_remains() {
    let at = WORKSPACE_CHAT_CSS
        .find("prefers-reduced-motion: reduce")
        .expect("reduced-motion query");
    assert!(WORKSPACE_CHAT_CSS[at..].contains("animation: none"));
    assert!(render(chat_app).contains(">Working<"));
}

#[test]
fn the_dark_theme_gives_every_control_edge_the_boundary_token() {
    assert!(WORKSPACE_CHAT_CSS.contains("--kit-wc-edge: color-mix("));
    assert!(
        WORKSPACE_CHAT_CSS.contains(r#"[data-theme="dark"] .kit-wc__chip, .dark .kit-wc__chip"#)
    );
    assert!(WORKSPACE_CHAT_CSS.contains("border-color: var(--kit-wc-edge);"));
}

#[test]
fn the_dark_theme_draws_radios_and_checkboxes_without_native_appearance() {
    assert!(
        WORKSPACE_CHAT_CSS.contains(
            r#"[data-theme="dark"] .kit-wc__choice .kit-wc__option input[type="radio"],"#
        )
    );
    assert!(WORKSPACE_CHAT_CSS.matches("appearance: none;").count() >= 3);
}

#[test]
fn a_selected_dark_choice_carries_a_mark_as_well_as_its_fill() {
    assert!(WORKSPACE_CHAT_CSS.contains(r#"input[type="radio"]:checked::after"#));
    assert!(WORKSPACE_CHAT_CSS.contains(r#"input[type="checkbox"]:checked::after"#));
    assert!(WORKSPACE_CHAT_CSS.contains(".kit-wc__chip:has(input:checked)::before"));
}

#[test]
fn touch_targets_grow_on_coarse_pointers() {
    assert!(WORKSPACE_CHAT_CSS.contains("@media (pointer: coarse)"));
}

#[test]
fn the_stylesheet_names_no_literal_colour() {
    assert!(!WORKSPACE_CHAT_CSS.contains('#'));
    assert!(!WORKSPACE_CHAT_CSS.contains("rgb("));
    assert!(!WORKSPACE_CHAT_CSS.contains("hsl("));
}

fn brief_field(
    id: &str,
    label: &str,
    value: &str,
    field_type: FieldType,
    options: &[&str],
) -> BriefField {
    BriefField {
        id: id.into(),
        entry_label: label.into(),
        entry_value: value.into(),
        field_type,
        option_list: options.iter().map(|o| o.to_string()).collect(),
    }
}

fn workspace_at_rest() -> Element {
    let agent = |id: &str, name: &str, role: &str, state: AgentState, step: &str| AgentStatus {
        id: id.into(),
        entry_name: name.into(),
        node_role: role.into(),
        entry_state: state,
        current_step: Some(step.into()),
    };
    let brief = Brief {
        entry_title: "Q1 launch brief".into(),
        product: Some(Product {
            entry_name: "Harbor Pro".into(),
            entry_price: "49 a month".into(),
            sales_line: "312 sold in October".into(),
            is_top_seller: true,
        }),
        field_list: vec![
            brief_field(
                "angle",
                "Selling angle",
                "Speed",
                FieldType::Choice,
                &["Price", "Speed", "Support"],
            ),
            brief_field(
                "audience",
                "Audience",
                "Small teams",
                FieldType::Chips,
                &["Small teams", "Agencies", "Solo founders", "Enterprise"],
            ),
            brief_field(
                "channels",
                "Channels",
                "Email",
                FieldType::Switches,
                &["Email", "Social", "Search"],
            ),
            brief_field(
                "palette",
                "Palette",
                "",
                FieldType::Swatches,
                &["Harbor", "Dune", "Fern", "Ink"],
            ),
            brief_field(
                "formats",
                "Formats",
                "Long form",
                FieldType::Choice,
                &["Long form", "Short form", "Carousel"],
            ),
            brief_field("launch", "Launch date", "2027-01-12", FieldType::Date, &[]),
            brief_field(
                "markets",
                "Markets",
                "DACH",
                FieldType::MultiChoice,
                &["DACH", "UK", "Nordics"],
            ),
            brief_field("budget", "Budget", "6000", FieldType::Number, &[]),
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
                text: "Budget table delivered".into(),
            },
            ActivityEntry {
                at: "09:38".into(),
                text: "Pricing pages read".into(),
            },
            ActivityEntry {
                at: "09:31".into(),
                text: "Brief split".into(),
            },
        ],
    };
    rsx! {
        WorkspaceChat {
            message_list: vec![
                AgentMessage::User { id: "m1".into(), text: "Plan the launch.".into() },
                AgentMessage::Agent {
                    id: "m2".into(),
                    author: "Orchestrator".into(),
                    text: "Understood.".into(),
                    work_time: Some("Worked for 2 min".into()),
                    step_list: vec![],
                },
                AgentMessage::Agent {
                    id: "m3".into(),
                    author: "Orchestrator".into(),
                    text: "Which angle should the copy lead with?".into(),
                    work_time: None,
                    step_list: vec![],
                },
            ],
            agent_status_list: vec![
                agent("r", "Researcher", "Worker", AgentState::Working, "Reading pages"),
                agent("w", "Writer", "Worker", AgentState::Working, "Drafting copy"),
                agent("a", "Analyst", "Worker", AgentState::Working, "Checking margins"),
                agent("b", "Budget analyst", "Worker", AgentState::Done, "Table delivered"),
                agent("d", "Designer", "Worker", AgentState::Waiting, "Needs a palette choice"),
            ],
            orchestrator_status: "Orchestrator: splits the goal and asks the open questions.",
            brief_record: Some(brief),
            generate_eta: "Usually takes a few minutes.".to_string(),
            on_send: move |_: String| {},
        }
    }
}

#[test]
fn workspace_thread_at_rest_ends_on_a_question_with_one_work_time_line_and_no_folded_steps() {
    let html = render(workspace_at_rest);
    assert_eq!(html.matches("class=\"kit-wc__msg\"").count(), 2, "{html}");
    assert_eq!(
        html.matches("class=\"kit-wc__msg kit-wc__msg--user\"")
            .count(),
        1,
        "{html}"
    );
    assert_eq!(html.matches("kit-wc__worked\"").count(), 1, "{html}");
    assert_eq!(html.matches("<details").count(), 0, "{html}");
    let question = html
        .find("Which angle should the copy lead with?")
        .expect("question");
    let worked = html.find("Worked for 2 min").expect("work time");
    assert!(worked < question, "{html}");
}

#[test]
fn workspace_worker_chips_sit_under_the_last_message_with_state_words() {
    let html = render(workspace_at_rest);
    assert_eq!(html.matches("class=\"kit-wc__agent\"").count(), 5, "{html}");
    assert_eq!(html.matches("Working</span>").count(), 3, "{html}");
    assert!(html.contains("Done</span>"), "{html}");
    assert!(html.contains("Waiting for you</span>"), "{html}");
    let question = html.find("Which angle").expect("question");
    let chips = html.find("kit-wc__agents").expect("worker chips");
    assert!(question < chips, "{html}");
}

#[test]
fn orchestrator_line_sits_above_the_composer_and_is_not_a_worker_chip() {
    let html = render(workspace_at_rest);
    let chips = html.find("kit-wc__agents").expect("worker chips");
    let line = html.find("kit-wc__status").expect("orchestrator line");
    let composer = html.find("kit-wc__composer").expect("composer");
    assert!(chips < line && line < composer, "{html}");
    assert_eq!(html.matches("class=\"kit-wc__agent\"").count(), 5, "{html}");
}

#[test]
fn workspace_brief_at_rest_lists_product_then_eight_fields_in_order_and_no_goal_field() {
    let html = render(workspace_at_rest);
    assert!(html.contains("Harbor Pro"), "{html}");
    assert!(html.contains("Top seller"), "{html}");
    let labels = [
        "Selling angle",
        "Audience",
        "Channels",
        "Palette",
        "Formats",
        "Launch date",
        "Markets",
        "Budget",
    ];
    let mut at = html.find("Harbor Pro").expect("product");
    for label in labels {
        let found = html[at..]
            .find(&format!(">{label}<"))
            .unwrap_or_else(|| panic!("{label}: {html}"));
        at += found + 1;
    }
    assert!(!html.contains(">Goal<"), "{html}");
    let fields = html.matches("kit-wc__field").count() - html.matches("kit-wc__fields").count();
    assert_eq!(fields, 8, "{html}");
}

#[test]
fn brief_renders_channels_as_switches_audience_as_chips_and_palette_as_swatches() {
    let html = render(workspace_at_rest);
    assert_eq!(html.matches("kit-wc__switch\"").count(), 3, "{html}");
    assert_eq!(html.matches("kit-wc__chip\"").count(), 4, "{html}");
    assert_eq!(
        html.matches("class=\"kit-wc__swatch\"").count(),
        4,
        "{html}"
    );
    assert!(html.contains(">Carousel</span>"), "{html}");
}

#[test]
fn generate_sits_below_the_last_field_and_names_its_output_in_one_line() {
    let html = render(workspace_at_rest);
    let budget = html.find("Budget</label>").expect("budget field");
    let generate = html.find("Generate writes a draft").expect("generate line");
    let files = html.find("Files</h3>").expect("files heading");
    assert!(budget < generate && generate < files, "{html}");
    assert!(html.contains("Usually takes a few minutes."), "{html}");
}

#[test]
fn brief_at_rest_lists_three_files_each_with_its_kind_word() {
    let html = render(workspace_at_rest);
    assert_eq!(html.matches("class=\"kit-wc__file\"").count(), 3, "{html}");
    assert_eq!(
        html.matches("class=\"kit-wc__file-kind\"").count(),
        3,
        "{html}"
    );
}

#[test]
fn work_area_at_rest_opens_with_brief_assets_and_activity_tabs_and_the_brief_active() {
    let html = render(workspace_at_rest);
    let brief = html.find(">Brief</button>").expect("brief tab");
    let assets = html.find(">Assets</button>").expect("assets tab");
    let activity = html.find(">Activity</button>").expect("activity tab");
    assert!(brief < assets && assets < activity, "{html}");
    assert!(html.contains("aria-selected=\"true\""), "{html}");
    assert!(!html.contains("kit-wc__open\""), "{html}");
}

#[test]
fn activity_entries_stay_out_of_the_brief_at_rest() {
    let html = render(workspace_at_rest);
    assert!(!html.contains("09:42"), "{html}");
    assert!(!html.contains("kit-wc__log"), "{html}");
}

#[test]
fn a_multi_choice_option_toggles_on_and_off_in_field_order() {
    let listed: Vec<String> = ["Email", "Social", "Search"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(toggle_option("Email", "Search", &listed), "Email, Search");
    assert_eq!(toggle_option("Email, Search", "Email", &listed), "Search");
    assert_eq!(toggle_option("Search", "Email", &listed), "Email, Search");
    assert!(is_selected("Email, Social", "Social"));
    assert!(!is_selected("Email, Social", "Soc"));
}

#[test]
fn a_fold_summary_counts_its_steps_in_words() {
    assert_eq!(steps_summary(1), "1 step");
    assert_eq!(steps_summary(3), "3 steps");
}

#[test]
fn workspace_chat_tab_titles_and_empty_lines() {
    assert_eq!(tab_title("brief"), "Brief");
    assert_eq!(tab_title("file:plan.md"), "plan.md");
    assert!(empty_section_line("files").contains("appear"));
}
