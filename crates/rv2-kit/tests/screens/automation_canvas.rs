use crate::common::{count, render};
use dioxus::prelude::*;
use rv2_kit::screens::automation_canvas::{
    AutomationCanvas, CanvasComment, CanvasEdge, CanvasNode, MAX_ZOOM, MIN_ZOOM, MINIMAP_H,
    MINIMAP_W, MiniFrame, NODE_H, NODE_W, NodeKind, NodeStatus, Port, StepResult, View,
    arrow_target, board_point, connect, edge_path, failing_step, first_free_port, fit_view,
    fit_view_floored, input_point, insert_between, link_midpoint, next_step_id, pinch_view,
    pinch_view_floored, port_caption, port_point, ports_of, reading_order, run_order,
    spoken_duration, status_line, zoom_about, zoom_about_floored, zoom_floor,
};
use std::collections::BTreeMap;

fn css_rule<'a>(css: &'a str, selector: &str) -> &'a str {
    css.split(&format!("{selector} {{"))
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .unwrap_or_else(|| panic!("rule {selector} missing"))
}

#[test]
fn node_titles_and_palette_labels_wrap_instead_of_truncating() {
    let css = include_str!("../../assets/automation-canvas.css");
    for selector in [".kit-ac__nodetitle", ".kit-ac__label"] {
        let rule = css_rule(css, selector);
        assert!(!rule.contains("text-overflow"), "{selector} truncates");
        assert!(!rule.contains("nowrap"), "{selector} does not wrap");
    }
    assert!(css_rule(css, ".kit-ac__nodehead").contains("flex-wrap: wrap;"));
}

fn step(
    id: &str,
    kind: NodeKind,
    title: &str,
    subtitle: Option<&str>,
    x: f64,
    y: f64,
    status: NodeStatus,
) -> CanvasNode {
    CanvasNode {
        id: id.into(),
        node_type: kind,
        node_title: title.into(),
        subtitle: subtitle.map(str::to_string),
        pos_x: x,
        pos_y: y,
        node_status: status,
        chip: None,
    }
}

fn link(id: &str, from: &str, port: Port, to: &str) -> CanvasEdge {
    CanvasEdge {
        id: id.into(),
        source_node: from.into(),
        source_port: port,
        target_node: to.into(),
    }
}

fn rest_app() -> Element {
    rsx! {
        AutomationCanvas {
            project_name: "Onboarding",
            path_branch: "Main",
            canvas_nodes: vec![
                step("t1", NodeKind::Trigger, "New order", Some("Source: shop webhook"), 40.0, 0.0, NodeStatus::Ready),
                step("t2", NodeKind::Trigger, "Every morning", None, 250.0, 0.0, NodeStatus::Unset),
                step("agent", NodeKind::Agent, "Ask an assistant", Some("3 tools · auto model"), 145.0, 120.0, NodeStatus::Ready),
                step("tool", NodeKind::Tool, "Look up the order", Some("GET /orders/{id}"), 145.0, 240.0, NodeStatus::Ready),
                step("branch", NodeKind::Logic, "Amount over 500", Some("2 paths · amount > 500"), 145.0, 360.0, NodeStatus::Ready),
                step("yes", NodeKind::Action, "Ask a manager", Some("Target: manager inbox"), 40.0, 480.0, NodeStatus::Ready),
                step("no", NodeKind::Action, "Send receipt", Some("Target: buyer email"), 250.0, 480.0, NodeStatus::Ready),
            ],
            canvas_edges: vec![
                link("e1", "t1", Port::Out, "agent"),
                link("e2", "agent", Port::Out, "tool"),
                link("e3", "tool", Port::Out, "branch"),
                link("e4", "branch", Port::Yes, "yes"),
                link("e5", "branch", Port::No, "no"),
            ],
            run_history: vec![
                "succeeded, 3.1 s".to_string(),
                "failed at Ask a manager".to_string(),
                "succeeded, 2.8 s".to_string(),
            ],
        }
    }
}

/// Item counts per palette group, in the order the groups are drawn.
fn palette_group_sizes(html: &str) -> Vec<usize> {
    html.split("class=\"kit-ac__group\"")
        .skip(1)
        .map(|group| count(group, "class=\"kit-ac__item\""))
        .collect()
}

#[test]
fn palette_shows_four_groups_of_four_five_four_and_five_items() {
    let html = render(rest_app);
    assert_eq!(count(&html, "class=\"kit-ac__grouptitle\""), 4);
    assert_eq!(palette_group_sizes(&html), vec![4, 5, 4, 5]);
}

#[test]
fn at_rest_board_holds_seven_step_cards_and_one_unconfigured_trigger() {
    let html = render(rest_app);
    assert_eq!(count(&html, "class=\"kit-ac__node\""), 7);
    assert!(html.contains("Not configured"));
    assert_eq!(count(&html, "data-status=\"Ready\""), 6);
}

#[test]
fn at_rest_board_draws_five_links_with_yes_and_no_tags_on_the_branch() {
    let html = render(rest_app);
    assert_eq!(count(&html, "data-port=\"yes\""), 1);
    assert_eq!(count(&html, "data-port=\"no\""), 1);
    assert_eq!(count(&html, "class=\"kit-ac__edge"), 5);
}

#[test]
fn sidebar_runs_entry_shows_the_run_count_three() {
    let html = render(rest_app);
    assert!(html.contains("<span class=\"kit-ac__count\">3</span>"));
}

#[test]
fn configuration_panel_is_closed_at_rest() {
    let html = render(rest_app);
    assert!(html.contains("kit-ac__config is-closed"));
}

#[test]
fn run_area_is_closed_at_rest_and_the_run_control_sits_in_the_strip() {
    let html = render(rest_app);
    assert!(!html.contains("No runs yet"));
    assert!(!html.contains("kit-ac__tabs"));
    assert!(html.contains("aria-label=\"Run area\""));
}

#[test]
fn every_card_has_a_kind_tag_and_each_unlinked_output_has_an_add_control() {
    let html = render(rest_app);
    assert_eq!(count(&html, "class=\"kit-ac__kindtag\""), 7);
    assert_eq!(count(&html, "class=\"kit-ac__portadd\""), 3);
}

#[test]
fn palette_heading_is_nodes_with_a_close_control_and_group_counts() {
    let html = render(rest_app);
    assert!(html.contains("Nodes"));
    assert!(html.contains("aria-label=\"Close node list\""));
    assert_eq!(count(&html, "class=\"kit-ac__groupcount\""), 4);
}

#[test]
fn control_strip_shows_the_current_zoom_percent_beside_zoom_out() {
    let html = render(rest_app);
    assert!(html.contains("kit-ac__zoom"));
}

fn rest_positions() -> Vec<CanvasNode> {
    vec![
        step(
            "t1",
            NodeKind::Trigger,
            "New order",
            None,
            167.0,
            22.0,
            NodeStatus::Ready,
        ),
        step(
            "t2",
            NodeKind::Trigger,
            "Every morning",
            None,
            374.0,
            22.0,
            NodeStatus::Unset,
        ),
        step(
            "agent",
            NodeKind::Agent,
            "Ask an assistant",
            None,
            167.0,
            169.0,
            NodeStatus::Ready,
        ),
        step(
            "tool",
            NodeKind::Tool,
            "Look up the order",
            None,
            167.0,
            293.0,
            NodeStatus::Ready,
        ),
        step(
            "branch",
            NodeKind::Logic,
            "Amount over 500",
            None,
            167.0,
            418.0,
            NodeStatus::Ready,
        ),
        step(
            "yes",
            NodeKind::Action,
            "Ask a manager",
            None,
            68.0,
            543.0,
            NodeStatus::Ready,
        ),
        step(
            "no",
            NodeKind::Action,
            "Send receipt",
            None,
            266.0,
            543.0,
            NodeStatus::Ready,
        ),
    ]
}

#[test]
fn fitted_flow_spans_seventy_seven_percent_of_the_board_width_at_ninety_four_percent_zoom() {
    let nodes = rest_positions();
    let view = fit_view(&nodes, 581.0, 689.0);
    assert_eq!((view.zoom * 100.0).round(), 94.0);
    let min_x = nodes.iter().map(|n| n.pos_x).fold(f64::INFINITY, f64::min);
    let max_x = nodes
        .iter()
        .map(|n| n.pos_x + NODE_W)
        .fold(f64::NEG_INFINITY, f64::max);
    let share = (max_x - min_x) * view.zoom / 581.0;
    assert!((share - 0.77).abs() < 0.01, "spans {share}");
    let card_share = NODE_W * view.zoom / 581.0;
    assert!((card_share - 0.275).abs() < 0.005, "card {card_share}");
}

fn canvas_node(id: &str, kind: NodeKind, x: f64, y: f64) -> CanvasNode {
    CanvasNode {
        id: id.into(),
        node_type: kind,
        node_title: format!("Step {id}"),
        subtitle: None,
        pos_x: x,
        pos_y: y,
        node_status: NodeStatus::Ready,
        chip: None,
    }
}

fn canvas_edge(id: &str, from: &str, port: Port, to: &str) -> CanvasEdge {
    CanvasEdge {
        id: id.into(),
        source_node: from.into(),
        source_port: port,
        target_node: to.into(),
    }
}

fn canvas_flow() -> (Vec<CanvasNode>, Vec<CanvasEdge>) {
    (
        vec![
            canvas_node("t", NodeKind::Trigger, 40.0, 40.0),
            canvas_node("b", NodeKind::Logic, 40.0, 160.0),
            canvas_node("yes", NodeKind::Action, 0.0, 280.0),
            canvas_node("no", NodeKind::Action, 240.0, 280.0),
        ],
        vec![
            canvas_edge("e1", "t", Port::Out, "b"),
            canvas_edge("e2", "b", Port::Yes, "yes"),
            canvas_edge("e3", "b", Port::No, "no"),
        ],
    )
}

#[test]
fn run_follows_links_from_the_trigger_and_stops_at_the_first_error() {
    let (nodes, edges) = canvas_flow();
    let order = run_order(&nodes, &edges);
    assert_eq!(order, vec!["t", "b", "yes", "no"]);
    let mut results = BTreeMap::new();
    results.insert(
        "b".to_string(),
        StepResult {
            duration: Some(1.0),
            credit_cost: None,
            error_message: None,
        },
    );
    results.insert(
        "yes".to_string(),
        StepResult {
            duration: None,
            credit_cost: None,
            error_message: Some("Mail server refused"),
        },
    );
    assert_eq!(failing_step(&order, &results), Some("yes".to_string()));
}

#[test]
fn arrows_follow_links_and_move_by_row() {
    let (nodes, edges) = canvas_flow();
    assert_eq!(
        arrow_target(&nodes, &edges, "t", "down"),
        Some("b".to_string())
    );
    assert_eq!(
        arrow_target(&nodes, &edges, "b", "up"),
        Some("t".to_string())
    );
    assert_eq!(
        arrow_target(&nodes, &edges, "yes", "right"),
        Some("no".to_string())
    );
    assert_eq!(arrow_target(&nodes, &edges, "no", "right"), None);
    assert_eq!(reading_order(&nodes).first().map(String::as_str), Some("t"));
    assert_eq!(reading_order(&nodes).last().map(String::as_str), Some("no"));
}

#[test]
fn spoken_durations_name_minutes_and_seconds() {
    assert_eq!(spoken_duration(45.0), "45 seconds");
    assert_eq!(spoken_duration(125.0), "2 minutes 5 seconds");
}

fn canvas_loaded_app() -> Element {
    let (nodes, edges) = canvas_flow();
    rsx! { AutomationCanvas { canvas_nodes: nodes, canvas_edges: edges } }
}

fn canvas_empty_app() -> Element {
    rsx! { AutomationCanvas { is_empty: true } }
}

fn canvas_loading_app() -> Element {
    let (nodes, edges) = canvas_flow();
    rsx! { AutomationCanvas { canvas_nodes: nodes, canvas_edges: edges, is_loading: true } }
}

#[test]
fn canvas_names_steps_with_kind_and_status_and_offers_the_run_control() {
    let html = render(canvas_loaded_app);
    assert!(html.contains("aria-label=\"Step t, Trigger, Ready\""));
    assert!(html.contains("aria-label=\"Run area\""));
    assert!(html.contains("Production"));
    assert!(html.contains("Select a step to configure it."));
}

#[test]
fn canvas_empty_offers_add_a_trigger_and_loading_disables_the_run() {
    let empty = render(canvas_empty_app);
    assert!(empty.contains("Add a trigger"));
    let loading = render(canvas_loading_app);
    assert!(loading.contains("aria-busy=\"true\""));
    assert!(loading.contains("kit-ac__ph"));
}

fn node(id: &str, kind: NodeKind, x: f64, y: f64) -> CanvasNode {
    CanvasNode {
        id: id.into(),
        node_type: kind,
        node_title: format!("Step {id}"),
        subtitle: None,
        pos_x: x,
        pos_y: y,
        node_status: NodeStatus::Ready,
        chip: None,
    }
}

fn edge(id: &str, from: &str, port: Port, to: &str) -> CanvasEdge {
    CanvasEdge {
        id: id.into(),
        source_node: from.into(),
        source_port: port,
        target_node: to.into(),
    }
}

fn flow() -> (Vec<CanvasNode>, Vec<CanvasEdge>) {
    (
        vec![
            node("t", NodeKind::Trigger, 40.0, 40.0),
            node("b", NodeKind::Logic, 40.0, 160.0),
            node("yes", NodeKind::Action, 0.0, 280.0),
            node("no", NodeKind::Action, 240.0, 280.0),
        ],
        vec![
            edge("e1", "t", Port::Out, "b"),
            edge("e2", "b", Port::Yes, "yes"),
            edge("e3", "b", Port::No, "no"),
        ],
    )
}

fn loaded_app() -> Element {
    let (nodes, edges) = flow();
    let comments = vec![CanvasComment {
        id: "c1".into(),
        pos_x: 300.0,
        pos_y: 120.0,
        comment_text: "Check the threshold".into(),
        author_name: Some("Ana".into()),
        resolved: false,
    }];
    rsx! { AutomationCanvas { canvas_nodes: nodes, canvas_edges: edges, canvas_comments: comments } }
}

fn loading_app() -> Element {
    let (nodes, edges) = flow();
    rsx! { AutomationCanvas { canvas_nodes: nodes, canvas_edges: edges, is_loading: true } }
}

fn empty_app() -> Element {
    rsx! { AutomationCanvas { is_empty: true } }
}

#[test]
fn branch_exposes_yes_and_no_outputs_and_other_kinds_one_output() {
    assert_eq!(ports_of(NodeKind::Logic), &[Port::Yes, Port::No]);
    assert_eq!(ports_of(NodeKind::Tool), &[Port::Out]);
    assert_eq!(port_caption(Port::Yes), "Connect yes to…");
    assert_eq!(port_caption(Port::Out), "Connect to…");
}

#[test]
fn branch_ports_sit_apart_on_the_bottom_edge_and_input_on_the_left() {
    let b = node("b", NodeKind::Logic, 40.0, 160.0);
    let yes = port_point(&b, Port::Yes);
    let no = port_point(&b, Port::No);
    assert!(yes.0 < no.0, "yes port left of no port");
    assert_eq!(yes.1, 160.0 + NODE_H);
    assert_eq!(no.1, 160.0 + NODE_H);
    assert_eq!(input_point(&b), (40.0 + NODE_W / 2.0, 160.0));
}

#[test]
fn edge_path_is_straight_within_a_column_and_curves_between_columns() {
    let straight = edge_path((100.0, 88.0), (100.0, 200.0));
    assert_eq!(straight, "M 100.0 88.0 L 100.0 200.0");
    let curved = edge_path((100.0, 88.0), (150.0, 200.0));
    assert!(curved.starts_with("M 100.0 88.0 C 100.0 "), "{curved}");
    assert!(curved.ends_with("150.0 200.0"), "{curved}");
}

#[test]
fn first_free_port_skips_linked_outputs_and_falls_back_to_the_first() {
    let (nodes, edges) = flow();
    let branch = &nodes[1];
    assert_eq!(first_free_port(branch, &edges), Port::Yes);
    let open_edges: Vec<CanvasEdge> = vec![edge("e2", "b", Port::Yes, "yes")];
    assert_eq!(first_free_port(branch, &open_edges), Port::No);
    let all_linked = vec![
        edge("e2", "b", Port::Yes, "yes"),
        edge("e3", "b", Port::No, "no"),
    ];
    assert_eq!(first_free_port(branch, &all_linked), Port::Yes);
}

#[test]
fn next_step_id_never_reuses_an_existing_id() {
    let (nodes, _) = flow();
    assert_eq!(next_step_id(&nodes), "step-5");
    let clash = vec![node("step-2", NodeKind::Tool, 0.0, 0.0)];
    assert_eq!(next_step_id(&clash), "step-3");
}

#[test]
fn connect_adds_one_link_per_source_port_and_target() {
    let (_, edges) = flow();
    let linked = connect(&edges, "t", Port::Out, "no").expect("new link");
    assert_eq!(linked.len(), edges.len() + 1);
    assert!(
        connect(&edges, "b", Port::Yes, "yes").is_none(),
        "duplicate refused"
    );
    assert!(
        connect(&edges, "t", Port::Out, "t").is_none(),
        "self link refused"
    );
    let other_port = connect(&edges, "b", Port::Out, "yes");
    assert!(
        other_port.is_some(),
        "a different port to the same step is a new link"
    );
}

#[test]
fn connect_keeps_edge_ids_unique_when_ids_collide() {
    let edges = vec![edge("b-yes-yes", "x", Port::Out, "y")];
    let next = connect(&edges, "b", Port::Yes, "yes").expect("new link");
    let ids: Vec<&str> = next.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(
        ids.len(),
        ids.iter().collect::<std::collections::BTreeSet<_>>().len()
    );
}

#[test]
fn board_point_undoes_pan_and_zoom() {
    let view = View {
        pan_x: 24.0,
        pan_y: 24.0,
        zoom: 0.5,
    };
    let (x, y) = board_point((224.0, 124.0), (200.0, 100.0), view);
    assert!((x - 0.0).abs() < 1e-9);
    assert!((y - 0.0).abs() < 1e-9);
    let (x, y) = board_point((274.0, 174.0), (200.0, 100.0), view);
    assert!((x - 100.0).abs() < 1e-9);
    assert!((y - 100.0).abs() < 1e-9);
}

#[test]
fn fit_never_enlarges_past_actual_size_and_floors_at_legibility() {
    let (nodes, _) = flow();
    let view = fit_view(&nodes, 1200.0, 800.0);
    assert!(view.zoom <= 1.0, "no enlargement: {}", view.zoom);
    assert_eq!(view.zoom, 1.0, "small flow fits at actual size");

    let spread = vec![
        node("a", NodeKind::Trigger, 0.0, 0.0),
        node("b", NodeKind::Action, 4000.0, 4000.0),
    ];
    let zoomed_out = fit_view(&spread, 400.0, 300.0);
    assert_eq!(
        zoomed_out.zoom, MIN_ZOOM,
        "floors at the legibility minimum"
    );
    assert!(fit_view(&[], 400.0, 300.0) == View::default());
}

#[test]
fn zoom_about_keeps_the_anchor_point_fixed_and_clamps_the_zoom() {
    let view = View {
        pan_x: 10.0,
        pan_y: 20.0,
        zoom: 1.0,
    };
    let anchored = zoom_about(view, 2.0, 110.0, 120.0);
    let before = (110.0 - view.pan_x) / view.zoom;
    let after = (110.0 - anchored.pan_x) / anchored.zoom;
    assert!((before - after).abs() < 1e-9);
    assert_eq!(zoom_about(view, 9.0, 0.0, 0.0).zoom, MAX_ZOOM);
    assert_eq!(zoom_about(view, 0.01, 0.0, 0.0).zoom, MIN_ZOOM);
}

#[test]
fn status_line_shows_elapsed_time_only_for_finished_steps() {
    assert_eq!(status_line(NodeStatus::Done, Some(2.44)), "Done · 2.4 s");
    assert_eq!(status_line(NodeStatus::Done, None), "Done");
    assert_eq!(status_line(NodeStatus::Running, Some(1.0)), "Running");
}

#[test]
fn run_walks_links_from_the_trigger_and_arrows_follow_them() {
    let (nodes, edges) = flow();
    assert_eq!(run_order(&nodes, &edges), vec!["t", "b", "yes", "no"]);
    assert_eq!(
        arrow_target(&nodes, &edges, "b", "down"),
        Some("yes".to_string())
    );
    assert_eq!(
        arrow_target(&nodes, &edges, "yes", "up"),
        Some("b".to_string())
    );
    assert_eq!(arrow_target(&nodes, &edges, "t", "left"), None);
    assert_eq!(reading_order(&nodes).first().map(String::as_str), Some("t"));
    assert_eq!(reading_order(&nodes).last().map(String::as_str), Some("no"));
}

#[test]
fn constants_match_the_card_geometry_used_by_the_stylesheet() {
    assert_eq!(NODE_W, 170.0);
    assert_eq!(NODE_H, 88.0);
    assert_eq!(MIN_ZOOM, 0.5);
    assert_eq!(MAX_ZOOM, 1.5);
}

#[test]
fn loaded_board_names_steps_ports_comments_and_the_run_tabs() {
    let html = render(loaded_app);
    assert!(html.contains("aria-label=\"Step t, Trigger, Ready\""));
    assert!(html.contains("data-port=\"yes\""));
    assert!(html.contains("data-port=\"no\""));
    assert!(html.contains("aria-label=\"Comment by Ana: Check the threshold\""));
    assert!(
        !html.contains("kit-ac__tabs"),
        "the run area is closed at rest"
    );
    assert!(html.contains("aria-label=\"Run area\""));
    for control in ["Select", "Comment", "Zoom in", "Zoom out", "Fit to view"] {
        assert!(
            html.contains(&format!("aria-label=\"{control}\"")),
            "control {control}"
        );
    }
    assert!(html.contains("role=\"status\""));
    assert!(html.contains("aria-live=\"polite\""));
}

#[test]
fn sidebar_lists_nine_destinations_with_runs_and_a_count() {
    let html = render(loaded_app);
    let order = [
        "Workflows",
        "Runs",
        "Templates",
        "Integrations",
        "Variables",
        "Data tables",
        "Workspace",
        "Knowledge",
        "Settings",
    ];
    let mut at = 0;
    for name in order {
        let found = html[at..]
            .find(&format!(">{name}"))
            .or_else(|| html[at..].find(name));
        let idx = found.unwrap_or_else(|| panic!("{name} missing after position {at}"));
        at += idx + name.len();
    }
    assert!(html.contains("kit-ac__count"));
}

#[test]
fn loading_board_shows_placeholders_and_keeps_the_palette_usable() {
    let html = render(loading_app);
    assert!(html.contains("kit-ac__ph"));
    assert!(
        !html.contains("kit-ac__node\""),
        "no live step cards while loading"
    );
    assert!(html.contains("aria-busy=\"true\""));
    let add = html
        .find("aria-label=\"Add Webhook\"")
        .expect("palette item");
    let window = &html[add..add + 200];
    assert!(
        !window.contains("disabled"),
        "palette item stays enabled while loading"
    );
}

#[test]
fn empty_board_offers_one_centred_add_trigger_action() {
    let html = render(empty_app);
    assert_eq!(html.matches("Add a trigger").count(), 1);
    assert!(!html.contains("kit-ac__node\""));
}

#[test]
fn link_midpoint_sits_between_the_two_ends() {
    let (nodes, edges) = flow();
    let mid = link_midpoint(&nodes, &edges[0]).expect("both ends exist");
    let from = port_point(&nodes[0], Port::Out);
    let to = input_point(&nodes[1]);
    assert_eq!(mid, ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0));
    let dangling = edge("x", "t", Port::Out, "missing");
    assert!(link_midpoint(&nodes, &dangling).is_none());
}

#[test]
fn inserting_on_a_link_replaces_it_with_two_links_through_the_new_step() {
    let (nodes, edges) = flow();
    let step = node("mid", NodeKind::Tool, 60.0, 100.0);
    let (next_nodes, next_edges) = insert_between(&nodes, &edges, "e1", step).expect("link exists");
    assert_eq!(next_nodes.len(), nodes.len() + 1);
    assert_eq!(next_edges.len(), edges.len() + 1);
    assert!(!next_edges.iter().any(|e| e.id == "e1"), "old link removed");
    assert!(
        next_edges
            .iter()
            .any(|e| e.source_node == "t" && e.target_node == "mid")
    );
    assert!(
        next_edges
            .iter()
            .any(|e| e.source_node == "mid" && e.target_node == "b")
    );
    assert!(insert_between(&nodes, &edges, "nope", node("z", NodeKind::Tool, 0.0, 0.0)).is_none());
}

#[test]
fn pinch_keeps_the_point_under_the_midpoint_and_scales_by_spread() {
    let origin = View {
        pan_x: 24.0,
        pan_y: 24.0,
        zoom: 1.0,
    };
    let board = (100.0, 50.0);
    let mid0 = (300.0, 250.0);
    let before = board_point(mid0, board, origin);
    let next = pinch_view(origin, mid0, 100.0, mid0, 200.0, board);
    assert!(
        (next.zoom - 2.0).abs() < 1e-9 || next.zoom == MAX_ZOOM,
        "zoom doubles, clamped"
    );
    let after = board_point(mid0, board, next);
    assert!((before.0 - after.0).abs() < 1e-9);
    assert!((before.1 - after.1).abs() < 1e-9);
    let moved = pinch_view(origin, mid0, 100.0, (340.0, 250.0), 100.0, board);
    assert!(
        (moved.pan_x - origin.pan_x - 40.0).abs() < 1e-9,
        "two-finger drag pans"
    );
    assert_eq!(moved.zoom, origin.zoom);
}

fn wide_row(count: usize) -> Vec<CanvasNode> {
    (0..count)
        .map(|i| {
            step(
                &format!("s{i}"),
                NodeKind::Action,
                "Step",
                None,
                100.0 + i as f64 * 300.0,
                80.0,
                NodeStatus::Ready,
            )
        })
        .collect()
}

#[test]
fn a_floored_fit_never_zooms_below_the_floor() {
    let floor = 12.0 / 13.0;
    let view = fit_view_floored(&wide_row(12), 900.0, 600.0, floor);
    assert!((view.zoom - floor).abs() < 1e-9, "zoom {}", view.zoom);
    assert!(fit_view(&wide_row(12), 900.0, 600.0).zoom < floor);
}

#[test]
fn a_flow_wider_than_the_board_at_the_floor_starts_at_its_top_left_step() {
    let nodes = wide_row(12);
    let view = fit_view_floored(&nodes, 900.0, 600.0, 12.0 / 13.0);
    let first_left = view.pan_x + nodes[0].pos_x * view.zoom;
    assert!(
        (0.0..900.0 * 0.2).contains(&first_left),
        "the first step sits at {first_left}px, not near the left edge"
    );
    let first_top = view.pan_y + nodes[0].pos_y * view.zoom;
    assert!((0.0..60.0).contains(&first_top), "top at {first_top}px");

    let fits = wide_row(2);
    let centred = fit_view_floored(&fits, 900.0, 600.0, 12.0 / 13.0);
    assert_eq!(
        centred,
        fit_view(&fits, 900.0, 600.0),
        "a fitting flow stays centred"
    );
}

#[test]
fn zoom_and_pinch_hold_the_host_floor() {
    let view = View {
        pan_x: 0.0,
        pan_y: 0.0,
        zoom: 1.0,
    };
    assert_eq!(zoom_about_floored(view, 0.1, 0.0, 0.0, 0.8).zoom, 0.8);
    let pinched = pinch_view_floored(view, (0.0, 0.0), 100.0, (0.0, 0.0), 10.0, (0.0, 0.0), 0.8);
    assert_eq!(pinched.zoom, 0.8);
    assert_eq!(zoom_floor(f64::NAN), MIN_ZOOM, "a broken floor falls back");
    assert_eq!(zoom_floor(9.0), MAX_ZOOM);
}

#[test]
fn the_minimap_maps_board_points_both_ways() {
    let nodes = wide_row(3);
    let frame = MiniFrame::of(&nodes).expect("a flow has a frame");
    let (x, y) = frame.to_mini(nodes[1].pos_x, nodes[1].pos_y);
    assert!((0.0..=MINIMAP_W).contains(&x) && (0.0..=MINIMAP_H).contains(&y));
    let back = frame.to_board(x, y);
    assert!((back.0 - nodes[1].pos_x).abs() < 1e-9);
    assert!((back.1 - nodes[1].pos_y).abs() < 1e-9);
    let view = frame.centre_on(x, y, 800.0, 400.0, 1.0);
    assert!((view.pan_x + nodes[1].pos_x - 400.0).abs() < 1e-9);
    assert!(MiniFrame::of(&[]).is_none());
}

fn minimap_app() -> Element {
    rsx! {
        AutomationCanvas {
            canvas_nodes: wide_row(5),
            read_only: true,
            bare: true,
            minimap: true,
        }
    }
}

fn no_minimap_app() -> Element {
    rsx! { AutomationCanvas { canvas_nodes: wide_row(5), read_only: true } }
}

#[test]
fn the_minimap_draws_one_block_per_step() {
    let html = render(minimap_app);
    assert_eq!(count(&html, "class=\"kit-ac__minimap\""), 1, "{html}");
    assert_eq!(count(&html, "class=\"kit-ac__miniblock\""), 5);
    assert_eq!(count(&render(no_minimap_app), "kit-ac__minimap"), 0);
}

#[test]
fn an_initial_view_mounts_at_that_view_clamped_to_the_zoom_range() {
    fn app() -> Element {
        rsx! {
            AutomationCanvas {
                canvas_nodes: wide_row(3),
                initial_view: View { pan_x: -120.0, pan_y: 30.0, zoom: 0.1 },
                min_zoom: 0.75,
            }
        }
    }
    let html = render(app);
    assert!(
        html.contains("transform: translate(-120.0px, 30.0px) scale(0.750);"),
        "{html}"
    );
}

#[test]
fn start_test_is_offered_with_a_loaded_flow() {
    let html = render(loaded_app);
    assert!(html.contains("aria-label=\"Run area\""));
    assert!(html.contains("Production"));
    assert!(html.contains("Select a step to configure it."));
}
