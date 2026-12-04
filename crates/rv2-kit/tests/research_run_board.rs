use dioxus::prelude::*;
use rv2_kit::components::research_run_board::{
    AgentInfo, Geom, ListMove, ResearchRunBoard, RunStatus, Section, SectionStatus, Source,
    SourceStatus, activity_word, citation_count, clock_label, connector_path, connector_target,
    list_target, mark_slot, sections_written, source_option_label, transition_text, word_total,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn source(id: &str, title: &str, status: SourceStatus) -> Source {
    Source {
        id: id.into(),
        title: title.into(),
        domain: format!("{id}.example"),
        status,
        ..Source::default()
    }
}

fn section(id: &str, title: &str, status: SectionStatus) -> Section {
    Section {
        id: id.into(),
        title: title.into(),
        status,
        ..Section::default()
    }
}

fn agent() -> AgentInfo {
    AgentInfo {
        id: "research-assistant".into(),
        name: "Research assistant".into(),
        model: Some("Model A".into()),
        logo: None,
    }
}

/// Eight sources and five sections: the spec's gallery run, in this test's words.
fn run_sources() -> Vec<Source> {
    let mut list = vec![
        source("billing", "Billing overview", SourceStatus::Read),
        source("plans", "Plan comparison notes", SourceStatus::Read),
        source("credits", "Usage credits explainer", SourceStatus::Read),
        source("seats", "Team seat changes", SourceStatus::Reading),
        source("overage", "Overage policy", SourceStatus::Queued),
        source(
            "enterprise",
            "Enterprise pricing page",
            SourceStatus::Queued,
        ),
        source("analyst", "Analyst note on bundling", SourceStatus::Queued),
        source(
            "archive",
            "Archived pricing snapshot",
            SourceStatus::Skipped,
        ),
    ];
    list[0].section_ids = vec!["plan-structures".into()];
    list[3].section_ids = vec!["limits".into()];
    list[3].quote = Some("Seat counts now reset at the start of each billing cycle.".into());
    list
}

fn run_sections() -> Vec<Section> {
    let mut plan = section(
        "plan-structures",
        "Plan structures in use",
        SectionStatus::Done,
    );
    plan.words = Some(412);
    plan.cite_ids = vec!["billing".into(), "plans".into(), "credits".into()];
    let mut limits = section("limits", "How limits are priced", SectionStatus::Writing);
    limits.words = Some(96);
    limits.cite_ids = vec!["credits".into(), "seats".into()];
    limits.summary = Some("Limits follow the seat count, with credits as overflow.".into());
    let overage = section("overage", "Overage terms", SectionStatus::Queued);
    let bundling = section("bundling", "Bundling trends", SectionStatus::Queued);
    let mut next = section("next", "What to watch next", SectionStatus::Queued);
    next.deeper = true;
    vec![plan, limits, overage, bundling, next]
}

fn board_with(status: RunStatus) -> String {
    match status {
        RunStatus::Running => render(running_app),
        RunStatus::Done => render(done_app),
        RunStatus::Stopped => render(stopped_app),
    }
}

fn running_app() -> Element {
    rsx! {
        ResearchRunBoard {
            question: "How are seat-based pricing tools changing their usage limits?",
            sources: run_sources(),
            sections: run_sections(),
            agent: agent(),
            elapsed_seconds: 754_u64,
            on_stop: |_: ()| {},
            on_deeper: |_: String| {},
        }
    }
}

fn done_app() -> Element {
    rsx! {
        ResearchRunBoard {
            question: "How are seat-based pricing tools changing their usage limits?",
            sources: run_sources(),
            sections: run_sections(),
            agent: agent(),
            elapsed_seconds: 754_u64,
            status: RunStatus::Done,
            on_stop: |_: ()| {},
            on_open: |_: ()| {},
        }
    }
}

fn stopped_app() -> Element {
    rsx! {
        ResearchRunBoard {
            question: "How are seat-based pricing tools changing their usage limits?",
            sources: run_sources(),
            sections: run_sections(),
            agent: agent(),
            elapsed_seconds: 754_u64,
            status: RunStatus::Stopped,
            on_stop: |_: ()| {},
            on_deeper: |_: String| {},
        }
    }
}

#[test]
fn connector_joins_reading_source_to_first_unfinished_section() {
    let target = connector_target(&run_sources(), &run_sections(), RunStatus::Running);
    assert_eq!(target, Some((3, 1)));
}

#[test]
fn skipped_source_never_feeds_the_connector() {
    let mut list = run_sources();
    list[7].status = SourceStatus::Reading;
    list[3].status = SourceStatus::Read;
    let target = connector_target(&list, &run_sections(), RunStatus::Running);
    assert_eq!(target, Some((7, 1)));
    list[7].status = SourceStatus::Skipped;
    assert_eq!(
        connector_target(&list, &run_sections(), RunStatus::Running),
        None
    );
}

#[test]
fn no_connector_once_done_or_stopped() {
    assert_eq!(
        connector_target(&run_sources(), &run_sections(), RunStatus::Done),
        None
    );
    assert_eq!(
        connector_target(&run_sources(), &run_sections(), RunStatus::Stopped),
        None
    );
}

#[test]
fn running_board_draws_connector_with_its_ends_in_data_attributes() {
    let html = board_with(RunStatus::Running);
    assert!(html.contains("kit-rrb__connector"));
    assert!(html.contains("data-from=\"3\""));
    assert!(html.contains("data-to=\"1\""));
}

#[test]
fn done_board_shows_ready_and_open_action_without_stop_or_connector() {
    let html = board_with(RunStatus::Done);
    assert!(html.contains("Ready"));
    assert!(html.contains("Open report"));
    assert!(!html.contains("kit-rrb__stop"));
    assert!(!html.contains("kit-rrb__connector"));
    assert!(!html.contains("kit-rrb__live"));
    assert!(!html.contains("is-writing"));
}

#[test]
fn stopped_board_shows_stopped_and_no_stop_control() {
    let html = board_with(RunStatus::Stopped);
    assert!(html.contains("Stopped"));
    assert!(!html.contains("kit-rrb__stop\""));
    assert!(!html.contains("kit-rrb__connector"));
    assert!(!html.contains("Open report"));
}

#[test]
fn running_board_shows_stop_control_and_clock() {
    let html = board_with(RunStatus::Running);
    assert!(html.contains("kit-rrb__stop"));
    assert!(html.contains("12:34"));
    assert!(!html.contains("Open report"));
}

#[test]
fn footer_counts_sections_written_and_citations() {
    let html = board_with(RunStatus::Running);
    assert!(html.contains("1 of 5 sections written"));
    assert_eq!(sections_written(&run_sections()), 1);
    assert_eq!(citation_count(&run_sources(), &run_sections()), 3);
    assert_eq!(word_total(&run_sections()), 508);
}

#[test]
fn source_list_is_a_single_select_listbox_of_eight_named_options() {
    let html = board_with(RunStatus::Running);
    assert!(html.contains("role=\"listbox\""));
    assert_eq!(html.matches("role=\"option\"").count(), 8);
    assert!(html.contains("aria-label=\"Billing overview, billing.example, read\""));
    assert!(html.contains("aria-label=\"Team seat changes, seats.example, reading\""));
    assert!(html.contains("aria-label=\"Archived pricing snapshot, archive.example, skipped\""));
}

#[test]
fn roving_focus_gives_one_tab_stop_inside_the_list() {
    let html = board_with(RunStatus::Running);
    assert_eq!(html.matches("tabindex=\"0\"").count(), 1);
    assert_eq!(html.matches("tabindex=\"-1\"").count(), 7);
}

#[test]
fn region_is_named_from_the_question() {
    let html = board_with(RunStatus::Running);
    assert!(html.contains(
        "aria-label=\"Deep research: How are seat-based pricing tools changing their usage limits?\""
    ));
}

#[test]
fn dig_deeper_offered_on_every_unfinished_section_only() {
    let html = board_with(RunStatus::Running);
    assert_eq!(html.matches("aria-label=\"Dig deeper into").count(), 4);
    assert!(!html.contains("Dig deeper into Plan structures in use"));
    assert_eq!(html.matches("kit-rrb__tag-deeper").count(), 1);
}

#[test]
fn dig_deeper_absent_without_handler() {
    fn app() -> Element {
        rsx! { ResearchRunBoard { question: "q", sources: run_sources(), sections: run_sections(), agent: agent(), elapsed_seconds: 0_u64 } }
    }
    assert!(!render(app).contains("aria-label=\"Dig deeper into"));
}

#[test]
fn writing_section_shows_turning_indicator_and_word_count() {
    let html = board_with(RunStatus::Running);
    assert!(html.contains("is-writing"));
    assert!(html.contains("96 words"));
    assert!(html.contains("Waiting to be written."));
}

#[test]
fn done_section_carries_its_completed_mark_and_word() {
    let html = board_with(RunStatus::Running);
    assert!(html.contains("is-done"));
    assert!(html.contains("412 words"));
}

#[test]
fn empty_run_shows_waiting_notes_and_zero_of_zero() {
    fn app() -> Element {
        rsx! { ResearchRunBoard { question: "q", sources: vec![], sections: vec![], agent: agent(), elapsed_seconds: 0_u64 } }
    }
    let html = render(app);
    assert!(html.contains("No sources yet."));
    assert!(html.contains("Waiting for the first section."));
    assert!(html.contains("0 of 0 sections written"));
}

#[test]
fn model_tag_renders_when_given() {
    let html = board_with(RunStatus::Running);
    assert!(html.contains("Model A"));
    assert!(html.contains("Research assistant"));
}

#[test]
fn expanded_card_absent_at_rest() {
    let html = board_with(RunStatus::Running);
    assert!(!html.contains("kit-rrb__peek"));
}

#[test]
fn source_option_label_names_title_domain_and_state() {
    let src = source("x", "Overage policy", SourceStatus::Queued);
    assert_eq!(
        source_option_label(&src),
        "Overage policy, x.example, queued"
    );
}

#[test]
fn live_text_announces_transitions_not_counts() {
    assert_eq!(
        transition_text(RunStatus::Running, &run_sources(), &run_sections()),
        "Reading Team seat changes."
    );
    let mut sources = run_sources();
    sources[3].status = SourceStatus::Read;
    assert_eq!(
        transition_text(RunStatus::Running, &sources, &run_sections()),
        "Writing How limits are priced."
    );
    assert_eq!(
        transition_text(RunStatus::Done, &sources, &run_sections()),
        "Report complete, 1 sections written."
    );
}

#[test]
fn activity_word_follows_reading_then_writing() {
    assert_eq!(
        activity_word(RunStatus::Running, &run_sources(), &run_sections()),
        "Reading"
    );
    let mut sources = run_sources();
    sources[3].status = SourceStatus::Read;
    assert_eq!(
        activity_word(RunStatus::Running, &sources, &run_sections()),
        "Writing"
    );
    assert_eq!(
        activity_word(RunStatus::Done, &sources, &run_sections()),
        "Done"
    );
    assert_eq!(
        activity_word(RunStatus::Stopped, &sources, &run_sections()),
        "Stopped"
    );
}

#[test]
fn arrow_home_end_move_within_bounds() {
    assert_eq!(list_target(0, 8, ListMove::Next), Some(1));
    assert_eq!(list_target(0, 8, ListMove::Previous), Some(0));
    assert_eq!(list_target(7, 8, ListMove::Next), Some(7));
    assert_eq!(list_target(3, 8, ListMove::First), Some(0));
    assert_eq!(list_target(3, 8, ListMove::Last), Some(7));
    assert_eq!(list_target(0, 0, ListMove::Next), None);
}

#[test]
fn clock_reads_minutes_then_hours() {
    assert_eq!(clock_label(754), "12:34");
    assert_eq!(clock_label(7), "0:07");
    assert_eq!(clock_label(3725), "1:02:05");
}

#[test]
fn connector_bends_twice_through_the_midpoint() {
    let path = connector_path(Geom {
        x1: 0.0,
        y1: 10.0,
        x2: 200.0,
        y2: 90.0,
    });
    assert_eq!(path, "M 0 10 H 100 V 90 H 200");
}

#[test]
fn identity_mark_slot_is_deterministic_and_in_range() {
    let slot = mark_slot("research-assistant");
    assert!((1..=6).contains(&slot));
    assert_eq!(slot, mark_slot("research-assistant"));
}

#[test]
fn source_rows_carry_their_status_word_as_data() {
    let html = board_with(RunStatus::Running);
    assert!(html.contains("data-status=\"skipped\""));
    assert!(html.contains("data-status=\"read\""));
}
