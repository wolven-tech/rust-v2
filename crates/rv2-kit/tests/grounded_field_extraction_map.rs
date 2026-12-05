//! SSR renders and pure-logic checks for the grounded field extraction map. Filling over time, hover, focus,
//! keyboard and reduced motion are checked in the browser through the kit gallery.

use dioxus::prelude::*;
use rv2_kit::components::grounded_field_extraction_map::{
    DWELL_MS, DocumentSource, ExtractField, FILL_MS, GroundedFieldExtractionMap, PlaybackState,
    Reader, SourceDocument, Step, completion_line, count_label, curve_d, field_spans, found_count,
    next_step, quote_span, row_views, run_views, runs, step_delay, type_tone,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn field(
    id: &str,
    label: &str,
    kind: &str,
    value: Option<&str>,
    quote: Option<&str>,
) -> ExtractField {
    ExtractField {
        id: id.to_string(),
        label: label.to_string(),
        r#type: kind.to_string(),
        value: value.map(str::to_string),
        quote: quote.map(str::to_string),
    }
}

fn invoice() -> SourceDocument {
    SourceDocument {
        id: "inv".to_string(),
        title: "Invoice INV-20418: November retainer".to_string(),
        text: "Total due: $4,850.00 by 2026-12-15.\nPay the account ending 4471.".to_string(),
        source: Some(DocumentSource {
            kind: "inbox".to_string(),
            label: "Inbox".to_string(),
        }),
        meta: Some("billing@northwind.example · Nov 30".to_string()),
        fields: vec![
            field(
                "amount",
                "amount",
                "number",
                Some("4850.00"),
                Some("$4,850.00"),
            ),
            field(
                "due_date",
                "due_date",
                "date",
                Some("2026-12-15"),
                Some("2026-12-15"),
            ),
            field(
                "account",
                "account_last4",
                "string",
                Some("4471"),
                Some("account ending 4471"),
            ),
            field("po", "po_number", "string", Some("PO-7731"), None),
        ],
    }
}

fn chat() -> SourceDocument {
    SourceDocument {
        id: "chat".to_string(),
        title: "Order help".to_string(),
        text: "Hi, my order 88213 arrived cracked.".to_string(),
        source: None,
        meta: None,
        fields: vec![
            field(
                "order",
                "order_id",
                "string",
                Some("88213"),
                Some("order 88213"),
            ),
            field("issue", "issue", "enum", Some("damaged"), Some("cracked")),
        ],
    }
}

fn reader() -> Reader {
    Reader {
        id: "extractor".to_string(),
        name: "Field extractor".to_string(),
        subtitle: Some("Typed output".to_string()),
    }
}

fn state(counts: Vec<usize>) -> PlaybackState {
    PlaybackState {
        counts,
        doc: 0,
        filled: 0,
        paused: false,
        held: false,
        auto_play: true,
        reduced: false,
    }
}

#[test]
fn a_quote_must_match_the_text_exactly() {
    let text = "Total due: $4,850.00 by 2026-12-15.";
    assert_eq!(quote_span(text, Some("$4,850.00")), Some(11..20));
    assert_eq!(quote_span(text, Some("total due")), None);
    assert_eq!(quote_span(text, Some("$4,850.00  by")), None);
    assert_eq!(quote_span(text, Some("$4,850.00 ")), Some(11..21));
    assert_eq!(quote_span(text, None), None);
    assert_eq!(quote_span(text, Some("")), None);
}

#[test]
fn a_field_without_a_matched_quote_is_not_in_input_even_with_a_value() {
    let document = invoice();
    let spans = field_spans(&document);
    assert!(spans[0].is_some());
    assert!(spans[3].is_none());
    let rows = row_views(&document.fields, &spans, 4, None, "row-");
    let po = &rows[3];
    assert_eq!(po.state, "missing");
    assert_eq!(po.value, "Not in input");
    assert_eq!(po.aria, "po_number: not in input");
    assert!(!rows.iter().any(|row| row.value.contains("PO-7731")));
}

#[test]
fn a_matched_row_is_named_by_its_key_and_value() {
    let document = invoice();
    let spans = field_spans(&document);
    let rows = row_views(&document.fields, &spans, 2, None, "row-");
    assert_eq!(rows[1].state, "found");
    assert_eq!(rows[1].aria, "due_date: 2026-12-15");
    assert_eq!(rows[1].dom_id, "row-1");
    assert_eq!(rows[2].state, "pending");
    assert_eq!(rows[2].aria, "account_last4: reading");
}

#[test]
fn the_count_only_includes_revealed_matches() {
    let document = invoice();
    let spans = field_spans(&document);
    assert_eq!(found_count(&spans, 0), 0);
    assert_eq!(found_count(&spans, 2), 2);
    assert_eq!(found_count(&spans, 4), 3);
    assert_eq!(count_label(3, 4), "3/4 from input");
    assert_eq!(count_label(0, 0), "0/0 from input");
}

#[test]
fn runs_split_at_every_span_edge_and_record_their_fields() {
    let spans = vec![Some(0..3), Some(2..5), None];
    let split = runs("abcdefg", &spans);
    let texts: Vec<&str> = split.iter().map(|run| run.text.as_str()).collect();
    assert_eq!(texts, ["ab", "c", "de", "fg"]);
    assert_eq!(split[0].covers, vec![0]);
    assert_eq!(split[1].covers, vec![0, 1]);
    assert_eq!(split[2].covers, vec![1]);
    assert!(split[3].covers.is_empty());
    assert_eq!(split[0].starts, vec![0]);
    assert_eq!(split[1].starts, vec![1]);
    assert!(split[2].starts.is_empty());
    assert!(runs("", &[]).is_empty());
}

#[test]
fn only_revealed_quotes_are_highlighted_and_focus_dims_the_rest() {
    let document = invoice();
    let spans = field_spans(&document);
    let plain = run_views(&document.fields, &document.text, &spans, 1, None);
    let highlighted: Vec<&str> = plain
        .iter()
        .filter(|run| run.tone.is_some())
        .map(|run| run.text.as_str())
        .collect();
    assert_eq!(highlighted, ["$4,850.00"]);

    let focused = run_views(&document.fields, &document.text, &spans, 3, Some(1));
    let emphasised: Vec<&str> = focused
        .iter()
        .filter(|run| run.emphasised)
        .map(|run| run.text.as_str())
        .collect();
    assert_eq!(emphasised, ["2026-12-15"]);
    assert!(
        focused
            .iter()
            .filter(|run| !run.emphasised)
            .all(|run| run.dimmed)
    );
    assert_eq!(
        focused
            .iter()
            .find(|run| run.emphasised)
            .and_then(|run| run.hover),
        Some(1)
    );
}

#[test]
fn each_of_the_usual_types_gets_its_own_tone() {
    let kinds = ["string", "number", "date", "enum", "boolean", "email"];
    let mut tones: Vec<u8> = kinds.iter().map(|kind| type_tone(kind)).collect();
    tones.sort_unstable();
    tones.dedup();
    assert_eq!(tones, vec![1, 2, 3, 4, 5, 6]);
    assert_eq!(type_tone("  Date "), type_tone("date"));
}

#[test]
fn the_completion_line_is_the_one_announcement_a_document_gets() {
    assert_eq!(
        completion_line("Invoice INV-20418: November retainer", 5, 6),
        "Invoice INV-20418: November retainer: 5 of 6 fields found in the input"
    );
}

#[test]
fn a_connector_leaves_the_span_and_enters_the_row_horizontally() {
    assert_eq!(
        curve_d(1.0, 2.0, 3.0, 4.0),
        "M 1.0 2.0 C 2.0 2.0 2.0 4.0 3.0 4.0"
    );
}

#[test]
fn auto_play_fills_in_display_order_then_advances_then_stops() {
    let mut playback = state(vec![2, 1]);
    assert_eq!(next_step(&playback), Step::Fill(1));
    playback.filled = 1;
    assert_eq!(next_step(&playback), Step::Fill(2));
    playback.filled = 2;
    assert_eq!(next_step(&playback), Step::Next);
    playback.doc = 1;
    playback.filled = 0;
    assert_eq!(next_step(&playback), Step::Fill(1));
    playback.filled = 1;
    assert_eq!(next_step(&playback), Step::Stop);
}

#[test]
fn pause_and_hold_stop_the_schedule_without_losing_the_position() {
    let mut playback = state(vec![3]);
    playback.filled = 1;
    playback.paused = true;
    assert_eq!(next_step(&playback), Step::Idle);
    playback.paused = false;
    playback.held = true;
    assert_eq!(next_step(&playback), Step::Idle);
    playback.held = false;
    assert_eq!(next_step(&playback), Step::Fill(2));
}

#[test]
fn reduced_motion_fills_every_field_with_no_delay() {
    let mut playback = state(vec![4]);
    playback.reduced = true;
    assert_eq!(next_step(&playback), Step::Fill(4));
    assert_eq!(step_delay(Step::Fill(4), true), 0);
    assert_eq!(step_delay(Step::Fill(1), false), FILL_MS);
    assert_eq!(step_delay(Step::Next, false), DWELL_MS);
}

#[test]
fn manual_playback_never_schedules_a_step() {
    let mut playback = state(vec![2]);
    playback.auto_play = false;
    assert_eq!(next_step(&playback), Step::Idle);
}

#[test]
fn a_document_with_no_fields_is_complete_and_advances() {
    let playback = state(vec![0, 1]);
    assert_eq!(next_step(&playback), Step::Next);
}

#[test]
fn a_settled_document_shows_its_count_and_a_not_in_input_row() {
    let html = render(|| {
        let documents = vec![invoice(), chat()];
        rsx! {
            GroundedFieldExtractionMap { documents, model: reader(), auto_play: false }
        }
    });
    assert!(html.contains("3/4 from input"));
    assert!(html.contains("aria-label=\"po_number: not in input\""));
    assert!(html.contains("data-state=\"missing\""));
    assert!(html.contains("Previous"));
    assert!(html.contains(">Next<"));
    assert!(html.contains("Field extractor"));
    assert!(html.contains("Typed output"));
}

#[test]
fn an_autoplaying_first_document_starts_reading_with_pending_rows() {
    let html = render(|| {
        let documents = vec![invoice(), chat()];
        rsx! {
            GroundedFieldExtractionMap { documents, model: reader() }
        }
    });
    assert!(html.contains("reading · 0/4"));
    assert!(html.contains("0/4 from input"));
    assert!(html.contains("aria-label=\"amount: reading\""));
    assert!(!html.contains(">Next<"));
}

#[test]
fn no_documents_shows_only_the_model_header() {
    let html = render(|| {
        rsx! {
            GroundedFieldExtractionMap { documents: Vec::new(), model: reader() }
        }
    });
    assert!(html.contains("Field extractor"));
    assert!(!html.contains("kit-gfem__bar"));
    assert!(!html.contains("kit-gfem__doc"));
    assert!(!html.contains("from input"));
}

#[test]
fn a_document_with_zero_fields_renders_its_text_and_zero_of_zero() {
    let html = render(|| {
        let mut empty = chat();
        empty.fields.clear();
        let documents = vec![empty];
        rsx! {
            GroundedFieldExtractionMap { documents, model: reader(), auto_play: false }
        }
    });
    assert!(html.contains("0/0 from input"));
    assert!(html.contains("Hi, my order 88213 arrived cracked."));
}

#[test]
fn document_text_is_rendered_verbatim_without_markup() {
    let html = render(|| {
        let mut markup = chat();
        markup.text = "<b>order</b> 88213".to_string();
        markup.fields.clear();
        let documents = vec![markup];
        rsx! {
            GroundedFieldExtractionMap { documents, model: reader(), auto_play: false }
        }
    });
    assert!(html.contains("&#60;b&#62;order&#60;/b&#62; 88213"));
    assert!(!html.contains("<b>"));
}
