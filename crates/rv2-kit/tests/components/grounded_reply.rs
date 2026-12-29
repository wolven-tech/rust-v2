use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::grounded_reply::{Block, Inline, parse_answer, take_words, valid_cites};

#[test]
fn answer_grammar_parses_paragraphs_items_emphasis_and_citations() {
    let blocks = parse_answer("Revenue rose **12%** [1,2].\n\nNext step [3]\n- first item [1]");
    assert_eq!(blocks.len(), 3);
    match &blocks[0] {
        Block::Paragraph(runs) => {
            assert!(runs.contains(&Inline::Strong("12%".into())));
            assert!(runs.contains(&Inline::Cite(vec![1, 2])));
        }
        other => panic!("expected paragraph, got {other:?}"),
    }
    assert!(matches!(blocks[2], Block::ListItem(_)));
}

#[test]
fn reveal_takes_whole_words_and_missing_citations_drop() {
    assert_eq!(take_words("one two three", 2), "one two");
    assert_eq!(take_words("one two", 5), "one two");
    assert_eq!(valid_cites(&[1, 4, 0], 3), vec![1]);
}

#[test]
fn grounded_reply_renders_markers_for_existing_sources_only() {
    fn app() -> Element {
        rsx! {
            rv2_kit::components::grounded_reply::GroundedReply {
                heading_text: "Q",
                source_entries: vec![rv2_kit::components::grounded_reply::SourceEntry {
                    entry_id: "a".into(),
                    chip_text: "Report".into(),
                    link_target: None,
                    leading_mark: None,
                    snippet: None,
                }],
                answer_text: "Fact [1] and fake [9].",
                reveal_animated: false,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("Source 1: Report"));
    assert!(!html.contains("Source 9"));
}

#[test]
fn a_source_cited_twice_gets_two_distinct_marker_ids() {
    fn app() -> Element {
        rsx! {
            rv2_kit::components::grounded_reply::GroundedReply {
                heading_text: "Q",
                source_entries: vec![rv2_kit::components::grounded_reply::SourceEntry {
                    entry_id: "a".into(),
                    chip_text: "Report".into(),
                    link_target: None,
                    leading_mark: None,
                    snippet: None,
                }],
                answer_text: "First [1] and again [1].\n\nLater [1].",
                reveal_animated: false,
            }
        }
    }
    let html = render(app);
    let ids: Vec<&str> = html
        .split("id=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .filter(|id| id.contains("-cite-"))
        .collect();
    assert_eq!(ids.len(), 3, "{ids:?}");
    let mut unique = ids.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), ids.len(), "{ids:?}");
}
