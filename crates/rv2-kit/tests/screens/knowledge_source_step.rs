use crate::common::render;
use crate::domains;
use dioxus::prelude::*;
use rv2_kit::screens::knowledge_source_step::{
    KnowledgeSourceStep, PreviewSource, SourceStatus, can_continue as knowledge_can_continue,
    clean_domain, count_line, split_entries, step_state,
};

fn knowledge_at_rest() -> Element {
    rsx! {
        KnowledgeSourceStep {
            default_domains: vec!["harbor-lane.com".to_string()],
            on_continue: move |_: Vec<String>| {},
            account_email: "ana@harbor-lane.com",
            on_logout: move |_| {},
        }
    }
}

#[test]
fn knowledge_step_at_rest_holds_one_question_one_chip_field_and_continue() {
    let html = render(knowledge_at_rest);
    assert_eq!(html.matches("kit-src__input").count(), 1, "{html}");
    assert_eq!(html.matches("kit-src__chip\"").count(), 1, "{html}");
    assert_eq!(html.matches("<input").count(), 1, "{html}");
    assert_eq!(html.matches("aria-label=\"Continue\"").count(), 1, "{html}");
    assert!(!html.contains(">Continue<"), "{html}");
    assert!(!html.contains("kit-src__hint\""), "{html}");
    assert!(html.contains("ana@harbor-lane.com"), "{html}");
    assert!(html.contains("Log out"), "{html}");
    assert!(!html.contains("Back"), "{html}");
}

#[test]
fn knowledge_table_at_rest_has_one_domain_row_ready_and_skeleton_rows_below() {
    let html = render(knowledge_at_rest);
    assert_eq!(html.matches("kit-onb__pv-badge").count(), 1, "{html}");
    assert!(html.contains("data-status=\"ready\""), "{html}");
    assert!(html.contains("harbor-lane.com<"), "{html}");
    assert_eq!(html.matches("kit-onb__pv-skel-row").count(), 3, "{html}");
}

#[test]
fn knowledge_preview_card_is_not_in_a_loading_state_at_rest() {
    let html = render(knowledge_at_rest);
    assert!(!html.contains("data-loading=\"true\""), "{html}");
    assert!(html.contains("kit-onb__pv-heading"), "{html}");
    assert!(html.contains("Test chat"), "{html}");
}

#[test]
fn knowledge_preview_is_a_sketch_with_one_question_and_one_answer_bubble() {
    let html = render(knowledge_at_rest);
    assert!(html.contains("data-sketch=\"true\""), "{html}");
    assert_eq!(
        html.matches("kit-onb__pv-bubble--user").count(),
        1,
        "{html}"
    );
    assert_eq!(
        html.matches("kit-onb__pv-bubble--assistant").count(),
        1,
        "{html}"
    );
}

#[test]
fn next_status_cycles_queued_learning_ready() {
    use rv2_kit::screens::knowledge_source_step::{SourceStatus, next_status};
    assert_eq!(next_status(SourceStatus::Queued), SourceStatus::Learning);
    assert_eq!(next_status(SourceStatus::Learning), SourceStatus::Ready);
    assert_eq!(next_status(SourceStatus::Ready), SourceStatus::Queued);
}

#[test]
fn knowledge_step_without_entries_cannot_continue() {
    assert!(!knowledge_can_continue(&[]));
    assert!(knowledge_can_continue(&["harbor-lane.com".to_string()]));
}

#[test]
fn clean_domain_keeps_only_the_bare_host() {
    assert_eq!(
        clean_domain("https://www.Harbor-Lane.com/docs?x=1"),
        Some("harbor-lane.com".into())
    );
    assert_eq!(
        clean_domain("  help.example.org/a/b "),
        Some("help.example.org".into())
    );
    assert_eq!(clean_domain("localhost"), None);
    assert_eq!(clean_domain("bad domain.com"), None);
    assert_eq!(clean_domain("a..com"), None);
    assert_eq!(clean_domain("site.c1"), None);
}

#[test]
fn pasted_lists_split_on_commas_and_line_breaks() {
    assert_eq!(
        split_entries("a.com, b.com\nc.com"),
        domains(&["a.com", "b.com", "c.com"])
    );
    assert!(split_entries(" , \n").is_empty());
}

#[test]
fn knowledge_count_line_and_steps() {
    assert_eq!(count_line(0), "Add at least one website to continue.");
    assert_eq!(count_line(1), "1 website added.");
    assert_eq!(count_line(2), "2 websites added.");
    assert_eq!(step_state(1, 3), "done");
    assert_eq!(step_state(3, 3), "current");
    assert_eq!(step_state(4, 3), "upcoming");
    assert_eq!(SourceStatus::Learning.label(), "Learning");
    let _row = PreviewSource {
        domain: "a.com".into(),
        status: SourceStatus::Queued,
    };
}

fn knowledge_app() -> Element {
    rsx! {
        rv2_kit::screens::knowledge_source_step::KnowledgeSourceStep {
            default_domains: domains(&["harbor-lane.com"]),
            on_continue: move |_: Vec<String>| {},
        }
    }
}

#[test]
fn knowledge_step_renders_the_first_domain_chip_and_live_line() {
    let html = render(knowledge_app);
    assert!(html.contains("harbor-lane.com"), "{html}");
    assert!(html.contains("1 website added."), "{html}");
    assert!(
        html.contains("aria-hidden=\"true\""),
        "preview is hidden from assistive technology"
    );
    assert!(!html.contains("Back"), "no back control without on_back");
}

#[test]
fn pasted_lists_split_on_spaces_and_tabs_too() {
    assert_eq!(
        split_entries("c.com d.com\te.com"),
        domains(&["c.com", "d.com", "e.com"])
    );
}
