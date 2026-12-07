//! Amendment 9 (dark theme and narrow widths). SSR markup and stylesheet text are the
//! only things asserted here; layout at 390 and colour contrast are checked in the browser.

use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn pending_item(
    id: &str,
    kind: rv2_kit::components::pending_decision_stack::RequestKind,
    status: rv2_kit::components::pending_decision_stack::RequestStatus,
    waiting: &[&str],
    decided_ago: &str,
) -> rv2_kit::components::pending_decision_stack::DecisionItem {
    rv2_kit::components::pending_decision_stack::DecisionItem {
        id: id.into(),
        requester: "Ops agent".into(),
        requester_mark: None,
        request_kind: kind,
        request_summary: format!("summary {id}"),
        request_reason: "reason".into(),
        request_status: status,
        requested_at: None,
        request_payload: None,
        change_lines: Vec::new(),
        touched_paths: Vec::new(),
        prior_steps: Vec::new(),
        waiting_steps: waiting.iter().map(|s| s.to_string()).collect(),
        person_note: None,
        decided_ago: decided_ago.into(),
    }
}

fn pending_history_app() -> Element {
    use rv2_kit::components::pending_decision_stack::{
        PendingDecisionStack, RequestKind, RequestStatus,
    };
    let items = vec![
        pending_item(
            "a",
            RequestKind::File,
            RequestStatus::Open,
            &["Deploy", "Notify", "Archive"],
            "",
        ),
        pending_item("b", RequestKind::Message, RequestStatus::Open, &[], ""),
        pending_item(
            "c",
            RequestKind::Tool,
            RequestStatus::Approved,
            &[],
            "4 min ago",
        ),
    ];
    rsx! {
        PendingDecisionStack { decision_items: items, run_subject: "Migration", is_running: false }
    }
}

#[test]
fn pending_stack_names_held_steps_pages_the_open_count_and_words_each_history_row() {
    let html = render(pending_history_app);
    assert!(html.contains("Holds 3 steps: Deploy, Notify and 1 more"));
    assert!(html.contains("Ask for changes"));
    assert!(html.contains("1 of 2"));
    assert!(html.contains("4 min ago"));
    assert!(html.contains("Approved"));
}

#[test]
fn pending_stack_edges_its_cards_from_a_token_with_a_dark_value() {
    let css = include_str!("../assets/pending-decision-stack.css");
    assert!(css.contains("[data-theme=\"dark\"] .kit-pds"));
    assert!(css.contains("--kit-pds-edge: color-mix"));
}

fn flowing_app() -> Element {
    rsx! {
        rv2_kit::motion::flowing_gradient_text::FlowingGradientText {
            text: "Build faster",
            emphasis_range: 6..12,
            replay_enabled: true,
            gradient_token: "accent",
        }
    }
}

#[test]
fn only_the_emphasised_span_carries_the_gradient_fill() {
    let html = render(flowing_app);
    assert_eq!(html.matches("kit-gradient-text__fill").count(), 1);
    assert!(html.contains("faster"));
}

#[test]
fn replay_control_has_a_dark_edge_and_a_touch_height_at_phone_width() {
    let css = include_str!("../assets/flowing-gradient-text.css");
    assert!(css.contains("[data-theme=\"dark\"] .kit-gradient-text__replay"));
    assert!(css.contains("min-height: 44px"));
    assert!(css.contains("overflow-wrap: normal"));
}

fn ready_app() -> Element {
    rsx! {
        rv2_kit::screens::assistant_ready_step::AssistantReadyStep {
            source_domains: vec!["example.com".to_string()],
            on_finish: move |_| {},
            on_edit: move |_| {},
        }
    }
}

fn ready_long_handover_app() -> Element {
    rsx! {
        rv2_kit::screens::assistant_ready_step::AssistantReadyStep {
            source_domains: vec!["example.com".to_string()],
            handover_to: "desk.route.nine@support.example.com/queue/priority/overflow",
            on_finish: move |_| {},
            on_edit: move |_| {},
        }
    }
}

#[test]
fn ready_summary_shows_each_default_value_in_full_beside_its_edit_control() {
    let html = render(ready_app);
    assert!(html.contains("nobody; it answers itself"));
    assert!(html.contains("example.com"));
    assert!(html.contains("aria-label=\"Edit hands over to\""));
}

#[test]
fn ready_long_handover_address_is_present_in_full() {
    let html = render(ready_long_handover_app);
    assert!(html.contains("desk.route.nine@support.example.com/queue/priority/overflow"));
}

#[test]
fn ready_preview_follows_the_open_dashboard_button_and_is_hidden_from_assistive_tech() {
    let html = render(ready_app);
    let button = html.find("Open dashboard").expect("button");
    let preview = html.find("kit-onb__preview-wrap").expect("preview");
    assert!(button < preview);
    assert!(html[preview..].contains("aria-hidden=\"true\""));
}

#[test]
fn ready_values_wrap_at_phone_width_and_the_summary_is_edged_in_dark() {
    let css = include_str!("../assets/assistant-ready-step.css");
    assert!(css.contains("overflow-wrap: anywhere"));
    assert!(css.contains("[data-theme=\"dark\"] .kit-rd"));
}

fn catalog_app() -> Element {
    use rv2_kit::blocks::integration_catalog::{CategoryOption, Integration, IntegrationCatalog};
    let integrations = vec![Integration {
        id: "slack".into(),
        name: "Slack".into(),
        vendor: "Slack".into(),
        description: "Team chat".into(),
        category_ids: vec!["chat".into()],
        connected: true,
        logo: rsx! { span {} },
        badges: vec![],
        error: None,
    }];
    rsx! {
        IntegrationCatalog {
            integrations,
            categories: vec![CategoryOption { id: "chat".into(), label: "Chat".into() }],
            featured_ids: vec!["slack".into()],
        }
    }
}

#[test]
fn catalog_counts_connected_tools_and_marks_the_selected_category() {
    let html = render(catalog_app);
    assert!(html.contains("1 connected"));
    assert!(html.contains("aria-pressed=\"true\""));
    assert!(html.contains("aria-label=\"Slack\""));
}

#[test]
fn catalog_category_strip_scrolls_alone_with_edge_cues_and_dark_card_edges() {
    let css = include_str!("../assets/integration-catalog.css");
    assert!(css.contains("overflow-x: auto"));
    assert!(css.contains("linear-gradient(to right, var(--kit-ground) 30%, transparent) left center / 24px 100% no-repeat local"));
    assert!(css.contains("[data-theme=\"dark\"] .kit-catalog"));
    assert!(css.contains("--kit-cat-edge: color-mix"));
}

fn selector_app() -> Element {
    use rv2_kit::components::model_selector::{ModelOption, ModelSelector};
    let options = vec![ModelOption {
        option_id: "fast".into(),
        option_name: "Fast model".into(),
        option_note: None,
        option_icon: None,
        speed_rank: Some(5),
        quality_rank: Some(2),
        cost_rank: Some(1),
        first_token_time: Some(0.4),
        price_per_million: Some(3.0),
    }];
    rsx! {
        ModelSelector { model_options: options, initial_open: true }
    }
}

#[test]
fn model_menu_scrolls_its_list_and_settings_above_a_fixed_footer_tray() {
    let html = render(selector_app);
    let body = html.find("kit-ms__body").expect("body");
    let list = html.find("kit-ms__list").expect("list");
    let tray = html.find("kit-ms__tray").expect("tray");
    assert!(body < list);
    assert!(list < tray);
    assert!(html[tray..].contains("First token"));
}

#[test]
fn model_menu_caps_its_height_and_edges_its_surfaces_in_dark() {
    let css = include_str!("../assets/model-selector.css");
    assert!(css.contains("max-height: min(560px"));
    assert!(css.contains("[data-theme=\"dark\"] .kit-ms,"));
    assert!(css.contains("--kit-ms-edge: color-mix"));
}

#[test]
fn waterfall_names_clamp_to_two_lines_and_the_phone_row_shows_time_beside_charge() {
    let css = include_str!("../assets/run-timing-waterfall.css");
    assert!(css.contains("-webkit-line-clamp: 2"));
    assert!(css.contains(".kit-wf__figure-time"));
    assert!(css.contains("[data-theme=\"dark\"] .kit-wf"));
}

#[test]
fn exchange_diagram_phone_edge_cue_is_a_scroll_cover_and_its_lifelines_are_edged_in_dark() {
    let css = include_str!("../assets/exchange-diagram.css");
    assert!(css.contains(
        "linear-gradient(to right, var(--kit-surface) 30%, transparent) left center / 24px 100% no-repeat local"
    ));
    assert!(!css.contains("mask-image: linear-gradient(to right"));
    assert!(css.contains("--kit-agsq-edge: color-mix"));
}

const TCN_CSS: &str = include_str!("../assets/tool-call-network.css");

fn tcn_narrow_block() -> &'static str {
    let rest = &TCN_CSS[TCN_CSS
        .find("@container (max-width: 420px)")
        .expect("narrow block")..];
    &rest[..rest.find("@media").unwrap_or(rest.len())]
}

fn tcn_dark_block() -> &'static str {
    let rest = &TCN_CSS[TCN_CSS
        .find("[data-theme=\"dark\"] .kit-tcn,")
        .expect("dark block")..];
    &rest[..=rest.find('}').expect("dark block end")]
}

fn tcn_narrow_app() -> Element {
    use rv2_kit::agents::tool_call_network::{
        Condition, Entity, Exchange, ExchangeResult, NodeRole, ToolCallNetwork,
    };
    let ent = |id: &str, name: &str, role: NodeRole, condition: Condition, centre: bool| Entity {
        id: id.into(),
        name: name.into(),
        node_role: role,
        compact_label: None,
        glyph: None,
        summary_line: None,
        condition,
        activity: None,
        spend: Some(0.05),
        is_centre: centre,
    };
    let exchange = |id: &str, from: &str, to: &str, result: ExchangeResult| Exchange {
        id: id.into(),
        from_id: from.into(),
        to_id: to.into(),
        sent_at_ms: 1_000_000,
        result,
        caption: None,
        latency_ms: Some(900),
    };
    let entities = vec![
        ent(
            "orchestrator",
            "Orchestrator",
            NodeRole::Agent,
            Condition::Working,
            true,
        ),
        ent(
            "researcher",
            "Researcher",
            NodeRole::Agent,
            Condition::Working,
            false,
        ),
        ent(
            "analyst",
            "Analyst",
            NodeRole::Agent,
            Condition::Waiting,
            false,
        ),
        ent("coder", "Coder", NodeRole::Agent, Condition::Idle, false),
        ent(
            "search",
            "Web search",
            NodeRole::Tool,
            Condition::Idle,
            false,
        ),
        ent(
            "database",
            "Database",
            NodeRole::Tool,
            Condition::Error,
            false,
        ),
        ent("slack", "Slack", NodeRole::Tool, Condition::Done, false),
        ent("you", "You", NodeRole::User, Condition::Idle, false),
    ];
    let links = [
        ("orchestrator", "researcher"),
        ("orchestrator", "analyst"),
        ("orchestrator", "coder"),
        ("orchestrator", "you"),
        ("researcher", "search"),
        ("analyst", "database"),
        ("coder", "slack"),
    ]
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .to_vec();
    let exchanges = vec![
        exchange("x1", "orchestrator", "researcher", ExchangeResult::Ok),
        exchange("x2", "analyst", "you", ExchangeResult::Pending),
        exchange("x3", "analyst", "database", ExchangeResult::Error),
    ];
    rsx! {
        ToolCallNetwork {
            entities,
            links,
            exchanges,
            clock_now_ms: Some(1_000_000),
        }
    }
}

#[test]
fn narrow_canvas_keeps_both_rings_and_one_link_per_linked_pair() {
    let html = render(tcn_narrow_app);
    let layer = html
        .split("kit-tcn__links--narrow")
        .nth(1)
        .expect("narrow link layer");
    let layer = layer.split("</svg>").next().expect("narrow layer end");
    // Seven declared links, plus the analyst-to-person pair that exchange x2 adds.
    assert_eq!(layer.matches("<line").count(), 8);
    assert!(
        html.contains("kit-tcn__sr"),
        "the text list stays in the DOM"
    );
}

#[test]
fn every_node_carries_a_narrow_position_beside_its_wide_one() {
    let html = render(tcn_narrow_app);
    assert_eq!(html.matches("--kit-tcn-nx:").count(), 8);
    assert_eq!(html.matches("--kit-tcn-x:").count(), 8);
}

#[test]
fn narrow_canvas_is_taller_than_wide() {
    assert!(tcn_narrow_block().contains("aspect-ratio: 1 / 1.44;"));
}

#[test]
fn narrow_rings_are_ellipses_drawn_by_the_canvas_background() {
    assert_eq!(
        tcn_narrow_block()
            .matches("radial-gradient(ellipse closest-side")
            .count(),
        2
    );
}

#[test]
fn narrow_node_positions_are_clamped_inside_the_canvas() {
    let block = tcn_narrow_block();
    assert!(block.contains(
        "left: clamp(calc(var(--kit-tcn-node-w) / 2), var(--kit-tcn-nx), calc(100% - var(--kit-tcn-node-w) / 2));"
    ));
    assert!(block.contains(
        "top: clamp(calc(var(--kit-tcn-node-h) / 2), var(--kit-tcn-ny), calc(100% - var(--kit-tcn-node-h) / 2));"
    ));
}

#[test]
fn every_exchange_kind_renders_its_own_pulse_kind() {
    let html = render(tcn_narrow_app);
    for kind in ["request", "reply", "waiting", "error"] {
        assert!(html.contains(&format!("data-kind=\"{kind}\"")), "{kind}");
    }
}

#[test]
fn done_node_renders_a_done_badge_with_its_text() {
    let html = render(tcn_narrow_app);
    assert!(html.contains("kit-tcn__badge\" aria-hidden=\"true\">Done<"));
}

#[test]
fn narrow_card_is_a_bottom_sheet_that_scrolls_inside_itself() {
    let block = tcn_narrow_block();
    let card = &block[block.find(".kit-tcn__card {").expect("narrow card rule")..];
    let card = &card[..card.find('}').expect("card rule end")];
    assert!(card.contains("max-height: 50vh"));
    assert!(card.contains("overflow-y: auto"));
    assert!(card.contains("border-radius: var(--kit-radius-card) var(--kit-radius-card) 0 0"));
}

#[test]
fn narrow_labels_wrap_at_word_boundaries_instead_of_truncating() {
    let block = tcn_narrow_block();
    assert!(block.contains("text-overflow: clip"));
    assert!(block.contains("overflow-wrap: normal"));
    assert!(!block.contains("overflow-wrap: anywhere"));
}

#[test]
fn narrow_header_drops_no_counts_and_its_chips_wrap() {
    assert!(!tcn_narrow_block().contains(".kit-tcn__stat"));
    assert!(TCN_CSS.contains("flex-wrap: wrap;"));
}

#[test]
fn dark_theme_overrides_set_the_link_node_badge_and_centre_tokens() {
    let dark = tcn_dark_block();
    for token in [
        "--kit-tcn-link:",
        "--kit-tcn-node-bg:",
        "--kit-tcn-node-line:",
        "--kit-tcn-warn-ink:",
        "--kit-tcn-fault-ink:",
        "--kit-tcn-ok-ink:",
        "--kit-tcn-centre:",
    ] {
        assert!(dark.contains(token), "{token}");
    }
}

#[test]
fn dark_idle_link_is_ink_mixed_against_the_canvas_ground() {
    assert!(
        tcn_dark_block()
            .contains("--kit-tcn-link: color-mix(in srgb, var(--kit-ink) 34%, var(--kit-ground));")
    );
}

#[test]
fn each_exchange_kind_has_its_own_glow_token_and_shape() {
    for kind in ["request", "reply", "waiting", "error"] {
        assert!(
            TCN_CSS.contains(&format!("--kit-tcn-glow-{kind}:")),
            "{kind}"
        );
    }
    for kind in ["reply", "waiting", "error"] {
        assert!(
            TCN_CSS.contains(&format!(".kit-tcn__pulse[data-kind=\"{kind}\"]")),
            "{kind}"
        );
    }
}

#[test]
fn centre_glow_is_a_canvas_gradient_token_in_both_themes() {
    assert!(TCN_CSS.contains("radial-gradient(ellipse at 50% 50%, var(--kit-tcn-centre)"));
    assert!(TCN_CSS.contains("--kit-tcn-centre: color-mix"));
    assert!(tcn_dark_block().contains("--kit-tcn-centre:"));
}

#[test]
fn tool_call_network_stylesheet_declares_no_literal_colour() {
    assert!(!TCN_CSS.contains('#'));
    assert!(!TCN_CSS.contains("rgb("));
    assert!(!TCN_CSS.contains("hsl("));
}

fn trail_app() -> Element {
    use rv2_kit::components::working_trail_panel::{TrailSource, TrailStep, WorkingTrailPanel};
    let sources = (1..=4)
        .map(|n| TrailSource {
            source_label: format!("site{n}.example"),
            source_href: None,
            source_mark: None,
        })
        .collect();
    let steps = vec![
        TrailStep::Search {
            query_label: "Pricing change".into(),
            sources,
            hidden_source_count: 1,
        },
        TrailStep::Thinking {
            text: "Compare the two plans".into(),
        },
    ];
    rsx! {
        WorkingTrailPanel { trail_steps: steps, step_pause: 0 }
    }
}

#[test]
fn trail_more_control_sits_in_the_chip_flow_and_names_the_hidden_count() {
    let html = render(trail_app);
    let flow = html.find("kit-trail__flow").expect("flow");
    let more = html.find("1 more source").expect("more control");
    assert!(flow < more);
    assert!(html.contains("Compare the two plans"));
}

#[test]
fn trail_text_wraps_at_word_boundaries_on_phone_and_its_rail_is_edged_in_dark() {
    let css = include_str!("../assets/working-trail-panel.css");
    assert!(css.contains(".kit-trail__text, .kit-trail__query { overflow-wrap: break-word; }"));
    assert!(css.contains("[data-theme=\"dark\"] .kit-trail,"));
    assert!(css.contains("--kit-trail-edge: color-mix"));
}

const WORKSPACE_CHAT_CSS: &str = include_str!("../assets/workspace-chat.css");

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
