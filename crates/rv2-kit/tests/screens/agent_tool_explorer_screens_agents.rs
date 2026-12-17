use crate::NOW;
use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::agent_tool_explorer::{
    Access, AgentToolExplorer, CallRecord, CallState, ChartLayout, TimeRange, access_from_label,
    average_duration_ms, calls_in_range, move_card, success_share, table_height, zoom_step,
};

fn call(id: &str, at: u64, state: CallState, duration: Option<u64>) -> CallRecord {
    CallRecord {
        id: id.to_string(),
        tool_id: "t".to_string(),
        started_at: at,
        duration_ms: duration,
        call_state: state,
        input_data: "in".to_string(),
        output_data: None,
        error_text: None,
        token_count: Some(10),
        run_id: None,
    }
}

#[test]
fn tool_explorer_range_success_and_average() {
    let day = 86_400_000u64;
    let calls = vec![
        call("1", 10 * day, CallState::Done, Some(100)),
        call("2", 9 * day, CallState::Failed, Some(300)),
        call("3", 0, CallState::Done, Some(500)),
    ];
    let in_week = calls_in_range(&calls, 10 * day, TimeRange::SevenDays);
    assert_eq!(in_week.len(), 2);
    assert_eq!(in_week[0].id, "1");
    assert!((success_share(&in_week) - 50.0).abs() < 1e-9);
    assert_eq!(average_duration_ms(&in_week), 200);
    assert_eq!(access_from_label("Ask first"), Access::Ask);
}

#[test]
fn tool_cards_move_by_one_and_clamp() {
    let order = vec!["x".to_string(), "y".to_string()];
    assert_eq!(move_card(&order, None, 1).as_deref(), Some("x"));
    assert_eq!(move_card(&order, Some("y"), 1).as_deref(), Some("y"));
}

#[test]
fn tool_explorer_without_an_agent_renders_a_placeholder_title() {
    let html = render(tool_explorer_app);
    assert!(html.contains("No agent"));
}

fn tool_explorer_app() -> Element {
    rsx! { AgentToolExplorer {} }
}

fn compact_explorer_app() -> Element {
    rsx! {
        rv2_kit::screens::agent_tool_explorer::AgentToolExplorer {
            now_at: NOW,
            chart_layout: ChartLayout::Compact,
        }
    }
}

#[test]
fn table_height_and_zoom_stay_between_their_bounds() {
    assert_eq!(table_height(260.0, 1000.0), 640.0);
    assert_eq!(table_height(260.0, -1000.0), 120.0);
    assert_eq!(table_height(260.0, 16.0), 276.0);
    assert!((zoom_step(1.0, true) - 1.2).abs() < 1e-9);
    assert_eq!(zoom_step(2.0, true), 2.0);
    assert_eq!(zoom_step(0.5, false), 0.5);
}

#[test]
fn tool_explorer_compact_layout_marks_its_chart() {
    let html = render(compact_explorer_app);
    assert!(html.contains("data-layout=\"compact\""), "{html}");
}
