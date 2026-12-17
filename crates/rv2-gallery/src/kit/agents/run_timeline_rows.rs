use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn RunTimelineRowsDemo() -> Element {
    use rv2_kit::agents::run_timeline_rows::{
        RowKind, RowSpec, RunTimelineRows, Span, SpanMode, Transfer,
    };
    let row = |key: &str, name: &str, kind: RowKind, note: &str| RowSpec {
        row_key: key.into(),
        display_name: name.into(),
        kind,
        tint_key: None,
        mark_source: None,
        note: Some(note.into()),
    };
    let rows = vec![
        row(
            "maintainer",
            "Maintainer",
            RowKind::Person,
            "reviewing later",
        ),
        row("scout", "Scout", RowKind::Agent, "reading the index"),
        row("drafter", "Drafter", RowKind::Agent, "writing the summary"),
        row("auditor", "Auditor", RowKind::Agent, "comparing totals"),
        row("courier", "Courier", RowKind::Agent, "holding the batch"),
    ];
    let span = |row: &str,
                mode: SpanMode,
                begin: f64,
                end: Option<f64>,
                tool: Option<&str>,
                caption: Option<&str>| Span {
        span_key: None,
        row_key: row.into(),
        mode,
        begin_s: begin,
        end_s: end,
        tool_name: tool.map(Into::into),
        caption: caption.map(Into::into),
    };
    let spans = vec![
        span(
            "scout",
            SpanMode::Tool,
            8.0,
            Some(26.0),
            Some("fetch_index"),
            None,
        ),
        span("drafter", SpanMode::Reasoning, 26.0, Some(44.0), None, None),
        span("auditor", SpanMode::Reasoning, 44.0, None, None, None),
    ];
    let transfers = vec![Transfer {
        transfer_key: None,
        from_row_key: "drafter".into(),
        to_row_key: "auditor".into(),
        at_s: 44.0,
        caption: None,
    }];
    rsx! {
        Item { slug: "run-timeline-rows", name: "RunTimelineRows",
            RunTimelineRows {
                run_heading: "Refund batch",
                rows,
                spans,
                transfers,
                clock_s: Some(52.0),
                axis_length_s: Some(60.0),
            }
        }
    }
}
