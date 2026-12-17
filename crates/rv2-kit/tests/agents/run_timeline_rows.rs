use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::agents::run_timeline_rows::{
    RowKind, RowSpec, RunTimelineRows, Span, SpanMode, TickUnit, axis_length, describe_span,
    next_step, span_bounds, tick_step, tick_unit,
};

pub(crate) fn span(row: &str, mode: SpanMode, begin: f64, end: Option<f64>) -> Span {
    Span {
        span_key: None,
        row_key: row.to_string(),
        mode,
        begin_s: begin,
        end_s: end,
        tool_name: None,
        caption: None,
    }
}

#[test]
fn live_span_reaches_the_clock_and_bad_spans_are_omitted() {
    let live = span("r", SpanMode::Reasoning, 10.0, None);
    assert_eq!(span_bounds(&live, Some(42.0)), Some((10.0, 42.0)));
    assert_eq!(span_bounds(&live, None), None);
    let backwards = span("r", SpanMode::Tool, 10.0, Some(5.0));
    assert_eq!(span_bounds(&backwards, None), None);
}

#[test]
fn axis_units_switch_with_range() {
    assert_eq!(tick_unit(60.0), TickUnit::Seconds);
    assert_eq!(tick_unit(600.0), TickUnit::Minutes);
    assert_eq!(tick_unit(9000.0), TickUnit::Hours);
    assert!(tick_step(100.0) >= 10.0);
    let spans = vec![span("r", SpanMode::Reasoning, 0.0, Some(50.0))];
    assert!(axis_length(&spans, None, None) > 50.0);
    assert_eq!(axis_length(&spans, None, Some(90.0)), 90.0);
}

#[test]
fn arrows_walk_within_a_row_and_nearest_in_the_row_below() {
    let positions = vec![(0, 0.0), (0, 5.0), (1, 4.0)];
    assert_eq!(next_step(&positions, 0, "ArrowRight"), Some(1));
    assert_eq!(next_step(&positions, 1, "ArrowLeft"), Some(0));
    assert_eq!(next_step(&positions, 0, "ArrowDown"), Some(2));
    assert_eq!(next_step(&positions, 2, "ArrowUp"), Some(1));
}

#[test]
fn step_description_reads_who_what_when_and_how_long() {
    let s = span("r", SpanMode::Reasoning, 42.0, Some(45.0));
    assert_eq!(
        describe_span("Reviewer", &s, 45.0),
        "Reviewer, reasoning, from 0:42 for 3.0 s"
    );
}

#[test]
fn timeline_shows_waiting_on_you_in_words() {
    let html = render(|| {
        let rows = vec![RowSpec {
            row_key: "me".to_string(),
            display_name: "You".to_string(),
            kind: RowKind::Person,
            tint_key: None,
            mark_source: None,
            note: None,
        }];
        let spans = vec![span("me", SpanMode::Waiting, 1.0, None)];
        rsx! { RunTimelineRows { run_heading: "Run 1", rows: rows, spans: spans, clock_s: 5.0 } }
    });
    assert!(html.contains("Waiting on you"));
    assert!(html.contains("data-running=\"true\""));
}
