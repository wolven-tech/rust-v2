use dioxus::prelude::*;
use rv2_kit::agents::run_call_flame_graph::{
    FlameKind, FlameNode, FlameStatus, Metric, RunCallFlameGraph, axis_ticks, describe_block,
    flatten, format_dollars, format_duration, format_tokens, layout_blocks, match_count,
    next_focus, nice_step, node_matches, zoom_out,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn count(html: &str, needle: &str) -> usize {
    html.matches(needle).count()
}

fn at(id: &str, name: &str, kind: FlameKind, start: f64, end: Option<f64>) -> FlameNode {
    let node = FlameNode::new(id, name, kind, start);
    match end {
        Some(end) => node.ends_at(end),
        None => node,
    }
}

/// Three agents under a coordinator. Scope and Drafting always finish; the
/// coordinator and Review run open-ended when `live`.
fn run(live: bool) -> FlameNode {
    let tail = |end: f64| if live { None } else { Some(end) };
    let scope = at(
        "scope",
        "Scope Agent",
        FlameKind::Agent,
        0.0,
        Some(18_000.0),
    )
    .with_children(vec![
        at("scope-llm", "Atlas-7", FlameKind::Llm, 500.0, Some(9_000.0))
            .model("Atlas-7")
            .spend(2_100.0, 0.021),
        at(
            "scope-fetch",
            "fetch_index",
            FlameKind::Tool,
            9_200.0,
            Some(14_000.0),
        )
        .tool("fetch_index"),
    ]);
    let drafting = at(
        "drafting",
        "Drafting Agent",
        FlameKind::Agent,
        18_000.0,
        Some(90_000.0),
    )
    .with_children(vec![
        at(
            "draft-llm-1",
            "Quill-2",
            FlameKind::Llm,
            18_500.0,
            Some(40_000.0),
        )
        .model("Quill-2")
        .spend(9_800.0, 0.098),
        at(
            "draft-llm-2",
            "Quill-2",
            FlameKind::Llm,
            41_200.0,
            Some(60_000.0),
        )
        .model("Quill-2")
        .spend(14_300.0, 0.143),
        at(
            "draft-render-1",
            "render_pdf",
            FlameKind::Tool,
            60_100.0,
            Some(74_000.0),
        )
        .tool("render_pdf")
        .status(FlameStatus::Failed)
        .error("renderer timed out after 13.9 s"),
        at(
            "draft-render-2",
            "render_pdf",
            FlameKind::Tool,
            74_200.0,
            Some(88_000.0),
        )
        .tool("render_pdf")
        .detail("retry of the timed-out render"),
        at(
            "draft-llm-3",
            "Quill-2",
            FlameKind::Llm,
            74_500.0,
            Some(89_000.0),
        )
        .model("Quill-2")
        .spend(6_900.0, 0.069),
    ]);
    let review = at(
        "review",
        "Review Agent",
        FlameKind::Agent,
        88_500.0,
        tail(96_000.0),
    )
    .with_children(vec![
        at(
            "review-llm",
            "Quill-2",
            FlameKind::Llm,
            89_000.0,
            tail(95_500.0),
        )
        .model("Quill-2")
        .spend(900.0, 0.009),
    ]);
    at(
        "root",
        "Release Coordinator",
        FlameKind::Agent,
        0.0,
        tail(96_000.0),
    )
    .with_children(vec![scope, drafting, review])
}

fn finished_app() -> Element {
    rsx! { RunCallFlameGraph { root: run(false), title: "Nightly Publish" } }
}

fn live_app() -> Element {
    rsx! { RunCallFlameGraph { root: run(true), now: 100_000.0, title: "Nightly Publish" } }
}

fn zoomed_app() -> Element {
    rsx! {
        RunCallFlameGraph {
            root: run(false),
            zoom_id: Some("drafting".to_string()),
            title: "Nightly Publish",
        }
    }
}

fn search_app() -> Element {
    rsx! { RunCallFlameGraph { root: run(false), query: "render_pdf", title: "Nightly Publish" } }
}

fn no_match_app() -> Element {
    rsx! { RunCallFlameGraph { root: run(false), query: "zzzz", title: "Nightly Publish" } }
}

fn tokens_app() -> Element {
    rsx! {
        RunCallFlameGraph {
            root: run(false),
            metric: Metric::Tokens,
            title: "Nightly Publish",
        }
    }
}

fn empty_app() -> Element {
    rsx! {
        RunCallFlameGraph {
            root: FlameNode::new("empty", "Empty run", FlameKind::Agent, 0.0).ends_at(0.0),
            title: "Empty",
        }
    }
}

#[test]
fn finished_run_draws_every_call_and_agent_with_no_live_marker() {
    let html = render(finished_app);
    assert_eq!(count(&html, "role=\"treeitem\""), 12);
    assert!(!html.contains("kit-rfg__live"));
    assert!(!html.contains("data-live=\"true\""));
    assert!(html.contains("Nightly Publish"));
}

#[test]
fn live_run_shows_the_live_marker_and_draws_its_open_blocks_as_running() {
    let html = render(live_app);
    assert!(html.contains("kit-rfg__live"));
    assert!(html.contains("data-live=\"true\""));
    assert_eq!(count(&html, "data-running=\"true\""), 3);
}

#[test]
fn failed_call_is_marked_apart_from_ok_blocks() {
    let html = render(finished_app);
    assert_eq!(count(&html, "data-status=\"failed\""), 1);
    assert_eq!(count(&html, "data-status=\"ok\""), 11);
}

#[test]
fn block_name_reads_as_name_kind_status_time_tokens_and_cost() {
    let html = render(finished_app);
    assert!(html.contains(
        "aria-label=\"Scope Agent, agent, ok, from 0:00 for 18.0 s, 2,100 tokens, $0.02\""
    ));
}

#[test]
fn breadcrumb_names_the_whole_run_and_marks_the_zoomed_level_as_current() {
    let html = render(zoomed_app);
    assert!(html.contains("aria-current=\"location\""));
    assert!(html.contains("Drafting Agent"));
    assert!(html.contains("class=\"kit-rfg__crumb\""));
    assert!(html.contains("aria-label=\"Zoom path\""));
}

#[test]
fn zoomed_view_draws_only_the_subtree_and_marks_its_root_as_zoomed() {
    let html = render(zoomed_app);
    assert_eq!(count(&html, "data-zoomed=\"true\""), 1);
    assert_eq!(count(&html, "role=\"treeitem\""), 6);
    assert!(!html.contains("Scope Agent, agent"));
}

#[test]
fn zoomed_axis_spans_only_the_zoomed_window() {
    let html = render(zoomed_app);
    assert!(html.contains(">0:20<"));
    assert!(html.contains(">1:30<"));
    assert!(!html.contains(">0:10<"));
}

#[test]
fn search_lights_every_block_with_the_tool_name_and_announces_the_count() {
    let html = render(search_app);
    assert_eq!(count(&html, "data-match=\"lit\""), 2);
    assert_eq!(count(&html, "data-match=\"recede\""), 10);
    assert!(html.contains("2 matches"));
}

#[test]
fn search_with_no_hits_lights_nothing_and_says_so() {
    let html = render(no_match_app);
    assert_eq!(count(&html, "data-match=\"lit\""), 0);
    assert!(html.contains("No matches"));
}

#[test]
fn search_field_is_a_labelled_search_input() {
    let html = render(finished_app);
    assert!(html.contains("type=\"search\""));
    assert!(html.contains("Search the run"));
}

#[test]
fn metric_switch_is_a_labelled_radio_group_of_three() {
    let html = render(finished_app);
    assert!(html.contains("Size blocks by"));
    assert!(html.contains("Time"));
    assert!(html.contains("Tokens"));
    assert!(html.contains("Cost"));
}

#[test]
fn token_metric_sizes_pills_by_tokens_and_keeps_the_summary() {
    let html = render(tokens_app);
    assert!(html.contains("31,000"));
    assert!(html.contains("Elapsed 1:36 · 34,000 tokens · $0.34"));
}

#[test]
fn empty_run_renders_its_root_without_panicking() {
    let html = render(empty_app);
    assert_eq!(count(&html, "role=\"treeitem\""), 1);
    assert!(!html.contains("kit-rfg__live"));
}

#[test]
fn open_end_resolves_to_the_clock_and_closed_ends_stay() {
    let tree = run(true);
    let flats = flatten(&tree, Some(100_000.0));
    let by_id = |id: &str| flats.iter().find(|f| f.node.id == id).expect("node");
    assert_eq!(by_id("review-llm").end, 100_000.0);
    assert_eq!(by_id("scope").end, 18_000.0);
}

#[test]
fn nan_and_negative_numbers_count_as_zero() {
    let tree = FlameNode::new("odd", "Odd", FlameKind::Llm, -5.0)
        .ends_at(f64::NAN)
        .spend(f64::NAN, -2.0);
    let flats = flatten(&tree, None);
    assert_eq!(flats[0].start, 0.0);
    assert_eq!(flats[0].end, 0.0);
    assert_eq!(flats[0].total_tokens, 0.0);
    assert_eq!(flats[0].total_cost, 0.0);
}

#[test]
fn agent_totals_sum_their_own_values_and_their_children() {
    let tree = run(false);
    let flats = flatten(&tree, None);
    let by_id = |id: &str| flats.iter().find(|f| f.node.id == id).expect("node");
    assert_eq!(by_id("drafting").total_tokens, 31_000.0);
    assert!((by_id("root").total_cost - 0.34).abs() < 1e-9);
    assert_eq!(by_id("drafting").own_tokens, 0.0);
}

#[test]
fn time_layout_places_a_child_at_its_start_within_the_parent_window() {
    let tree = run(false);
    let blocks = layout_blocks(&tree, None, Metric::Time, None, "");
    let by_id = |id: &str| blocks.iter().find(|b| b.id == id).expect("block");
    assert_eq!(by_id("root").left, 0.0);
    assert_eq!(by_id("root").width, 100.0);
    assert!((by_id("drafting").left - 18.75).abs() < 1e-6);
    assert!((by_id("drafting").width - 75.0).abs() < 1e-6);
    assert!((by_id("review").left - 92.1875).abs() < 1e-6);
}

#[test]
fn overlapping_siblings_take_parallel_lanes_and_share_the_row() {
    let tree = FlameNode::new("p", "Parent", FlameKind::Agent, 0.0)
        .ends_at(20.0)
        .with_children(vec![
            FlameNode::new("a", "A", FlameKind::Agent, 0.0).ends_at(10.0),
            FlameNode::new("b", "B", FlameKind::Agent, 5.0).ends_at(15.0),
            FlameNode::new("c", "C", FlameKind::Agent, 12.0).ends_at(20.0),
        ]);
    let blocks = layout_blocks(&tree, None, Metric::Time, None, "");
    let by_id = |id: &str| blocks.iter().find(|b| b.id == id).expect("block");
    assert_eq!(by_id("a").lane, 0);
    assert_eq!(by_id("b").lane, 1);
    assert_eq!(by_id("c").lane, 0);
    assert_eq!(by_id("a").lanes, 2);
    assert_eq!(by_id("b").lanes, 2);
}

#[test]
fn token_layout_lays_children_end_to_end_in_start_order() {
    let tree = run(false);
    let blocks = layout_blocks(&tree, None, Metric::Tokens, None, "");
    let by_id = |id: &str| blocks.iter().find(|b| b.id == id).expect("block");
    assert!((by_id("scope").left - 0.0).abs() < 1e-9);
    assert!((by_id("drafting").left - 2_100.0 / 34_000.0 * 100.0).abs() < 1e-6);
    assert!((by_id("review").left - 33_100.0 / 34_000.0 * 100.0).abs() < 1e-6);
    assert_eq!(by_id("drafting").lanes, 1);
}

#[test]
fn zoomed_layout_puts_the_zoomed_block_on_row_zero_at_full_width() {
    let tree = run(false);
    let blocks = layout_blocks(&tree, Some("drafting"), Metric::Time, None, "");
    assert_eq!(blocks[0].id, "drafting");
    assert_eq!(blocks[0].row, 0);
    assert_eq!(blocks[0].width, 100.0);
    assert!(blocks.iter().all(|b| b.id != "scope" && b.id != "review"));
}

#[test]
fn arrows_and_home_move_focus_along_the_tree() {
    let tree = run(false);
    let blocks = layout_blocks(&tree, None, Metric::Time, None, "");
    assert_eq!(
        next_focus(&blocks, "root", "ArrowDown").as_deref(),
        Some("scope")
    );
    assert_eq!(
        next_focus(&blocks, "scope", "ArrowRight").as_deref(),
        Some("drafting")
    );
    assert_eq!(
        next_focus(&blocks, "drafting", "ArrowLeft").as_deref(),
        Some("scope")
    );
    assert_eq!(next_focus(&blocks, "scope", "ArrowLeft"), None);
    assert_eq!(
        next_focus(&blocks, "draft-llm-1", "ArrowUp").as_deref(),
        Some("drafting")
    );
    assert_eq!(
        next_focus(&blocks, "drafting", "ArrowDown").as_deref(),
        Some("draft-llm-1")
    );
    assert_eq!(
        next_focus(&blocks, "review", "Home").as_deref(),
        Some("root")
    );
}

#[test]
fn escape_and_backspace_step_one_level_out_and_stop_at_the_whole_run() {
    let tree = run(false);
    assert_eq!(
        zoom_out(&tree, Some("draft-llm-1")).as_deref(),
        Some("drafting")
    );
    assert_eq!(zoom_out(&tree, Some("drafting")), None);
    assert_eq!(zoom_out(&tree, None), None);
}

#[test]
fn search_matches_agents_on_name_and_calls_on_model_tool_and_detail() {
    let agent = FlameNode::new("a", "Drafting Agent", FlameKind::Agent, 0.0).detail("render notes");
    assert!(node_matches(&agent, "drafting"));
    assert!(!node_matches(&agent, "render"));
    let call = FlameNode::new("c", "Quill-2", FlameKind::Llm, 0.0).detail("render notes");
    assert!(node_matches(&call, "render"));
    assert!(!node_matches(&call, ""));
}

#[test]
fn match_count_covers_the_whole_run() {
    assert_eq!(match_count(&run(false), "render_pdf"), 2);
    assert_eq!(match_count(&run(false), "Quill-2"), 4);
}

#[test]
fn nice_step_leaves_at_most_eight_ticks() {
    assert_eq!(nice_step(60_000.0), 10_000.0);
    assert_eq!(nice_step(8.0), 1.0);
    let ticks = axis_ticks(0.0, 60_000.0);
    assert_eq!(ticks.len(), 7);
    assert!(axis_ticks(5.0, 5.0).is_empty());
}

#[test]
fn value_formats_read_as_a_reader_would_say_them() {
    assert_eq!(format_duration(4_200.0), "4.2s");
    assert_eq!(format_duration(72_000.0), "1:12");
    assert_eq!(format_tokens(12_408.0), "12,408");
    assert_eq!(format_dollars(0.0042), "$0.0042");
    assert_eq!(format_dollars(1.5), "$1.50");
}

#[test]
fn block_description_names_failure_in_words() {
    let blocks = layout_blocks(&run(false), None, Metric::Time, None, "");
    let render = blocks
        .iter()
        .find(|b| b.id == "draft-render-1")
        .expect("failed block");
    assert_eq!(render.status, FlameStatus::Failed);
    assert!(describe_block(render, "$0.00").contains(", failed, "));
}
