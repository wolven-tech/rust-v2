use crate::common::render;
use crate::css_rule;
use dioxus::prelude::*;
use rv2_kit::blocks::agent_fleet_overview::AgentStatus;
use rv2_kit::blocks::agent_timeline_overview::{
    AgentTimelineOverview, TimelineAgent, TimelineEvent, TimelineSpan, activity_curve, axis_label,
    effective_end, lane_spans, since_last_seen, span_geometry,
};

const TIMELINE_CSS: &str = include_str!("../../assets/agent-timeline-overview.css");

#[test]
fn timeline_bar_labels_wrap_onto_a_second_line_before_they_truncate() {
    let span = css_rule(TIMELINE_CSS, ".kit-tl__span");
    assert!(span.contains("flex-wrap: wrap"));
    assert!(span.contains("white-space: normal"));
    let label = css_rule(TIMELINE_CSS, ".kit-tl__span-label");
    assert!(!label.contains("ellipsis"));
    assert!(css_rule(TIMELINE_CSS, ".kit-tl__track").contains("min-height: 48px"));
}

#[test]
fn timeline_running_span_stops_at_the_marker() {
    let span = TimelineSpan {
        id: "s".into(),
        agent_id: "a".into(),
        label: "l".into(),
        start_at: 100,
        end_at: None,
        status: AgentStatus::Running,
        error_line: None,
    };
    let end = effective_end(&span, 600);
    assert_eq!(end, 600);
    let (left, width) = span_geometry(100, end, 0, 1000);
    assert!((left - 10.0).abs() < 1e-9 && (width - 50.0).abs() < 1e-9);
    let (_, clipped) = span_geometry(100, 5000, 0, 1000);
    assert!((clipped - 90.0).abs() < 1e-9);
}

#[test]
fn timeline_lanes_keep_time_order_and_summary_counts() {
    let mk = |id: &str, start: u64, status: AgentStatus, end: Option<u64>| TimelineSpan {
        id: id.into(),
        agent_id: "a".into(),
        label: id.into(),
        start_at: start,
        end_at: end,
        status,
        error_line: None,
    };
    let spans = vec![
        mk("late", 50, AgentStatus::Done, Some(60)),
        mk("early", 10, AgentStatus::Failed, Some(20)),
    ];
    let lane = lane_spans(&spans, "a");
    assert_eq!(lane[0].id, "early");
    assert_eq!(since_last_seen(&spans, &[], 15), (1, 0, 1));
    assert_eq!(axis_label(0, 600_000), "10 min ago");
    assert_eq!(axis_label(600_000, 600_000), "now");
}

#[test]
fn ssr_timeline_marks_running_span_and_grid() {
    fn app() -> Element {
        rsx! {
            AgentTimelineOverview {
                agents: vec![TimelineAgent { id: "dev".into(), name: "Dev".into(), model_label: "m".into(), status: AgentStatus::Running }],
                spans: vec![TimelineSpan { id: "s".into(), agent_id: "dev".into(), label: "Build".into(), start_at: 0, end_at: None, status: AgentStatus::Running, error_line: None }],
                inbox_items: vec![],
                window_from: 0,
                window_to: 600_000,
                now_ms: 300_000,
                last_seen_at: 0,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("role=\"grid\""));
    assert!(html.contains("data-running=\"true\""));
    assert!(html.contains("aria-label=\"Build, running\""));
}

#[test]
fn ssr_timeline_lane_carries_one_compact_bar_segment_per_span() {
    fn app() -> Element {
        let span = |id: &str, start: u64, end: u64| TimelineSpan {
            id: id.into(),
            agent_id: "dev".into(),
            label: format!("Task {id}"),
            start_at: start,
            end_at: Some(end),
            status: AgentStatus::Done,
            error_line: None,
        };
        rsx! {
            AgentTimelineOverview {
                agents: vec![TimelineAgent { id: "dev".into(), name: "Dev".into(), model_label: "m".into(), status: AgentStatus::Done }],
                spans: vec![span("a", 0, 60_000), span("b", 120_000, 180_000)],
                inbox_items: vec![],
                window_from: 0,
                window_to: 600_000,
                now_ms: 300_000,
                last_seen_at: 0,
            }
        }
    }
    let html = render(app);
    assert_eq!(
        html.matches("class=\"kit-tl__mini-seg\"").count(),
        2,
        "{html}"
    );
    assert_eq!(html.matches("class=\"kit-tl__span\"").count(), 2, "{html}");
    assert_eq!(
        html.matches("class=\"kit-tl__filter\"").count(),
        1,
        "{html}"
    );
}

#[test]
fn timeline_pan_snaps_to_minutes_and_keeps_length() {
    use rv2_kit::blocks::agent_timeline_overview::pan_window;
    assert_eq!(pan_window(600_000, 2_400_000, 90_000), (660_000, 2_460_000));
    assert_eq!(pan_window(0, 1_800_000, -60_000), (0, 1_800_000));
}

#[test]
fn ssr_timeline_renders_when_last_seen_and_window_run_backwards() {
    fn app() -> Element {
        rsx! {
            AgentTimelineOverview {
                agents: vec![TimelineAgent { id: "dev".into(), name: "Dev".into(), model_label: "m".into(), status: AgentStatus::Running }],
                spans: vec![TimelineSpan { id: "s".into(), agent_id: "dev".into(), label: "Build".into(), start_at: 0, end_at: None, status: AgentStatus::Running, error_line: None }],
                inbox_items: vec![],
                activity: vec![TimelineEvent { at_ms: 200_000, status: AgentStatus::Done }],
                window_from: 600_000,
                window_to: 0,
                now_ms: 300_000,
                last_seen_at: 400_000,
            }
        }
    }
    assert!(render(app).contains("role=\"grid\""));
}

#[test]
fn timeline_geometry_of_a_backwards_window_is_empty() {
    assert_eq!(span_geometry(10, 20, 100, 50), (0.0, 0.0));
    let events = [TimelineEvent {
        at_ms: 75,
        status: AgentStatus::Done,
    }];
    assert_eq!(activity_curve(&events, 100, 50), vec![(0.0, 1.0)]);
}
