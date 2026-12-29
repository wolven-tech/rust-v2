use crate::common::{render, rule_body};
use dioxus::prelude::*;
use rv2_kit::agents::tool_call_network::{
    Condition, Entity, Exchange, ExchangeResult, NodeRole, ToolCallNetwork, attention_counts,
    exchange_phrase, exchanges_last_minute, first_in_condition, layout, link_activity, link_width,
    neighbourhood, node_name, recent_exchanges, text_summary,
};
use std::collections::BTreeMap;

#[test]
fn exchange_counts_read_as_singular_or_plural() {
    assert_eq!(exchange_phrase(1), "1 exchange");
    assert_eq!(exchange_phrase(0), "0 exchanges");
    assert_eq!(exchange_phrase(3), "3 exchanges");
}

fn entity(id: &str, role: NodeRole, centre: bool, condition: Condition) -> Entity {
    Entity {
        id: id.to_string(),
        name: id.to_string(),
        node_role: role,
        compact_label: None,
        glyph: None,
        summary_line: None,
        condition,
        activity: None,
        spend: None,
        is_centre: centre,
    }
}

#[test]
fn centre_agent_sits_in_the_middle_and_tools_ring_outside() {
    let entities = vec![
        entity("planner", NodeRole::Agent, true, Condition::Working),
        entity("coder", NodeRole::Agent, false, Condition::Idle),
        entity("search", NodeRole::Tool, false, Condition::Idle),
    ];
    let placed = layout(&entities, &[("planner".to_string(), "search".to_string())]);
    let centre = placed.iter().find(|(id, _, _)| id == "planner").unwrap();
    assert_eq!((centre.1, centre.2), (500.0, 500.0));
    let tool = placed.iter().find(|(id, _, _)| id == "search").unwrap();
    let dist = ((tool.1 - 500.0).powi(2) + (tool.2 - 500.0).powi(2)).sqrt();
    assert!((dist - 400.0).abs() < 1e-6);
}

#[test]
fn outer_tools_are_spaced_wider_than_a_node_and_inside_the_square() {
    let mut entities = vec![entity("planner", NodeRole::Agent, true, Condition::Working)];
    let mut links = Vec::new();
    for i in 0..6 {
        let id = format!("tool{i}");
        entities.push(entity(&id, NodeRole::Tool, false, Condition::Idle));
        links.push(("planner".to_string(), id));
    }
    let placed = layout(&entities, &links);
    let outer: Vec<(f64, f64)> = placed
        .iter()
        .filter(|(id, _, _)| id.starts_with("tool"))
        .map(|(_, x, y)| (*x, *y))
        .collect();
    for (i, a) in outer.iter().enumerate() {
        assert!(
            (95.0..=905.0).contains(&a.0) && (70.0..=930.0).contains(&a.1),
            "{a:?}"
        );
        for b in &outer[i + 1..] {
            let d = ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
            assert!(d >= 190.0, "{a:?} {b:?} {d}");
        }
    }
}

#[test]
fn exchange_counts_neighbourhood_and_text_summary() {
    let exchanges = vec![Exchange {
        id: "e1".to_string(),
        from_id: "planner".to_string(),
        to_id: "search".to_string(),
        sent_at_ms: 90_000,
        result: ExchangeResult::Ok,
        caption: None,
        latency_ms: Some(1200),
    }];
    assert_eq!(exchanges_last_minute(&exchanges, "search", 120_000), 1);
    assert_eq!(exchanges_last_minute(&exchanges, "search", 400_000), 0);
    assert_eq!(
        neighbourhood(&[], &exchanges, "planner"),
        vec!["search".to_string()]
    );
    assert_eq!(link_width(0), 1.0);
    let entities = vec![entity("search", NodeRole::Tool, false, Condition::Waiting)];
    assert_eq!(
        text_summary(&entities, &exchanges, 120_000)[0],
        "search: Needs you, 1 exchange in the last minute; contacted planner (1)"
    );
    assert_eq!(attention_counts(&entities), (1, 0));
}

#[test]
fn network_renders_needs_you_text_and_a_hidden_list() {
    let html = render(|| {
        let entities = vec![
            entity("planner", NodeRole::Agent, true, Condition::Working),
            entity("person", NodeRole::User, false, Condition::Waiting),
        ];
        rsx! { ToolCallNetwork { entities: entities } }
    });
    assert!(html.contains("Needs you"));
    assert!(html.contains("person: Needs you, 0 exchanges in the last minute"));
}

const TCN_CSS: &str = include_str!("../../assets/tool-call-network.css");

fn tcn_narrow_block() -> &'static str {
    let rest = &TCN_CSS[TCN_CSS
        .find("@container (max-width: 420px)")
        .expect("narrow block")..];
    &rest[..rest.find("@media").unwrap_or(rest.len())]
}

fn tcn_dark_block() -> &'static str {
    let rest = &TCN_CSS[TCN_CSS
        .find("[data-theme=\"dark\"] .kit-tcn,")
        .expect("dark block")..];
    &rest[..=rest.find('}').expect("dark block end")]
}

fn tcn_narrow_app() -> Element {
    let ent = |id: &str, name: &str, role: NodeRole, condition: Condition, centre: bool| Entity {
        name: name.into(),
        spend: Some(0.05),
        ..entity(id, role, centre, condition)
    };
    let exchange = |id: &str, from: &str, to: &str, result: ExchangeResult| Exchange {
        latency_ms: Some(900),
        ..sent(id, from, to, 1_000_000, result)
    };
    let entities = vec![
        ent(
            "orchestrator",
            "Orchestrator",
            NodeRole::Agent,
            Condition::Working,
            true,
        ),
        ent(
            "researcher",
            "Researcher",
            NodeRole::Agent,
            Condition::Working,
            false,
        ),
        ent(
            "analyst",
            "Analyst",
            NodeRole::Agent,
            Condition::Waiting,
            false,
        ),
        ent("coder", "Coder", NodeRole::Agent, Condition::Idle, false),
        ent(
            "search",
            "Web search",
            NodeRole::Tool,
            Condition::Idle,
            false,
        ),
        ent(
            "database",
            "Database",
            NodeRole::Tool,
            Condition::Error,
            false,
        ),
        ent("slack", "Slack", NodeRole::Tool, Condition::Done, false),
        ent("you", "You", NodeRole::User, Condition::Idle, false),
    ];
    let links = [
        ("orchestrator", "researcher"),
        ("orchestrator", "analyst"),
        ("orchestrator", "coder"),
        ("orchestrator", "you"),
        ("researcher", "search"),
        ("analyst", "database"),
        ("coder", "slack"),
    ]
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .to_vec();
    let exchanges = vec![
        exchange("x1", "orchestrator", "researcher", ExchangeResult::Ok),
        exchange("x2", "analyst", "you", ExchangeResult::Pending),
        exchange("x3", "analyst", "database", ExchangeResult::Error),
    ];
    rsx! {
        ToolCallNetwork {
            entities,
            links,
            exchanges,
            clock_now_ms: Some(1_000_000),
        }
    }
}

#[test]
fn narrow_canvas_keeps_both_rings_and_one_link_per_linked_pair() {
    let html = render(tcn_narrow_app);
    let layer = html
        .split("kit-tcn__links--narrow")
        .nth(1)
        .expect("narrow link layer");
    let layer = layer.split("</svg>").next().expect("narrow layer end");
    // Seven declared links, plus the analyst-to-person pair that exchange x2 adds.
    assert_eq!(layer.matches("<line").count(), 8);
    assert!(
        html.contains("kit-tcn__sr"),
        "the text list stays in the DOM"
    );
}

#[test]
fn every_node_carries_a_narrow_position_beside_its_wide_one() {
    let html = render(tcn_narrow_app);
    assert_eq!(html.matches("--kit-tcn-nx:").count(), 8);
    assert_eq!(html.matches("--kit-tcn-x:").count(), 8);
}

#[test]
fn narrow_canvas_is_taller_than_wide() {
    assert!(tcn_narrow_block().contains("aspect-ratio: 1 / 1.44;"));
}

#[test]
fn narrow_rings_are_ellipses_drawn_by_the_canvas_background() {
    assert_eq!(
        tcn_narrow_block()
            .matches("radial-gradient(ellipse closest-side")
            .count(),
        2
    );
}

#[test]
fn narrow_node_positions_are_clamped_inside_the_canvas() {
    let block = tcn_narrow_block();
    assert!(block.contains(
        "left: clamp(calc(var(--kit-tcn-node-w) / 2), var(--kit-tcn-nx), calc(100% - var(--kit-tcn-node-w) / 2));"
    ));
    assert!(block.contains(
        "top: clamp(calc(var(--kit-tcn-node-h) / 2), var(--kit-tcn-ny), calc(100% - var(--kit-tcn-node-h) / 2));"
    ));
}

#[test]
fn every_exchange_kind_renders_its_own_pulse_kind() {
    let html = render(tcn_narrow_app);
    for kind in ["request", "reply", "waiting", "error"] {
        assert!(html.contains(&format!("data-kind=\"{kind}\"")), "{kind}");
    }
}

#[test]
fn done_node_renders_a_done_badge_with_its_text() {
    let html = render(tcn_narrow_app);
    assert!(html.contains("kit-tcn__badge\" aria-hidden=\"true\">Done<"));
}

#[test]
fn narrow_card_is_a_bottom_sheet_that_scrolls_inside_itself() {
    let block = tcn_narrow_block();
    let card = &block[block.find(".kit-tcn__card {").expect("narrow card rule")..];
    let card = &card[..card.find('}').expect("card rule end")];
    assert!(card.contains("max-height: 50vh"));
    assert!(card.contains("overflow-y: auto"));
    assert!(card.contains("border-radius: var(--kit-radius-card) var(--kit-radius-card) 0 0"));
}

#[test]
fn narrow_labels_wrap_at_word_boundaries_instead_of_truncating() {
    let block = tcn_narrow_block();
    assert!(block.contains("text-overflow: clip"));
    assert!(block.contains("overflow-wrap: normal"));
    assert!(!block.contains("overflow-wrap: anywhere"));
}

#[test]
fn narrow_header_drops_no_counts_and_its_chips_wrap() {
    assert!(!tcn_narrow_block().contains(".kit-tcn__stat"));
    assert!(TCN_CSS.contains("flex-wrap: wrap;"));
}

#[test]
fn dark_theme_overrides_set_the_link_node_badge_and_centre_tokens() {
    let dark = tcn_dark_block();
    for token in [
        "--kit-tcn-link:",
        "--kit-tcn-node-bg:",
        "--kit-tcn-node-line:",
        "--kit-tcn-warn-ink:",
        "--kit-tcn-fault-ink:",
        "--kit-tcn-ok-ink:",
        "--kit-tcn-centre:",
    ] {
        assert!(dark.contains(token), "{token}");
    }
}

#[test]
fn dark_idle_link_is_ink_mixed_against_the_canvas_ground() {
    assert!(
        tcn_dark_block()
            .contains("--kit-tcn-link: color-mix(in srgb, var(--kit-ink) 34%, var(--kit-ground));")
    );
}

#[test]
fn each_exchange_kind_has_its_own_glow_token_and_shape() {
    for kind in ["request", "reply", "waiting", "error"] {
        assert!(
            TCN_CSS.contains(&format!("--kit-tcn-glow-{kind}:")),
            "{kind}"
        );
    }
    for kind in ["reply", "waiting", "error"] {
        assert!(
            TCN_CSS.contains(&format!(".kit-tcn__pulse[data-kind=\"{kind}\"]")),
            "{kind}"
        );
    }
}

#[test]
fn centre_glow_is_a_canvas_gradient_token_in_both_themes() {
    assert!(TCN_CSS.contains("radial-gradient(ellipse at 50% 50%, var(--kit-tcn-centre)"));
    assert!(TCN_CSS.contains("--kit-tcn-centre: color-mix"));
    assert!(tcn_dark_block().contains("--kit-tcn-centre:"));
}

#[test]
fn tool_call_network_stylesheet_declares_no_literal_colour() {
    assert!(!TCN_CSS.contains('#'));
    assert!(!TCN_CSS.contains("rgb("));
    assert!(!TCN_CSS.contains("hsl("));
}

const NOW: u64 = 1_000_000;

fn node(
    id: &str,
    name: &str,
    role: NodeRole,
    condition: Condition,
    centre: bool,
    activity: Option<&str>,
) -> Entity {
    Entity {
        id: id.to_string(),
        name: name.to_string(),
        node_role: role,
        compact_label: None,
        glyph: None,
        summary_line: None,
        condition,
        activity: activity.map(str::to_string),
        spend: Some(0.05),
        is_centre: centre,
    }
}

fn exchange(
    id: &str,
    from: &str,
    to: &str,
    ago_ms: u64,
    result: ExchangeResult,
    latency: Option<u64>,
) -> Exchange {
    Exchange {
        id: id.to_string(),
        from_id: from.to_string(),
        to_id: to.to_string(),
        sent_at_ms: NOW - ago_ms,
        result,
        caption: None,
        latency_ms: latency,
    }
}

/// The gallery's graph: four agents, six tools and one person, ten links, five exchanges.
fn demo_entities() -> Vec<Entity> {
    vec![
        node(
            "orchestrator",
            "Orchestrator",
            NodeRole::Agent,
            Condition::Working,
            true,
            Some("Planning the brief"),
        ),
        node(
            "researcher",
            "Researcher",
            NodeRole::Agent,
            Condition::Working,
            false,
            Some("Reading competitor pages"),
        ),
        node(
            "analyst",
            "Analyst",
            NodeRole::Agent,
            Condition::Waiting,
            false,
            Some("Needs a threshold decision"),
        ),
        node(
            "coder",
            "Coder",
            NodeRole::Agent,
            Condition::Idle,
            false,
            None,
        ),
        node(
            "search",
            "Web search",
            NodeRole::Tool,
            Condition::Idle,
            false,
            None,
        ),
        node(
            "notion",
            "Notion",
            NodeRole::Tool,
            Condition::Idle,
            false,
            None,
        ),
        node(
            "database",
            "Database",
            NodeRole::Tool,
            Condition::Error,
            false,
            None,
        ),
        node(
            "calendar",
            "Calendar",
            NodeRole::Tool,
            Condition::Idle,
            false,
            None,
        ),
        node(
            "github",
            "GitHub",
            NodeRole::Tool,
            Condition::Idle,
            false,
            None,
        ),
        node(
            "slack",
            "Slack",
            NodeRole::Tool,
            Condition::Done,
            false,
            None,
        ),
        node("you", "You", NodeRole::User, Condition::Idle, false, None),
    ]
}

fn demo_links() -> Vec<(String, String)> {
    [
        ("orchestrator", "researcher"),
        ("orchestrator", "analyst"),
        ("orchestrator", "coder"),
        ("orchestrator", "you"),
        ("researcher", "search"),
        ("researcher", "notion"),
        ("analyst", "database"),
        ("analyst", "calendar"),
        ("coder", "github"),
        ("coder", "slack"),
    ]
    .map(|(from, to)| (from.to_string(), to.to_string()))
    .to_vec()
}

fn demo_exchanges() -> Vec<Exchange> {
    vec![
        exchange(
            "x1",
            "orchestrator",
            "researcher",
            40_000,
            ExchangeResult::Ok,
            Some(1_800),
        ),
        exchange(
            "x2",
            "researcher",
            "search",
            30_000,
            ExchangeResult::Ok,
            Some(640),
        ),
        exchange(
            "x3",
            "analyst",
            "database",
            12_000,
            ExchangeResult::Error,
            Some(4_200),
        ),
        exchange(
            "x4",
            "coder",
            "github",
            20_000,
            ExchangeResult::Ok,
            Some(2_400),
        ),
        exchange(
            "x5",
            "orchestrator",
            "researcher",
            3_000,
            ExchangeResult::Pending,
            None,
        ),
    ]
}

fn demo_app() -> Element {
    rsx! {
        ToolCallNetwork {
            entities: demo_entities(),
            links: demo_links(),
            exchanges: demo_exchanges(),
            clock_now_ms: Some(NOW),
        }
    }
}

fn error_app() -> Element {
    rsx! {
        ToolCallNetwork {
            entities: vec![
                node("agent", "Agent", NodeRole::Agent, Condition::Working, true, None),
                node("db", "Database", NodeRole::Tool, Condition::Error, false, None),
            ],
            links: vec![("agent".to_string(), "db".to_string())],
            exchanges: vec![exchange("e1", "agent", "db", 3_000, ExchangeResult::Error, None)],
            clock_now_ms: Some(NOW),
        }
    }
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

fn demo_positions() -> BTreeMap<String, (f64, f64)> {
    layout(&demo_entities(), &demo_links())
        .into_iter()
        .map(|(id, x, y)| (id, (x, y)))
        .collect()
}

#[test]
fn orchestrator_is_centred_and_inner_agents_sit_on_the_inner_ring() {
    let pos = demo_positions();
    let centre = (500.0, 500.0);
    assert_eq!(pos["orchestrator"], centre);
    for agent in ["researcher", "analyst", "coder"] {
        assert!(
            (distance(pos[agent], centre) - 230.0).abs() < 1e-6,
            "{agent}"
        );
    }
}

#[test]
fn six_tools_and_the_person_sit_on_the_outer_ring() {
    let pos = demo_positions();
    let centre = (500.0, 500.0);
    for id in [
        "search", "notion", "database", "calendar", "github", "slack", "you",
    ] {
        assert!((distance(pos[id], centre) - 400.0).abs() < 1e-6, "{id}");
    }
    assert_eq!(pos.len(), 11);
}

#[test]
fn text_list_names_all_eleven_nodes_with_condition_and_exchange_count() {
    let lines = text_summary(&demo_entities(), &demo_exchanges(), NOW);
    assert_eq!(lines.len(), 11);
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("Orchestrator: Working, 2 exchanges in the last minute"))
    );
    assert!(lines.iter().any(|l| {
        l.starts_with("Analyst: Needs you, 1 exchange in the last minute; contacted Database (1)")
    }));
}

#[test]
fn header_chips_read_needs_you_one_and_failed_one_at_rest() {
    let html = render(demo_app);
    assert!(html.contains("Needs you 1"));
    assert!(html.contains("Failed 1"));
}

#[test]
fn waiting_node_shows_the_needs_you_badge() {
    let html = render(demo_app);
    assert!(html.contains("data-condition=\"waiting\""));
    assert!(html.contains("kit-tcn__badge\" aria-hidden=\"true\">Needs you<"));
}

#[test]
fn chip_opens_the_first_node_in_its_condition() {
    let entities = demo_entities();
    assert_eq!(
        first_in_condition(&entities, Condition::Waiting).as_deref(),
        Some("analyst")
    );
    assert_eq!(
        first_in_condition(&entities, Condition::Error).as_deref(),
        Some("database")
    );
}

#[test]
fn analyst_card_lists_its_exchange_with_target_and_duration() {
    let entities = demo_entities();
    let exchanges = demo_exchanges();
    assert_eq!(
        recent_exchanges(&entities, &exchanges, "analyst", 3),
        vec![(
            "x3".to_string(),
            "Database".to_string(),
            "4.2 s".to_string()
        )]
    );
    let analyst = entities.iter().find(|e| e.id == "analyst").unwrap();
    assert!(node_name(analyst, 1).contains("Needs you"));
}

#[test]
fn each_outer_node_has_one_link_and_no_two_outer_nodes_link() {
    let entities = demo_entities();
    let links = demo_links();
    let outer: Vec<&str> = entities
        .iter()
        .filter(|e| e.node_role != NodeRole::Agent)
        .map(|e| e.id.as_str())
        .collect();
    for id in &outer {
        let degree = links.iter().filter(|(a, b)| a == id || b == id).count();
        assert_eq!(degree, 1, "{id}");
    }
    for (a, b) in &links {
        assert!(
            !(outer.contains(&a.as_str()) && outer.contains(&b.as_str())),
            "{a}-{b}"
        );
    }
}

fn orient(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

fn segments_cross(a: ((f64, f64), (f64, f64)), b: ((f64, f64), (f64, f64))) -> bool {
    let d1 = orient(b.0, b.1, a.0);
    let d2 = orient(b.0, b.1, a.1);
    let d3 = orient(a.0, a.1, b.0);
    let d4 = orient(a.0, a.1, b.1);
    d1 * d2 < 0.0 && d3 * d4 < 0.0
}

#[test]
fn no_two_links_cross_in_the_demo_layout() {
    let pos = demo_positions();
    let links = demo_links();
    for (i, (a1, a2)) in links.iter().enumerate() {
        for (b1, b2) in &links[i + 1..] {
            if a1 == b1 || a1 == b2 || a2 == b1 || a2 == b2 {
                continue;
            }
            let a = (pos[a1], pos[a2]);
            let b = (pos[b1], pos[b2]);
            assert!(!segments_cross(a, b), "{a1}-{a2} crosses {b1}-{b2}");
        }
    }
}

/// Checks every pair of node boxes at a canvas `canvas_px` wide. Nodes are 17.6% of the canvas
/// wide; `height_px` gives each node's rendered height in px.
fn assert_no_node_overlaps(canvas_px: f64, height_px: impl Fn(&Entity) -> f64) {
    let scale = canvas_px / 1000.0;
    let width = 176.0;
    let entities = demo_entities();
    let height = |id: &str| {
        let entity = entities.iter().find(|e| e.id == id).unwrap();
        height_px(entity) / scale
    };
    let pos = demo_positions();
    let ids: Vec<&String> = pos.keys().collect();
    for (i, a) in ids.iter().enumerate() {
        for b in &ids[i + 1..] {
            let dx = (pos[*a].0 - pos[*b].0).abs();
            let dy = (pos[*a].1 - pos[*b].1).abs();
            assert!(
                dx >= width || dy >= (height(a) + height(b)) / 2.0,
                "{a} overlaps {b}: dx={dx:.1} dy={dy:.1}"
            );
        }
    }
}

#[test]
fn no_two_node_boxes_overlap_at_the_widest_canvas() {
    // 600 px container less 16 px padding and 1 px border each side.
    assert_no_node_overlaps(566.0, |_| 96.0);
}

#[test]
fn no_two_node_boxes_overlap_at_the_narrowest_canvas_beside_the_tree() {
    // 421 px container, the first width below the stacked list: canvas 387 px, role line hidden.
    assert_no_node_overlaps(387.0, |e| match e.condition {
        Condition::Waiting | Condition::Error => 81.0,
        _ => 62.0,
    });
}

#[test]
fn error_exchange_sends_a_critical_return_pulse_and_flashes_its_link() {
    let html = render(error_app);
    assert_eq!(html.matches("data-phase=\"out\"").count(), 1);
    assert_eq!(html.matches("data-phase=\"back\"").count(), 1);
    assert!(html.contains("data-result=\"error\""));
    assert!(html.contains("data-flash=\"true\""));
}

fn sent(id: &str, from: &str, to: &str, at: u64, result: ExchangeResult) -> Exchange {
    Exchange {
        id: id.to_string(),
        from_id: from.to_string(),
        to_id: to.to_string(),
        sent_at_ms: at,
        result,
        caption: None,
        latency_ms: None,
    }
}

#[test]
fn a_link_is_busy_only_with_exchanges_in_the_minute_up_to_now() {
    let exchanges = vec![
        sent("old", "a", "b", 10_000, ExchangeResult::Error),
        sent("now", "b", "a", 100_000, ExchangeResult::Ok),
        sent("later", "a", "b", 200_000, ExchangeResult::Error),
    ];
    assert_eq!(link_activity(&exchanges, "a", "b", 100_000), (1, false));
    assert_eq!(link_activity(&exchanges, "a", "b", 0), (0, false));
    assert_eq!(link_activity(&exchanges, "a", "b", 200_000), (1, true));
}

#[test]
fn the_text_list_formats_spend_with_the_host_formatter() {
    let html = render(|| {
        let mut planner = entity("planner", NodeRole::Agent, true, Condition::Working);
        planner.spend = Some(1.5);
        rsx! {
            ToolCallNetwork {
                entities: vec![planner],
                format_spend: Callback::new(|v: f64| format!("EUR {v:.2}")),
            }
        }
    });
    assert!(html.contains("; spend EUR 1.50"), "{html}");
    assert!(!html.contains("; spend $"));
}

/// The markup from the legend's list to the visually hidden text list.
fn legend_markup(html: &str) -> &str {
    let start = html.find("class=\"kit-tcn__legend\"").expect("legend list");
    let end = html.find("class=\"kit-tcn__sr\"").expect("text list");
    &html[start..end]
}

fn network_entities() -> Vec<Entity> {
    let named = |id: &str, name: &str, role: NodeRole, centre: bool| Entity {
        name: name.to_string(),
        ..entity(id, role, centre, Condition::Idle)
    };
    vec![
        named("orch", "Orchestrator", NodeRole::Agent, true),
        named("search", "Search", NodeRole::Tool, false),
        named("you", "You", NodeRole::User, false),
    ]
}

fn network_at_rest() -> Element {
    rsx! {
        ToolCallNetwork { entities: network_entities() }
    }
}

/// One exchange of each pulse kind: request and reply, error, and waiting on the person.
fn network_with_every_kind() -> Element {
    rsx! {
        ToolCallNetwork {
            entities: network_entities(),
            exchanges: vec![
                exchange("x1", "orch", "search", NOW, ExchangeResult::Ok, Some(300)),
                exchange("x2", "orch", "search", NOW, ExchangeResult::Error, None),
                exchange("x3", "orch", "you", NOW, ExchangeResult::Pending, None),
            ],
        }
    }
}

#[test]
fn legend_follows_the_canvas_and_precedes_the_text_list() {
    let html = render(network_at_rest);
    let canvas = html.find("class=\"kit-tcn__canvas\"").expect("canvas");
    let legend = html.find("class=\"kit-tcn__legend\"").expect("legend");
    let text = html.find("class=\"kit-tcn__sr\"").expect("text list");
    assert!(canvas < legend && legend < text, "{html}");
}

#[test]
fn legend_lists_request_reply_needs_you_and_failed_in_order_with_no_traffic() {
    let html = render(network_at_rest);
    let legend = legend_markup(&html);
    assert_eq!(
        legend.matches("class=\"kit-tcn__legend-item\"").count(),
        4,
        "{legend}"
    );
    let request = legend.find(">Request<").expect("request label");
    let reply = legend.find(">Reply<").expect("reply label");
    let waiting = legend.find(">Needs you<").expect("needs you label");
    let failed = legend.find(">Failed<").expect("failed label");
    assert!(
        request < reply && reply < waiting && waiting < failed,
        "{legend}"
    );
    assert!(!html.contains("kit-tcn__pulse"), "{html}");
}

#[test]
fn legend_labels_are_plain_text_and_its_marks_are_hidden_from_assistive_technology() {
    let html = render(network_at_rest);
    let legend = legend_markup(&html);
    assert_eq!(
        legend.matches("class=\"kit-tcn__legend-label\"").count(),
        4,
        "{legend}"
    );
    assert_eq!(
        legend.matches("class=\"kit-tcn__mark\"").count(),
        4,
        "{legend}"
    );
    assert_eq!(
        legend.matches("aria-hidden=\"true\"").count(),
        4,
        "{legend}"
    );
    assert!(legend.contains("aria-label=\"Exchange kinds\""), "{legend}");
}

#[test]
fn each_legend_mark_carries_the_data_kind_of_a_pulse_on_the_canvas() {
    let html = render(network_with_every_kind);
    let legend = legend_markup(&html);
    for kind in ["request", "reply", "waiting", "error"] {
        assert!(
            html.contains(&format!("data-kind=\"{kind}\"")),
            "no pulse of kind {kind}: {html}"
        );
        assert!(
            legend.contains(&format!("data-kind=\"{kind}\"")),
            "no legend mark of kind {kind}: {legend}"
        );
    }
}

#[test]
fn legend_marks_share_the_pulse_size_and_token_rules_and_never_travel() {
    let css = TCN_CSS;
    let shared = rule_body(css, ".kit-tcn__mark {");
    assert!(
        shared.contains("width: 8px") && shared.contains("height: 8px"),
        "{shared}"
    );
    assert!(shared.contains("background: var(--kit-accent)"), "{shared}");
    assert!(!shared.contains("animation"), "{shared}");
    assert!(!shared.contains("position"), "{shared}");
    let pulse = rule_body(css, ".kit-tcn__pulse {");
    assert!(pulse.contains("animation: kit-tcn-travel"), "{pulse}");
}

#[test]
fn one_shape_rule_styles_the_pulse_and_the_mark_of_each_kind() {
    let css = TCN_CSS;
    assert!(
        css.contains(".kit-tcn__pulse,") && css.contains(".kit-tcn__mark {"),
        "request shape is not shared"
    );
    for kind in ["reply", "waiting", "error"] {
        assert!(
            css.contains(&format!(".kit-tcn__pulse[data-kind=\"{kind}\"],"))
                && css.contains(&format!(".kit-tcn__mark[data-kind=\"{kind}\"] {{")),
            "{kind} rule is not shared"
        );
    }
    let reply = rule_body(css, ".kit-tcn__mark[data-kind=\"reply\"]");
    assert!(reply.contains("background: transparent"), "{reply}");
    assert!(reply.contains("border: 2px solid var(--kit-ok)"), "{reply}");
    assert!(reply.contains("--kit-tcn-glow-reply"), "{reply}");
    let waiting = rule_body(css, ".kit-tcn__mark[data-kind=\"waiting\"]");
    assert!(waiting.contains("transform: rotate(45deg)"), "{waiting}");
    assert!(waiting.contains("background: var(--kit-warn)"), "{waiting}");
    assert!(waiting.contains("--kit-tcn-glow-waiting"), "{waiting}");
    let error = rule_body(css, ".kit-tcn__mark[data-kind=\"error\"]");
    assert!(error.contains("border-radius: 2px"), "{error}");
    assert!(error.contains("background: var(--kit-fault)"), "{error}");
    assert!(error.contains("--kit-tcn-glow-error"), "{error}");
}

#[test]
fn legend_wraps_only_when_it_must_and_its_labels_never_break() {
    let css = TCN_CSS;
    let legend = rule_body(css, ".kit-tcn__legend {");
    assert!(legend.contains("flex-wrap: wrap"), "{legend}");
    assert!(!legend.contains("overflow"), "{legend}");
    let item = rule_body(css, ".kit-tcn__legend-item {");
    assert!(item.contains("white-space: nowrap"), "{item}");
    let label = rule_body(css, ".kit-tcn__legend-label {");
    assert!(label.contains("white-space: nowrap"), "{label}");
}

#[test]
fn legend_is_static_under_reduced_motion() {
    let css = TCN_CSS;
    assert!(rule_body(css, ".kit-tcn * {").contains("animation: none !important"));
}
