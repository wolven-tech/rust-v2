use crate::common::{count, render, rule_body};
use dioxus::prelude::*;
use rv2_kit::components::source_linked_answer::{
    Reference, Segment, Segment as CitedSegment, SourceLinkedAnswer, citing_text, mark_passage,
};

fn reference(id: &str, headline: &str, passage: Option<&str>) -> Reference {
    Reference {
        ref_id: id.into(),
        headline: headline.into(),
        origin_site: "example.com".into(),
        link_target: None,
        published_on: Some("2 Oct 2026".into()),
        passage: passage.map(Into::into),
        exact_phrase: None,
        leading_mark: None,
    }
}

fn segment(text: &str, cited: &[&str], starts_paragraph: bool) -> Segment {
    Segment {
        text: text.into(),
        cited_ids: cited.iter().map(|id| (*id).into()).collect(),
        starts_paragraph,
    }
}

#[test]
fn marked_passage_keeps_only_words_shared_with_the_citing_sentence() {
    let runs = mark_passage(
        "We now target June, pending the partner review.",
        "The launch moved to June after the partner review.",
        None,
    );
    let marked: Vec<&str> = runs
        .iter()
        .filter(|(_, flagged)| *flagged)
        .map(|(text, _)| text.trim())
        .collect();
    assert_eq!(marked, vec!["June,", "partner review."]);
}

#[test]
fn explicit_exact_phrase_is_the_only_marked_text() {
    let runs = mark_passage(
        "We now target June, pending the partner review.",
        "The launch moved to June after the partner review.",
        Some("target June"),
    );
    let marked: Vec<&str> = runs
        .iter()
        .filter(|(_, flagged)| *flagged)
        .map(|(text, _)| text.as_str())
        .collect();
    assert_eq!(marked, vec!["target June"]);
}

#[test]
fn source_is_quoted_by_every_sentence_that_cites_it() {
    let segments = vec![
        segment("First claim.", &["a"], true),
        segment("Unrelated.", &["b"], false),
        segment("Second claim.", &["a"], false),
    ];
    assert_eq!(citing_text(&segments, "a"), "First claim. Second claim.");
}

#[test]
fn source_linked_answer_at_rest_opens_first_preview_with_matched_words_marked() {
    fn app() -> Element {
        let refs = vec![
            reference(
                "r1",
                "Launch schedule",
                Some("We now target June, pending the partner review."),
            ),
            reference("r2", "Pricing FAQ", None),
        ];
        rsx! {
            SourceLinkedAnswer {
                answer_segments: vec![segment("The launch moved to June after the partner review.", &["r1"], true)],
                reference_list: refs,
                pages_consulted: 6,
                start_open_ref: Some("r1".to_string()),
                on_open_request: move |_| {},
                trailing_action_text: Some("Open all sources".to_string()),
            }
        }
    }
    let html = render(app);
    assert_eq!(count(&html, "class=\"kit-sla__preview\""), 1);
    assert!(html.contains("June,</mark>"));
    assert!(html.contains("Copy passage"));
    assert!(html.contains("Open reference"));
    assert!(html.contains("2 Oct 2026"));
    assert!(html.contains("role=\"status\""));
}

#[test]
fn source_linked_answer_without_open_preview_removes_the_region_but_keeps_status() {
    fn app() -> Element {
        rsx! {
            SourceLinkedAnswer {
                answer_segments: vec![segment("A claim.", &["r1"], true)],
                reference_list: vec![reference("r1", "Only source", Some("A passage."))],
            }
        }
    }
    let html = render(app);
    assert_eq!(count(&html, "class=\"kit-sla__preview\""), 0);
    assert!(html.contains("role=\"status\""));
}

#[test]
fn answer_with_two_paragraph_flags_renders_two_paragraphs() {
    fn app() -> Element {
        rsx! {
            SourceLinkedAnswer {
                answer_segments: vec![
                    segment("One.", &[], true),
                    segment("Two.", &[], false),
                    segment("Three.", &[], true),
                ],
                reference_list: vec![],
            }
        }
    }
    let html = render(app);
    assert_eq!(count(&html, "class=\"kit-sla__para\""), 2);
}

#[test]
fn segment_citing_two_ids_renders_both_markers_after_its_last_word() {
    fn app() -> Element {
        rsx! {
            SourceLinkedAnswer {
                answer_segments: vec![segment("Pricing holds for Team.", &["r2", "r1"], true)],
                reference_list: vec![reference("r1", "First", None), reference("r2", "Second", None)],
            }
        }
    }
    let html = render(app);
    assert_eq!(count(&html, "class=\"kit-sla__marker\""), 2);
    let tail = html.find("class=\"kit-sla__tail\"").expect("tail span");
    let first_marker = html.find("class=\"kit-sla__marker\"").expect("marker");
    assert!(tail < first_marker);
}

#[test]
fn citation_to_unknown_reference_renders_no_marker() {
    fn app() -> Element {
        rsx! {
            SourceLinkedAnswer {
                answer_segments: vec![segment("Orphan citation.", &["missing"], true)],
                reference_list: vec![reference("r1", "Known", None)],
            }
        }
    }
    let html = render(app);
    assert_eq!(count(&html, "class=\"kit-sla__marker\""), 0);
}

#[test]
fn answer_card_sets_no_height_and_no_overflow_clip() {
    let css = include_str!("../../assets/source-linked-answer.css");
    let body = rule_body(css, ".kit-sla {");
    let fixed = body.split(';').map(str::trim).any(|decl| {
        decl.starts_with("height:")
            || decl.starts_with("max-height:")
            || decl.starts_with("overflow")
    });
    assert!(!fixed, "{body}");
}

#[test]
fn phone_footer_gives_the_status_line_its_own_row() {
    let css = include_str!("../../assets/source-linked-answer.css");
    assert!(css.contains(".kit-sla__status { flex: 1 1 100%; }"));
    assert!(css.contains(".kit-sla__foot { flex-wrap: wrap; }"));
}

#[test]
fn passage_marks_shared_words_and_exact_phrase_wins() {
    let runs = mark_passage(
        "Quarterly revenue grew sharply",
        "revenue grew last quarter",
        None,
    );
    assert!(
        runs.iter()
            .any(|(text, flagged)| *flagged && text.contains("revenue"))
    );
    let exact = mark_passage("alpha beta gamma", "unrelated", Some("beta gamma"));
    assert_eq!(exact.iter().filter(|(_, flagged)| *flagged).count(), 1);
    assert_eq!(exact[1].0, "beta gamma");
}

#[test]
fn citing_text_joins_segments_that_cite_the_reference() {
    let segments = vec![
        CitedSegment {
            text: "First.".into(),
            cited_ids: vec!["b".into()],
            starts_paragraph: false,
        },
        CitedSegment {
            text: "Other.".into(),
            cited_ids: vec!["a".into()],
            starts_paragraph: false,
        },
    ];
    assert_eq!(citing_text(&segments, "b"), "First.");
}
