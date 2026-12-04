//! Data flow risk map: SSR renders of the main states, and the pure logic behind the trace, the footers and the geometry.

use dioxus::prelude::*;
use rv2_kit::components::data_flow_risk_map::{
    Boundary, DataClass, DataFlowRiskMap, Flow, Logo, MIN_SCALE, Node, NodeKind, PACE_MAX_MS,
    PACE_MIN_MS, Point, Rect, Risk, RiskLevel, anchor, approach, arrow_points, canvas_size,
    clamp_pace, crossed_boundaries, fit_scale, flow_boundary_line, flow_paths, flow_tone,
    join_list, lane_offsets, node_boundary_line, node_label, node_rect, node_stats, open_risk,
    personal_line, region_rect, risk_chip, square_label, trace_announcement, trace_order,
    trace_slot,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn position(html: &str, needle: &str) -> usize {
    html.find(needle)
        .unwrap_or_else(|| panic!("{needle} missing from {html}"))
}

fn node(id: &str, name: &str, kind: NodeKind, col: f64, row: f64) -> Node {
    Node {
        id: id.into(),
        name: name.into(),
        detail: None,
        kind,
        col,
        row,
        photo: None,
        logo: None,
        color: None,
        tags: vec![],
    }
}

fn flow(id: &str, from: &str, to: &str, data: DataClass) -> Flow {
    Flow {
        id: id.into(),
        from: from.into(),
        to: to.into(),
        label: id.into(),
        data,
        encrypted: true,
        redacted: false,
        risk: None,
    }
}

fn risky(mut flow: Flow, level: RiskLevel, title: &str) -> Flow {
    flow.risk = Some(Risk {
        level,
        title: title.into(),
        fix: Some("Apply the fix".into()),
    });
    flow
}

fn nodes() -> Vec<Node> {
    let mut customer = node("customer", "Customer", NodeKind::Person, 0.0, 0.0);
    customer.detail = Some("Chat widget user".into());
    let mut agent = node("agent", "Triage agent", NodeKind::Agent, 1.0, 0.0);
    agent.tags = vec!["EU".into(), "Tier 2".into()];
    let mut tickets = node("tickets", "Ticket store", NodeKind::Store, 2.0, 0.0);
    tickets.logo = Some(Logo::Mark("TS".into()));
    let model = node("model", "Model host", NodeKind::Service, 3.0, 0.0);
    vec![customer, agent, tickets, model]
}

fn boundaries() -> Vec<Boundary> {
    vec![
        Boundary {
            id: "ours".into(),
            label: "Our cloud".into(),
            nodes: vec!["agent".into(), "tickets".into()],
        },
        Boundary {
            id: "vendor".into(),
            label: "Model vendor".into(),
            nodes: vec!["model".into()],
        },
    ]
}

fn flows() -> Vec<Flow> {
    vec![
        risky(
            flow("intake", "customer", "agent", DataClass::Pii),
            RiskLevel::High,
            "Card numbers reach the model unmasked",
        ),
        flow("case", "agent", "tickets", DataClass::Internal),
        Flow {
            redacted: true,
            ..flow("prompt", "agent", "model", DataClass::Pii)
        },
        risky(
            flow("lookup", "tickets", "agent", DataClass::Internal),
            RiskLevel::Medium,
            "Old case data comes back unfiltered",
        ),
    ]
}

fn gallery_app() -> Element {
    rsx! {
        DataFlowRiskMap {
            name: "Triage agent data flows",
            nodes: nodes(),
            boundaries: boundaries(),
            flows: flows(),
            trace: vec!["intake".to_string(), "case".to_string(), "prompt".to_string()],
        }
    }
}

fn open_prompt_app() -> Element {
    rsx! {
        DataFlowRiskMap {
            name: "Triage agent data flows",
            nodes: nodes(),
            boundaries: boundaries(),
            flows: flows(),
            initial_flow: "prompt".to_string(),
        }
    }
}

fn open_intake_app() -> Element {
    rsx! {
        DataFlowRiskMap {
            name: "Triage agent data flows",
            nodes: nodes(),
            boundaries: boundaries(),
            flows: flows(),
            initial_flow: "intake".to_string(),
        }
    }
}

fn clean_app() -> Element {
    let nodes = vec![
        node("a", "Scheduler", NodeKind::Agent, 0.0, 0.0),
        node("b", "Calendar", NodeKind::Service, 1.0, 0.0),
    ];
    let flows = vec![flow("sync", "a", "b", DataClass::Internal)];
    rsx! { DataFlowRiskMap { name: "Calendar sync", nodes, flows } }
}

#[test]
fn every_node_card_is_drawn_before_any_flow_square_and_the_boundary_regions_sit_behind_them() {
    let html = render(gallery_app);
    assert!(position(&html, "kit-dfrm__boundary\"") < position(&html, "kit-dfrm__node\""));
    assert!(position(&html, "kit-dfrm__node\"") < position(&html, "kit-dfrm__square\""));
    assert!(html.contains(">Our cloud<"));
    assert!(html.contains(">Model vendor<"));
}

#[test]
fn each_flow_has_one_connector_one_square_and_one_tooltip_in_the_map() {
    let html = render(gallery_app);
    assert_eq!(html.matches("kit-dfrm__wire\"").count(), 4);
    assert_eq!(html.matches("kit-dfrm__square\"").count(), 4);
    assert_eq!(html.matches("role=\"tooltip\"").count(), 4);
}

#[test]
fn the_figure_is_named_and_the_live_region_is_polite() {
    let html = render(gallery_app);
    assert!(html.contains("aria-label=\"Triage agent data flows\""));
    assert!(html.contains("aria-live=\"polite\""));
    assert!(!html.contains("data-held"));
}

#[test]
fn no_light_or_fill_is_drawn_before_the_browser_has_allowed_motion() {
    let html = render(gallery_app);
    assert!(!html.contains("kit-dfrm__light"));
    assert!(!html.contains("kit-dfrm__fill"));
    assert!(!html.contains("kit-dfrm__pulse"));
}

#[test]
fn a_node_footer_names_its_flow_count_and_open_risks_in_its_accessible_name() {
    let html = render(gallery_app);
    assert!(html.contains("aria-label=\"Triage agent, Agent, 4 flows, 2 open risks\""));
    assert!(html.contains("aria-label=\"Model host, Service, 1 flow, 0 open risks\""));
}

#[test]
fn a_node_with_a_personal_data_flow_shows_the_personal_data_marker() {
    let html = render(gallery_app);
    assert!(html.contains("kit-dfrm__pii"));
    assert!(html.contains("kit-dfrm__risk-chip"));
    assert!(html.contains("2 high risks"));
}

#[test]
fn a_risky_square_is_named_with_its_route_and_risk_title() {
    let html = render(gallery_app);
    assert!(html.contains(
        "aria-label=\"intake, Personal data, from Customer to Triage agent, encrypted, High risk, Card numbers reach the model unmasked\""
    ));
    assert!(html.contains("data-tone=\"high\""));
    assert!(html.contains("data-tone=\"medium\""));
}

#[test]
fn a_flow_crossing_two_boundaries_names_both_in_its_card() {
    let html = render(open_prompt_app);
    assert!(html.contains("role=\"dialog\""));
    assert!(html.contains("Crosses Our cloud and Model vendor"));
    assert!(html.contains("Personal data redacted before sending"));
    assert!(html.contains("Encrypted in transit"));
    assert!(!html.contains("kit-dfrm__risk\""));
}

#[test]
fn a_flow_card_reads_sender_then_receiver_inside_a_left_to_right_route() {
    let html = render(open_intake_app);
    let route = position(&html, "kit-dfrm__route");
    let sender = route + html[route..].find(">Customer<").expect("sender in route");
    let receiver = route
        + html[route..]
            .find(">Triage agent<")
            .expect("receiver in route");
    assert!(html[route..route + 40].contains("dir=\"ltr\""));
    assert!(sender < receiver);
}

#[test]
fn an_open_risk_shows_its_title_fix_and_a_mark_fixed_control() {
    let html = render(open_intake_app);
    assert!(html.contains("Card numbers reach the model unmasked"));
    assert!(html.contains("Fix: Apply the fix"));
    assert!(html.contains(">Mark fixed<"));
    assert!(html.contains("data-tone=\"high\""));
}

#[test]
fn a_clean_map_shows_flow_counts_and_no_risk_tone() {
    let html = render(clean_app);
    assert!(html.contains("aria-label=\"Calendar sync\""));
    assert!(html.contains("kit-dfrm__count"));
    assert!(!html.contains("data-tone=\"high\""));
    assert!(!html.contains("data-tone=\"medium\""));
    assert!(html.contains("data-tone=\"neutral\""));
}

#[test]
fn trace_order_follows_the_trace_list_and_skips_unknown_ids() {
    let all = flows();
    assert_eq!(trace_order(&all, &[]), vec![0, 1, 2, 3]);
    let trace = vec![
        "lookup".to_string(),
        "nope".to_string(),
        "intake".to_string(),
    ];
    assert_eq!(trace_order(&all, &trace), vec![3, 0]);
}

#[test]
fn trace_slot_repeats_from_the_start_after_the_last_flow() {
    assert_eq!(trace_slot(0, 3), Some(0));
    assert_eq!(trace_slot(2, 3), Some(2));
    assert_eq!(trace_slot(3, 3), Some(0));
    assert_eq!(trace_slot(7, 3), Some(1));
    assert_eq!(trace_slot(5, 0), None);
}

#[test]
fn pace_is_clamped_to_the_sensible_range() {
    assert_eq!(clamp_pace(1), PACE_MIN_MS);
    assert_eq!(clamp_pace(u32::MAX), PACE_MAX_MS);
    assert_eq!(clamp_pace(1400), 1400);
}

#[test]
fn a_fixed_risk_drops_out_of_the_footer_count_and_the_square_tone() {
    let all = flows();
    let before = node_stats("agent", &all, &[]);
    assert_eq!(before.open_risks, 2);
    assert_eq!(before.top_risk, Some(RiskLevel::High));
    let resolved = vec!["intake".to_string()];
    let after = node_stats("agent", &all, &resolved);
    assert_eq!(after.open_risks, 1);
    assert_eq!(after.top_risk, Some(RiskLevel::Medium));
    assert_eq!(risk_chip(&after).as_deref(), Some("1 medium risk"));
    assert_eq!(risk_chip(&before).as_deref(), Some("2 high risks"));
    assert_eq!(flow_tone(&all[0], &resolved), "neutral");
    assert_eq!(flow_tone(&all[0], &[]), "high");
    assert!(open_risk(&all[0], &resolved).is_none());
}

#[test]
fn a_node_with_no_open_risk_shows_its_flow_count_instead_of_a_chip() {
    let all = flows();
    let stats = node_stats("model", &all, &[]);
    assert_eq!(stats.flows, 1);
    assert!(stats.personal_data);
    assert_eq!(risk_chip(&stats), None);
    assert_eq!(
        node_label(&nodes()[3], &stats),
        "Model host, Service, 1 flow, 0 open risks"
    );
}

#[test]
fn a_flow_crossing_two_boundaries_lists_both_and_a_flow_inside_one_says_so() {
    let all = flows();
    let b = boundaries();
    let crossed = crossed_boundaries(&all[2], &b);
    assert_eq!(crossed.len(), 2);
    assert_eq!(
        flow_boundary_line(&all[2], &b),
        "Crosses Our cloud and Model vendor"
    );
    assert_eq!(flow_boundary_line(&all[1], &b), "Stays inside Our cloud");
    assert_eq!(node_boundary_line("customer", &b), "Outside every boundary");
    assert_eq!(node_boundary_line("agent", &b), "Inside Our cloud");
}

#[test]
fn personal_line_covers_each_combination() {
    let mut pii = flow("p", "a", "b", DataClass::Pii);
    assert_eq!(personal_line(&pii), "Personal data sent as is");
    pii.redacted = true;
    assert_eq!(personal_line(&pii), "Personal data redacted before sending");
    let plain = flow("q", "a", "b", DataClass::Internal);
    assert_eq!(personal_line(&plain), "No personal data in this flow");
}

#[test]
fn the_square_label_states_the_risk_fixed_once_it_is_resolved() {
    let all = flows();
    let open = square_label(&all[3], "Ticket store", "Triage agent", &[]);
    assert!(open.ends_with("Medium risk, Old case data comes back unfiltered"));
    let fixed = square_label(
        &all[3],
        "Ticket store",
        "Triage agent",
        &["lookup".to_string()],
    );
    assert!(fixed.ends_with("Medium risk, Old case data comes back unfiltered, fixed"));
}

#[test]
fn the_live_region_announces_the_traced_flow_or_says_the_trace_is_held() {
    let all = flows();
    let announced = trace_announcement(&all[0], "Customer", "Triage agent", &[], false);
    assert_eq!(
        announced,
        "Tracing intake, from Customer to Triage agent. High risk: Card numbers reach the model unmasked."
    );
    let quiet = trace_announcement(&all[1], "Triage agent", "Ticket store", &[], false);
    assert_eq!(
        quiet,
        "Tracing case, from Triage agent to Ticket store. No risk."
    );
    let held = trace_announcement(&all[1], "Triage agent", "Ticket store", &[], true);
    assert_eq!(held, "Tracing paused while a card is open.");
}

#[test]
fn parallel_flows_between_one_pair_take_lanes_on_either_side_of_the_line() {
    let forward = flow("one", "a", "b", DataClass::Internal);
    let second = flow("two", "a", "b", DataClass::Internal);
    let back = flow("three", "b", "a", DataClass::Internal);
    let lanes = lane_offsets(&[forward, second, back]);
    assert_eq!(lanes, vec![-14.0, 0.0, 14.0]);
}

#[test]
fn a_connector_leaves_each_card_on_its_edge_and_a_self_loop_is_not_drawn() {
    let rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 200.0,
        h: 100.0,
    };
    let right = anchor(rect, Point { x: 1000.0, y: 50.0 });
    assert!((right.x - 200.0).abs() < 1e-9);
    assert!((right.y - 50.0).abs() < 1e-9);
    let down = anchor(rect, Point { x: 100.0, y: 900.0 });
    assert!((down.y - 100.0).abs() < 1e-9);

    let nodes = nodes();
    let looped = vec![flow("self", "agent", "agent", DataClass::Internal)];
    assert_eq!(flow_paths(&nodes, &looped), vec![None]);
    let dangling = vec![flow("gone", "agent", "nobody", DataClass::Internal)];
    assert_eq!(flow_paths(&nodes, &dangling), vec![None]);
}

#[test]
fn the_arrival_fill_enters_from_the_side_the_sender_sits_on() {
    let left = Rect {
        x: 0.0,
        y: 0.0,
        w: 200.0,
        h: 100.0,
    };
    let right = Rect {
        x: 400.0,
        y: 0.0,
        w: 200.0,
        h: 100.0,
    };
    assert_eq!(approach(left, right), (1.0, 0.0));
    assert_eq!(approach(right, left), (-1.0, 0.0));
    let below = Rect {
        x: 0.0,
        y: 400.0,
        w: 200.0,
        h: 100.0,
    };
    assert_eq!(approach(below, left), (0.0, -1.0));
}

#[test]
fn the_map_never_scales_above_natural_and_never_below_the_minimum() {
    assert_eq!(fit_scale(None, 900.0), 1.0);
    assert_eq!(fit_scale(Some(1200.0), 900.0), 1.0);
    assert_eq!(fit_scale(Some(450.0), 900.0), MIN_SCALE);
    assert!((fit_scale(Some(720.0), 900.0) - 0.8).abs() < 1e-9);
}

#[test]
fn the_canvas_grows_with_the_grid_and_leaves_room_for_an_open_card() {
    let nodes = nodes();
    let (w, h) = canvas_size(&nodes);
    assert!(w >= node_rect(&nodes[3]).x + node_rect(&nodes[3]).w);
    assert!(h > node_rect(&nodes[0]).y + node_rect(&nodes[0]).h + 200.0);
}

#[test]
fn a_boundary_region_wraps_its_nodes_and_is_absent_when_none_is_on_the_grid() {
    let nodes = nodes();
    let b = boundaries();
    let region = region_rect(&b[0], &nodes).expect("region");
    let agent = node_rect(&nodes[1]);
    let tickets = node_rect(&nodes[2]);
    assert!(region.x <= agent.x && region.y <= agent.y);
    assert!(region.x + region.w >= tickets.x + tickets.w);
    let empty = Boundary {
        id: "none".into(),
        label: "None".into(),
        nodes: vec!["ghost".into()],
    };
    assert!(region_rect(&empty, &nodes).is_none());
}

#[test]
fn the_arrow_has_its_tip_on_the_receiver_edge() {
    let points = arrow_points(Point { x: 0.0, y: 0.0 }, Point { x: 100.0, y: 0.0 });
    let pairs: Vec<&str> = points.split(' ').collect();
    assert_eq!(pairs.len(), 3);
    assert!(pairs[0].starts_with("100.0,0.0"));
}

#[test]
fn lists_read_with_commas_and_and_and_the_empty_list_is_blank() {
    assert_eq!(join_list(&[]), "");
    assert_eq!(join_list(&["A"]), "A");
    assert_eq!(join_list(&["A", "B"]), "A and B");
    assert_eq!(join_list(&["A", "B", "C"]), "A, B and C");
}

#[test]
fn a_node_logo_and_tags_do_not_change_the_grid_position() {
    let mut a = node("a", "A", NodeKind::Store, 2.5, 1.0);
    a.logo = Some(Logo::Url("https://example.com/mark.png".into()));
    a.tags = vec!["x".into()];
    let rect = node_rect(&a);
    assert!((rect.x - (24.0 + 2.5 * 280.0)).abs() < 1e-9);
    assert!((rect.y - (24.0 + 168.0)).abs() < 1e-9);
}
