//! Integration tests for `rv2_kit::agents::call_log_waterfall`: pure logic, and
//! SSR renders of the main states.

use dioxus::prelude::*;
use rv2_kit::agents::call_log_waterfall::{
    Agent, Call, CallKind, CallLogWaterfall, CallPhases, CallStatus, Filter, Payload, Phase, Retry,
    SortDir, SortKey, abbreviate, bar_end, bar_view, elapsed_text, failed_announcement,
    format_duration, next_sort, row_label, scale_domain, size_text, step_range, visible_order,
    x_to_ms,
};

fn agents() -> Vec<Agent> {
    vec![
        Agent {
            id: "plan".into(),
            name: "Planner".into(),
            color: None,
        },
        Agent {
            id: "test".into(),
            name: "Test Runner".into(),
            color: Some("#2563eb".into()),
        },
    ]
}

/// Two model calls and two tool calls. The tool call `browser.open` fails and
/// the `search.query` call was retried once before its final attempt.
fn sample_calls() -> Vec<Call> {
    let mut plan = Call::new(
        "c1",
        "model-large",
        CallKind::Llm,
        CallStatus::Done,
        "plan",
        0,
    );
    plan.end = Some(4_000);
    plan.phases = CallPhases {
        queued: Some(200),
        waiting: Some(1_100),
    };
    plan.tokens_in = Some(1_800);
    plan.tokens_out = Some(640);
    plan.request = Some(Payload::Json(serde_json::json!({ "task": "plan the run" })));
    plan.response = Some(Payload::Text("Three steps.".into()));

    let mut search = Call::new(
        "c2",
        "search.query",
        CallKind::Tool,
        CallStatus::Done,
        "test",
        3_000,
    );
    search.detail = Some("find prior notes".into());
    search.end = Some(6_500);
    search.bytes = Some(48_200);
    search.retries = vec![Retry {
        start: 3_000,
        duration: 900,
        code: Some("timeout".into()),
        error: Some("upstream timed out".into()),
    }];

    let mut browser = Call::new(
        "c3",
        "browser.open",
        CallKind::Tool,
        CallStatus::Failed,
        "test",
        4_200,
    );
    browser.detail = Some("open staging page".into());
    browser.end = Some(5_100);
    browser.error = Some("page did not load".into());

    let mut write = Call::new(
        "c4",
        "model-small",
        CallKind::Llm,
        CallStatus::Running,
        "plan",
        6_000,
    );
    write.phases = CallPhases {
        queued: Some(100),
        waiting: Some(600),
    };
    write.tokens_in = Some(900);

    vec![plan, search, browser, write]
}

fn queued_call(start: u64, queued: u64) -> Call {
    let mut call = Call::new(
        "q",
        "model-large",
        CallKind::Llm,
        CallStatus::Queued,
        "plan",
        start,
    );
    call.phases.queued = Some(queued);
    call
}

#[test]
fn running_call_without_end_stops_at_the_run_clock() {
    let call = Call::new("r", "x", CallKind::Tool, CallStatus::Running, "plan", 1_000);
    assert_eq!(bar_end(&call, 5_000), 5_000);
    assert_eq!(elapsed_text(&call, 5_000), "4.0 s");
    assert_eq!(elapsed_text(&call, 9_000), "8.0 s");
}

#[test]
fn finished_call_stops_at_its_end_whatever_the_clock_says() {
    let call = sample_calls().remove(1);
    assert_eq!(bar_end(&call, 99_000), 6_500);
    assert_eq!(elapsed_text(&call, 99_000), "3.5 s");
}

#[test]
fn queued_call_reads_as_pending_and_its_bar_is_only_the_queued_span() {
    let call = queued_call(1_000, 300);
    assert_eq!(elapsed_text(&call, 5_000), "pending");
    let bar = bar_view(&call, 5_000, (0, 10_000));
    assert_eq!(bar.segments.len(), 1);
    assert_eq!(bar.segments[0].phase, Phase::Queued);
}

#[test]
fn waiting_segment_width_equals_the_waiting_value_on_the_scale() {
    let call = sample_calls().remove(0);
    let bar = bar_view(&call, 9_000, (0, 10_000));
    let waiting = bar
        .segments
        .iter()
        .find(|s| s.phase == Phase::Waiting)
        .expect("a call with phases.waiting draws a waiting segment");
    assert!((waiting.width - 11.0).abs() < 1e-9);
    assert!((waiting.left - 2.0).abs() < 1e-9);
}

#[test]
fn failed_call_is_marked_at_its_end_and_retries_are_ticks() {
    let failed = sample_calls().remove(2);
    let bar = bar_view(&failed, 9_000, (0, 10_000));
    assert!((bar.fail_at.expect("failed mark") - 51.0).abs() < 1e-9);

    let retried = sample_calls().remove(1);
    let bar = bar_view(&retried, 9_000, (0, 10_000));
    assert_eq!(bar.retry_at.len(), 1);
    assert!((bar.retry_at[0] - 30.0).abs() < 1e-9);
}

#[test]
fn filters_choose_by_kind_status_and_retries() {
    let calls = sample_calls();
    let ids =
        |filter| -> Vec<usize> { visible_order(&calls, &agents(), 9_000, filter, "", None, None) };
    assert_eq!(ids(Filter::All), vec![0, 1, 2, 3]);
    assert_eq!(ids(Filter::Llm), vec![0, 3]);
    assert_eq!(ids(Filter::Tools), vec![1, 2]);
    assert_eq!(ids(Filter::Errors), vec![2]);
    assert_eq!(ids(Filter::Retries), vec![1]);
}

#[test]
fn search_matches_agent_names_case_insensitively() {
    let calls = sample_calls();
    let order = visible_order(
        &calls,
        &agents(),
        9_000,
        Filter::All,
        "test runner",
        None,
        None,
    );
    assert_eq!(order, vec![1, 2]);
    let all = visible_order(&calls, &agents(), 9_000, Filter::All, "", None, None);
    assert_eq!(all.len(), 4);
}

#[test]
fn sorting_by_time_three_times_restores_run_order() {
    let calls = sample_calls();
    let first = next_sort(None, SortKey::Time);
    assert_eq!(first, Some((SortKey::Time, SortDir::Asc)));
    let second = next_sort(first, SortKey::Time);
    assert_eq!(second, Some((SortKey::Time, SortDir::Desc)));
    let third = next_sort(second, SortKey::Time);
    assert_eq!(third, None);
    let restored = visible_order(&calls, &agents(), 9_000, Filter::All, "", None, third);
    assert_eq!(restored, vec![0, 1, 2, 3]);
}

#[test]
fn range_selection_keeps_only_calls_overlapping_it() {
    let calls = sample_calls();
    let order = visible_order(
        &calls,
        &agents(),
        9_000,
        Filter::All,
        "",
        Some((5_000, 5_500)),
        None,
    );
    assert_eq!(order, vec![1, 2]);
}

#[test]
fn live_scale_slides_over_the_last_minute() {
    let calls = sample_calls();
    assert_eq!(scale_domain(&calls, 150_000, true, None), (90_000, 150_000));
    assert_eq!(scale_domain(&calls, 150_000, false, None).0, 0);
    assert_eq!(
        scale_domain(&calls, 9_000, true, Some((2_000, 4_000))),
        (2_000, 4_000)
    );
}

#[test]
fn keyboard_range_moves_and_resizes_within_the_run() {
    assert_eq!(step_range(None, 10_000, 1, false), (0, 500));
    assert_eq!(
        step_range(Some((1_000, 2_000)), 10_000, 1, false),
        (1_500, 2_500)
    );
    assert_eq!(
        step_range(Some((1_000, 2_000)), 10_000, 1, true),
        (1_000, 2_500)
    );
    assert_eq!(
        step_range(Some((1_000, 2_000)), 10_000, -1, true),
        (1_000, 1_500)
    );
}

#[test]
fn large_numbers_are_abbreviated_and_never_clipped() {
    assert_eq!(abbreviate(999), "999");
    assert_eq!(abbreviate(1_200), "1.2K");
    assert_eq!(abbreviate(48_200), "48K");
    assert_eq!(abbreviate(3_400_000), "3.4M");
    assert_eq!(abbreviate(5_000_000_000), "5B");
    assert_eq!(abbreviate(2_000_000_000_000), "2TB");
}

#[test]
fn size_shows_tokens_for_models_bytes_for_tools_and_a_dash_otherwise() {
    let calls = sample_calls();
    assert_eq!(size_text(&calls[0]), "2.4K");
    assert_eq!(size_text(&calls[1]), "48K");
    assert_eq!(size_text(&calls[2]), "–");
}

#[test]
fn row_label_states_name_detail_kind_agent_status_and_time() {
    let calls = sample_calls();
    let label = row_label(&calls[2], "Test Runner", 9_000);
    assert_eq!(
        label,
        "browser.open, open staging page, tool call by Test Runner, failed: page did not load, 900 ms"
    );
}

#[test]
fn duration_text_switches_units_at_a_second_and_a_minute() {
    assert_eq!(format_duration(420), "420 ms");
    assert_eq!(format_duration(1_250), "1.2 s");
    assert_eq!(format_duration(125_000), "2:05");
}

#[test]
fn announcement_is_a_summary_of_the_failed_count() {
    assert_eq!(failed_announcement(0), "No failed calls.");
    assert_eq!(failed_announcement(1), "1 call failed.");
    assert_eq!(failed_announcement(3), "3 calls failed.");
}

#[test]
fn pointer_x_maps_onto_the_run_clock() {
    assert_eq!(x_to_ms(0.0, 200.0, 10_000), 0);
    assert_eq!(x_to_ms(100.0, 200.0, 10_000), 5_000);
    assert_eq!(x_to_ms(900.0, 200.0, 10_000), 10_000);
}

#[test]
fn bar_clips_to_the_scale_when_a_call_starts_before_it() {
    let mut call = Call::new("late", "x", CallKind::Tool, CallStatus::Done, "plan", 0);
    call.end = Some(2_000);
    let bar = bar_view(&call, 9_000, (1_000, 3_000));
    assert_eq!(bar.segments.len(), 1);
    assert!((bar.segments[0].left - 0.0).abs() < 1e-9);
    assert!((bar.segments[0].width - 50.0).abs() < 1e-9);
}

#[test]
fn ssr_renders_one_row_per_call_and_the_footer_count() {
    let html = dioxus_ssr::render_element(rsx! {
        CallLogWaterfall { calls: sample_calls(), agents: agents(), now: 9_000u64, rows: 8usize }
    });
    assert_eq!(html.matches("class=\"kit-cw__row\"").count(), 4);
    assert!(html.contains("aria-sort=\"none\""));
    assert!(html.contains("role=\"treegrid\""));
    assert!(html.contains("failed: page did not load"));
}

#[test]
fn ssr_empty_list_says_there_are_no_calls() {
    let html = dioxus_ssr::render_element(rsx! {
        CallLogWaterfall { calls: Vec::new(), now: 0u64 }
    });
    assert!(html.contains("No calls yet."));
    assert!(!html.contains("class=\"kit-cw__row\""));
}

#[test]
fn ssr_open_row_shows_its_details_and_error() {
    let html = dioxus_ssr::render_element(rsx! {
        CallLogWaterfall {
            calls: sample_calls(),
            agents: agents(),
            now: 9_000u64,
            default_open_id: "c3".to_string(),
        }
    });
    assert!(html.contains("Call details: browser.open"));
    assert!(html.contains("class=\"kit-cw__error\""));
}

#[test]
fn ssr_renders_only_a_window_of_a_long_run() {
    let calls: Vec<Call> = (0..500)
        .map(|i| {
            let mut call = Call::new(
                &format!("t{i}"),
                "search.query",
                CallKind::Tool,
                CallStatus::Done,
                "test",
                i * 100,
            );
            call.end = Some(i * 100 + 50);
            call
        })
        .collect();
    let html = dioxus_ssr::render_element(rsx! {
        CallLogWaterfall { calls, agents: agents(), now: 60_000u64, rows: 12usize }
    });
    let rendered = html.matches("class=\"kit-cw__row\"").count();
    assert!(rendered > 0 && rendered <= 24, "rendered {rendered} rows");
}

#[test]
fn search_with_no_match_leaves_nothing_visible() {
    let calls = sample_calls();
    let order = visible_order(&calls, &agents(), 9_000, Filter::All, "zzz", None, None);
    assert!(order.is_empty());
}
