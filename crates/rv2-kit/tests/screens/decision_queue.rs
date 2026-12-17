use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::decision_queue::{
    AnswerRecord, AnswerValue, DecisionQueue, Request, RequestKind, RequestOption, answer_for,
    move_to_end, move_to_top, option_for_digit, row_label, step_index,
};

fn queue_request(id: &str, kind: RequestKind, answered: bool) -> Request {
    Request {
        id: id.into(),
        request_kind: kind,
        question_text: format!("Question {id}?"),
        context_text: Some("Context for the question.".into()),
        task_name: "Refund batch".into(),
        asked_at: "12 min ago".into(),
        is_unread: !answered,
        option_list: vec![
            RequestOption {
                id: "a".into(),
                entry_title: "Refund in full".into(),
                summary: Some("Customer keeps nothing".into()),
                is_recommended: true,
                advantages: vec!["Fast".into()],
                drawbacks: vec!["Costs more".into()],
                preview_text: None,
            },
            RequestOption {
                id: "b".into(),
                entry_title: "Partial refund".into(),
                summary: None,
                is_recommended: false,
                advantages: Vec::new(),
                drawbacks: Vec::new(),
                preview_text: None,
            },
        ],
        fact_rows: Vec::new(),
        suggested_answers: vec!["Yes, go ahead".into()],
        answer_record: answered.then(|| AnswerRecord {
            answer_text: "Refund in full".into(),
            answered_at: "5 min ago".into(),
            entry_label: None,
        }),
    }
}

#[test]
fn keys_step_and_clamp_at_both_ends() {
    assert_eq!(step_index(3, 0, -1), Some(0));
    assert_eq!(step_index(3, 2, 1), Some(2));
    assert_eq!(step_index(3, 1, 1), Some(2));
    assert_eq!(step_index(0, 0, 1), None);
}

#[test]
fn later_moves_to_the_end_and_reopen_to_the_top() {
    let order = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    assert_eq!(move_to_end(&order, "a"), vec!["b", "c", "a"]);
    assert_eq!(move_to_top(&order, "c"), vec!["c", "a", "b"]);
}

#[test]
fn digits_pick_options_by_position_and_ignore_out_of_range() {
    assert_eq!(option_for_digit('1', 2), Some(0));
    assert_eq!(option_for_digit('2', 2), Some(1));
    assert_eq!(option_for_digit('3', 2), None);
    assert_eq!(option_for_digit('0', 2), None);
    assert_eq!(option_for_digit('x', 2), None);
}

#[test]
fn each_request_kind_sends_its_own_answer_shape() {
    assert_eq!(
        answer_for(RequestKind::Pick, Some("b"), "", None),
        Some(AnswerValue::Option {
            option_id: "b".into()
        })
    );
    assert_eq!(
        answer_for(RequestKind::Approval, None, "", Some(false)),
        Some(AnswerValue::Decline)
    );
    assert_eq!(answer_for(RequestKind::Question, None, "   ", None), None);
    assert_eq!(
        answer_for(RequestKind::Question, None, " ship it ", None),
        Some(AnswerValue::Text {
            free_text: "ship it".into()
        })
    );
}

#[test]
fn artifact_tabs_index_past_the_last_tab_is_the_plus_control() {
    use rv2_kit::screens::decision_queue::artifact_tab_id;
    assert_eq!(artifact_tab_id("kit-dq-1", 0, 2), "kit-dq-1-art-0");
    assert_eq!(artifact_tab_id("kit-dq-1", 1, 2), "kit-dq-1-art-1");
    assert_eq!(artifact_tab_id("kit-dq-1", 2, 2), "kit-dq-1-art-add");
    assert_eq!(artifact_tab_id("kit-dq-1", 0, 0), "kit-dq-1-art-add");
}

fn runs_of(parts: &[(&str, bool)]) -> Vec<rv2_kit::screens::decision_queue::Run> {
    use rv2_kit::screens::decision_queue::Run;
    parts
        .iter()
        .map(|(text, bold)| Run {
            text: text.to_string(),
            bold: *bold,
            ..Run::default()
        })
        .collect()
}

#[test]
fn bold_on_a_middle_word_splits_only_that_word() {
    use rv2_kit::screens::decision_queue::{Mark, paragraph_text, toggle_mark};
    let plain = runs_of(&[("The quick fox", false)]);
    let bolded = toggle_mark(&plain, 4, 9, Mark::Bold);
    assert_eq!(
        bolded,
        runs_of(&[("The ", false), ("quick", true), (" fox", false)])
    );
    assert_eq!(toggle_mark(&bolded, 4, 9, Mark::Bold), plain);
    assert_eq!(paragraph_text(&bolded), "The quick fox");
}

#[test]
fn toggle_across_partly_bold_text_sets_the_whole_selection() {
    use rv2_kit::screens::decision_queue::{Mark, toggle_mark};
    let mixed = runs_of(&[("ab", true), ("cd", false)]);
    assert_eq!(
        toggle_mark(&mixed, 1, 3, Mark::Bold),
        runs_of(&[("abc", true), ("d", false)])
    );
}

#[test]
fn line_starts_turn_a_plain_paragraph_into_each_kind() {
    use rv2_kit::screens::decision_queue::{Paragraph, ParagraphKind, line_start};
    let typed = |text: &str| Paragraph::plain(text);
    assert_eq!(
        line_start(&typed("- item")),
        Some((ParagraphKind::Bullet, 2))
    );
    assert_eq!(
        line_start(&typed("* item")),
        Some((ParagraphKind::Bullet, 2))
    );
    assert_eq!(
        line_start(&typed("1. first")),
        Some((ParagraphKind::Numbered, 3))
    );
    assert_eq!(
        line_start(&typed("12. twelfth")),
        Some((ParagraphKind::Numbered, 4))
    );
    assert_eq!(
        line_start(&typed("[ ] task")),
        Some((ParagraphKind::Checklist { done: false }, 4))
    );
    assert_eq!(
        line_start(&typed("# Title")),
        Some((ParagraphKind::Heading, 2))
    );
    assert_eq!(line_start(&typed("-item")), None);
    assert_eq!(line_start(&typed("1 item")), None);
    assert_eq!(line_start(&typed("mid - line")), None);
}

#[test]
fn enter_splits_runs_and_keeps_list_kinds() {
    use rv2_kit::screens::decision_queue::{Paragraph, ParagraphKind, Run, split_paragraph};
    let bullet = Paragraph {
        kind: ParagraphKind::Bullet,
        runs: runs_of(&[("one two", false)]),
    };
    let (left, right) = split_paragraph(&bullet, 3);
    assert_eq!(left.runs, runs_of(&[("one", false)]));
    assert_eq!(right.runs, runs_of(&[(" two", false)]));
    assert_eq!(right.kind, ParagraphKind::Bullet);
    let done = Paragraph {
        kind: ParagraphKind::Checklist { done: true },
        runs: vec![Run {
            text: "ab".into(),
            ..Run::default()
        }],
    };
    assert_eq!(
        split_paragraph(&done, 2).1.kind,
        ParagraphKind::Checklist { done: false }
    );
}

#[test]
fn readback_and_markup_round_trip_marks_and_escape_values() {
    use rv2_kit::screens::decision_queue::{Run, parse_readback, runs_html};
    let runs = vec![
        Run {
            text: "a<b> & \"c\"".into(),
            bold: true,
            link: Some("https://example.com/?a=1&b=2".into()),
            ..Run::default()
        },
        Run {
            text: " tail".into(),
            italic: true,
            ..Run::default()
        },
    ];
    let html = runs_html(&runs);
    assert!(html.contains("a&lt;b&gt; &amp; &quot;c&quot;"));
    assert!(html.contains("data-href=\"https://example.com/?a=1&amp;b=2\""));
    assert!(html.contains("data-b=\"1\""));
    let message = "3\u{1e}3\u{1e}b\u{1f}bold text\u{1f}https://x.test\u{1e}\u{1f}plain\u{1f}\u{1e}i\u{1f} tail\u{1f}";
    let (start, end, parsed) = parse_readback(message).expect("readback parses");
    assert_eq!((start, end), (3, 3));
    assert_eq!(parsed.len(), 3);
    assert!(parsed[0].bold && parsed[0].link.as_deref() == Some("https://x.test"));
    assert_eq!(parsed[1].text, "plain");
    assert!(parsed[2].italic);
}

#[test]
fn numbered_paragraphs_count_within_their_run() {
    use rv2_kit::screens::decision_queue::{Paragraph, ParagraphKind, numbers};
    let numbered = |text: &str| Paragraph {
        kind: ParagraphKind::Numbered,
        runs: runs_of(&[(text, false)]),
    };
    let paragraphs = vec![
        numbered("a"),
        numbered("b"),
        Paragraph::plain("gap"),
        numbered("c"),
    ];
    assert_eq!(numbers(&paragraphs), vec![1, 2, 0, 1]);
}

#[test]
fn links_accept_only_web_addresses() {
    use rv2_kit::screens::decision_queue::normalise_link;
    assert_eq!(
        normalise_link("  https://example.com/a "),
        Some("https://example.com/a".to_string())
    );
    assert_eq!(
        normalise_link("http://x.test"),
        Some("http://x.test".to_string())
    );
    assert_eq!(normalise_link("javascript:alert(1)"), None);
    assert_eq!(normalise_link("https://"), None);
    assert_eq!(normalise_link("   "), None);
}

#[test]
fn row_label_names_kind_question_task_age_and_unread() {
    let open = queue_request("q1", RequestKind::Decision, false);
    assert_eq!(
        row_label(&open),
        "Decision, Question q1?, Refund batch, 12 min ago, unread"
    );
}

fn queue_open_app() -> Element {
    rsx! {
        DecisionQueue {
            request_list: vec![
                queue_request("q1", RequestKind::Decision, false),
                queue_request("q2", RequestKind::Question, false),
            ],
            running_count: 2,
        }
    }
}

fn queue_caught_up_app() -> Element {
    rsx! {
        DecisionQueue {
            request_list: vec![queue_request("q1", RequestKind::Approval, true)],
        }
    }
}

#[test]
fn queue_open_item_shows_its_answer_area_and_the_running_count() {
    let html = render(queue_open_app);
    assert!(html.contains("role=\"listbox\""));
    assert!(html.contains("Refund in full"));
    assert!(html.contains("Recommended"));
    assert!(html.contains("2 tasks still running"));
    assert!(html.contains("Later"));
}

#[test]
fn queue_with_only_answered_items_says_caught_up() {
    let html = render(queue_caught_up_app);
    assert!(html.contains("all caught up."));
    assert!(html.contains("Go to Thread"));
}
