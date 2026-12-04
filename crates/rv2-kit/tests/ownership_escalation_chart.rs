//! Structure and logic checks for the ownership escalation chart: the hierarchy
//! and its cycle rule, escalation routing, counts and labels, keyboard moves,
//! and the SSR markup of the main states.

use dioxus::prelude::*;
use rv2_kit::agents::ownership_escalation_chart::{
    AgentStatus, Escalation, ModelRef, NavKey, Node, NodeKind, OwnershipEscalationChart, Route,
    Summary, ToolRef, accent_value, announcement, card_label, carrying, chain_to_top, child_counts,
    effective_status, hierarchy, identity_slot, next_card, pixel_cells, plural, request_counts,
    resolve_routes, safe_color, summary_parts, tally, tool_tiles, tree_fits, tree_min_width,
};

fn person(id: &str, name: &str, role: &str, parent: Option<&str>) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Person,
        name: name.into(),
        parent: parent.map(String::from),
        role: Some(role.into()),
        avatar: None,
        model: None,
        tools: Vec::new(),
        status: None,
        task: None,
        color: None,
    }
}

fn agent(id: &str, name: &str, parent: &str, status: Option<AgentStatus>) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Agent,
        name: name.into(),
        parent: Some(parent.into()),
        role: None,
        avatar: None,
        model: Some(ModelRef {
            name: "Model A".into(),
            maker_logo: None,
        }),
        tools: Vec::new(),
        status,
        task: None,
        color: None,
    }
}

fn tool(name: &str) -> ToolRef {
    ToolRef {
        name: name.into(),
        logo: None,
    }
}

/// Mara leads Jonas (finance) and Lena (support). Jonas owns the invoice agent,
/// which runs the refund agent. Lena owns two agents, one of them the triage agent.
fn sample_nodes() -> Vec<Node> {
    let mut ledger = agent(
        "ledger",
        "Invoice agent",
        "jonas",
        Some(AgentStatus::Working),
    );
    ledger.tools = vec![tool("Ledger"), tool("Mail")];
    ledger.task = Some("Matching duplicate charges".into());
    let refunds = agent(
        "refunds",
        "Refund agent",
        "ledger",
        Some(AgentStatus::Working),
    );
    let mut triage = agent("triage", "Triage agent", "lena", Some(AgentStatus::Working));
    triage.tools = ["Ticket", "Search", "Mail", "Chat", "Calendar"]
        .iter()
        .map(|t| tool(t))
        .collect();
    let knowledge = agent("kb", "Knowledge agent", "lena", None);
    vec![
        person("mara", "Mara Okafor", "Operations director", None),
        person("jonas", "Jonas Weber", "Finance lead", Some("mara")),
        person("lena", "Lena Ruiz", "Support lead", Some("mara")),
        ledger,
        refunds,
        triage,
        knowledge,
    ]
}

fn sample_escalations() -> Vec<Escalation> {
    vec![
        Escalation {
            id: "esc-refund".into(),
            from: "refunds".into(),
            to: None,
            label: Some("Approve refunds over 500".into()),
        },
        Escalation {
            id: "esc-human".into(),
            from: "triage".into(),
            to: Some("lena".into()),
            label: Some("Customer wants a human".into()),
        },
        Escalation {
            id: "esc-ghost".into(),
            from: "ghost".into(),
            to: None,
            label: Some("Ghost request".into()),
        },
    ]
}

fn index(nodes: &[Node], id: &str) -> usize {
    nodes.iter().position(|n| n.id == id).unwrap()
}

fn names(nodes: &[Node], order: &[usize]) -> Vec<String> {
    order.iter().map(|&i| nodes[i].name.clone()).collect()
}

#[test]
fn flattened_order_puts_each_parent_before_its_children_in_input_order() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    assert_eq!(
        names(&nodes, &h.order),
        [
            "Mara Okafor",
            "Jonas Weber",
            "Invoice agent",
            "Refund agent",
            "Lena Ruiz",
            "Triage agent",
            "Knowledge agent",
        ]
    );
    assert_eq!(h.roots, vec![index(&nodes, "mara")]);
}

#[test]
fn a_parent_cycle_lifts_its_first_node_and_places_every_node() {
    let nodes = vec![
        person("a", "A", "r", Some("b")),
        person("b", "B", "r", Some("a")),
        person("c", "C", "r", None),
    ];
    let h = hierarchy(&nodes);
    assert_eq!(h.order.len(), 3);
    assert_eq!(h.parent[index(&nodes, "a")], None);
    assert_eq!(h.parent[index(&nodes, "b")], Some(index(&nodes, "a")));
    assert_eq!(h.roots, vec![index(&nodes, "a"), index(&nodes, "c")]);
}

#[test]
fn a_self_parent_is_lifted_to_the_top() {
    let nodes = vec![person("solo", "Solo", "r", Some("solo"))];
    let h = hierarchy(&nodes);
    assert_eq!(h.roots, vec![0]);
    assert_eq!(h.order, vec![0]);
}

#[test]
fn a_parent_that_does_not_exist_reads_as_top_level() {
    let nodes = vec![agent("orphan", "Orphan", "nobody", None)];
    let h = hierarchy(&nodes);
    assert_eq!(h.roots, vec![0]);
}

#[test]
fn duplicate_ids_keep_the_first_occurrence_only() {
    let nodes = vec![
        person("x", "First", "r", None),
        person("x", "Second", "r", None),
    ];
    let h = hierarchy(&nodes);
    assert_eq!(h.order, vec![0]);
    assert_eq!(h.by_id.get("x"), Some(&0));
}

#[test]
fn escalation_without_a_target_routes_to_the_nearest_person_above() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    let routes = resolve_routes(&nodes, &h, &sample_escalations());
    let expected = Route {
        escalation: 0,
        from: index(&nodes, "refunds"),
        to: index(&nodes, "jonas"),
    };
    assert!(routes.contains(&expected));
}

#[test]
fn unknown_from_is_not_drawn_and_raises_nothing() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    let routes = resolve_routes(&nodes, &h, &sample_escalations());
    assert_eq!(routes.len(), 2);
    assert!(routes.iter().all(|r| r.escalation != 2));
}

#[test]
fn explicit_target_that_is_not_a_person_above_is_not_drawn() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    let escalations = vec![Escalation {
        id: "wrong-branch".into(),
        from: "refunds".into(),
        to: Some("lena".into()),
        label: None,
    }];
    assert!(resolve_routes(&nodes, &h, &escalations).is_empty());
}

#[test]
fn agent_target_is_not_drawn_because_requests_go_to_people() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    let escalations = vec![Escalation {
        id: "to-agent".into(),
        from: "refunds".into(),
        to: Some("ledger".into()),
        label: None,
    }];
    assert!(resolve_routes(&nodes, &h, &escalations).is_empty());
}

#[test]
fn a_reused_escalation_id_is_routed_once() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    let mut escalations = sample_escalations();
    escalations.push(escalations[0].clone());
    let routes = resolve_routes(&nodes, &h, &escalations);
    assert_eq!(routes.iter().filter(|r| r.escalation == 0).count(), 1);
    assert_eq!(routes.iter().filter(|r| r.escalation == 3).count(), 0);
}

#[test]
fn raised_and_incoming_counts_follow_the_routes() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    let routes = resolve_routes(&nodes, &h, &sample_escalations());
    let (raised, incoming) = request_counts(nodes.len(), &routes);
    assert_eq!(raised[index(&nodes, "refunds")], 1);
    assert_eq!(raised[index(&nodes, "triage")], 1);
    assert_eq!(incoming[index(&nodes, "jonas")], 1);
    assert_eq!(incoming[index(&nodes, "lena")], 1);
    assert_eq!(h.depth[index(&nodes, "refunds")], 3);
}

#[test]
fn a_request_marks_every_stem_on_its_path_up_to_the_person() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    let routes = resolve_routes(&nodes, &h, &sample_escalations());
    let lit = carrying(&h, &routes);
    assert!(lit[index(&nodes, "refunds")]);
    assert!(lit[index(&nodes, "ledger")]);
    assert!(!lit[index(&nodes, "jonas")]);
    assert!(!lit[index(&nodes, "kb")]);
}

#[test]
fn an_agent_with_an_open_request_reads_as_waiting_whatever_its_data_says() {
    let nodes = sample_nodes();
    let refunds = &nodes[index(&nodes, "refunds")];
    assert_eq!(effective_status(refunds, 1), AgentStatus::Waiting);
    assert_eq!(effective_status(refunds, 0), AgentStatus::Working);
    let knowledge = &nodes[index(&nodes, "kb")];
    assert_eq!(effective_status(knowledge, 0), AgentStatus::Idle);
}

#[test]
fn summary_counts_people_and_working_agents_out_of_all_agents() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    let routes = resolve_routes(&nodes, &h, &sample_escalations());
    let (raised, _) = request_counts(nodes.len(), &routes);
    let counts = tally(&nodes, &h, &raised);
    assert_eq!(
        counts,
        Summary {
            people: 3,
            agents: 4,
            working: 1,
        }
    );
    assert_eq!(
        summary_parts(counts),
        ("3 people".to_string(), "1 of 4 agents working".to_string())
    );
}

#[test]
fn an_empty_chart_reads_zero_people_and_zero_of_zero_agents() {
    let h = hierarchy(&[]);
    let counts = tally(&[], &h, &[]);
    assert_eq!(
        summary_parts(counts),
        ("0 people".to_string(), "0 of 0 agents working".to_string())
    );
}

#[test]
fn a_person_with_two_agents_below_is_counted_as_owning_two() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    let lena = index(&nodes, "lena");
    assert_eq!(child_counts(&nodes, &h, lena), (0, 2));
    assert_eq!(
        card_label(&nodes[lena], AgentStatus::Idle, 2, 0, 0),
        "Lena Ruiz, Support lead, Owns 2 agents"
    );
}

#[test]
fn a_person_leading_people_reads_the_count_of_people_led() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    let mara = index(&nodes, "mara");
    assert_eq!(child_counts(&nodes, &h, mara), (2, 0));
    assert_eq!(
        card_label(&nodes[mara], AgentStatus::Idle, 0, 2, 0),
        "Mara Okafor, Operations director, Leads 2 people"
    );
    assert_eq!(plural(1, "person", "people"), "1 person");
}

#[test]
fn an_agent_card_name_carries_status_model_tools_and_waiting_requests() {
    let nodes = sample_nodes();
    let triage = &nodes[index(&nodes, "triage")];
    assert_eq!(
        card_label(triage, AgentStatus::Waiting, 0, 0, 1),
        "Triage agent, Model A, Waiting, tools: Ticket, Search, Mail, Chat, Calendar, 1 waiting request"
    );
}

#[test]
fn tool_row_shows_four_marks_or_three_and_an_overflow_count() {
    assert_eq!(tool_tiles(4), (4, 0));
    assert_eq!(tool_tiles(5), (3, 2));
}

#[test]
fn the_announcement_names_the_agent_the_person_and_the_label() {
    assert_eq!(
        announcement(
            "Refund agent",
            "Jonas Weber",
            Some("Approve refunds over 500")
        ),
        "Refund agent is waiting for Jonas Weber: Approve refunds over 500."
    );
    assert_eq!(
        announcement("Refund agent", "Jonas Weber", None),
        "Refund agent is waiting for Jonas Weber."
    );
}

#[test]
fn arrow_keys_in_tree_view_go_up_to_parent_down_to_first_child_and_across_siblings() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    let jonas = index(&nodes, "jonas");
    let lena = index(&nodes, "lena");
    let mara = index(&nodes, "mara");
    let ledger = index(&nodes, "ledger");
    assert_eq!(next_card(&h, jonas, NavKey::Up, true), Some(mara));
    assert_eq!(next_card(&h, mara, NavKey::Down, true), Some(jonas));
    assert_eq!(next_card(&h, jonas, NavKey::Right, true), Some(lena));
    assert_eq!(next_card(&h, lena, NavKey::Left, true), Some(jonas));
    assert_eq!(next_card(&h, jonas, NavKey::Down, true), Some(ledger));
    assert_eq!(next_card(&h, mara, NavKey::Up, true), None);
}

#[test]
fn arrow_keys_in_list_view_step_the_flattened_order_and_nest_by_left_and_right() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    let jonas = index(&nodes, "jonas");
    let ledger = index(&nodes, "ledger");
    let kb = index(&nodes, "kb");
    assert_eq!(next_card(&h, jonas, NavKey::Down, false), Some(ledger));
    assert_eq!(next_card(&h, ledger, NavKey::Up, false), Some(jonas));
    assert_eq!(next_card(&h, ledger, NavKey::Left, false), Some(jonas));
    assert_eq!(next_card(&h, jonas, NavKey::Right, false), Some(ledger));
    assert_eq!(next_card(&h, jonas, NavKey::End, false), Some(kb));
    assert_eq!(
        next_card(&h, kb, NavKey::Home, true),
        Some(index(&nodes, "mara"))
    );
}

#[test]
fn the_tree_needs_its_leaf_row_width_and_fits_only_wider_canvases() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    // Lena's two leaves: 200 + 16 + 200. Mara's row: Jonas (200) + 16 + Lena (416).
    assert!((tree_min_width(&h) - 632.0).abs() < f64::EPSILON);
    assert!(tree_fits(&h, 666.0));
    assert!(!tree_fits(&h, 600.0));
}

#[test]
fn the_focus_chain_runs_from_a_card_up_to_the_top() {
    let nodes = sample_nodes();
    let h = hierarchy(&nodes);
    assert_eq!(
        chain_to_top(&h, index(&nodes, "refunds")),
        vec![
            index(&nodes, "refunds"),
            index(&nodes, "ledger"),
            index(&nodes, "jonas"),
            index(&nodes, "mara"),
        ]
    );
}

#[test]
fn the_host_colour_is_used_only_when_it_is_a_plain_css_value() {
    assert_eq!(safe_color("#2563eb").as_deref(), Some("#2563eb"));
    assert_eq!(
        safe_color("oklch(62% 0.14 290)").as_deref(),
        Some("oklch(62% 0.14 290)")
    );
    assert_eq!(safe_color("red; background: url(x)"), None);
    assert_eq!(safe_color("   "), None);
    let mut node = person("p", "P", "r", None);
    node.color = Some("javascript:alert(1)".into());
    assert_eq!(
        accent_value(&node),
        format!("var(--kit-id-{})", identity_slot("p"))
    );
}

#[test]
fn identity_slots_stay_within_the_six_kit_identities() {
    for id in ["mara", "jonas", "", "a much longer identifier"] {
        assert!((1..=6).contains(&identity_slot(id)));
    }
}

#[test]
fn the_pixel_mark_is_mirrored_left_to_right() {
    for id in ["mara", "jonas", "lena", "kb"] {
        let cells = pixel_cells(id);
        for row in 0..4 {
            for col in 0..4 {
                assert_eq!(cells[row * 4 + col], cells[row * 4 + 3 - col]);
            }
        }
    }
}

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn sample_chart() -> Element {
    rsx! {
        OwnershipEscalationChart {
            nodes: sample_nodes(),
            escalations: sample_escalations(),
            title: "Team",
        }
    }
}

fn empty_chart() -> Element {
    rsx! {
        OwnershipEscalationChart { nodes: Vec::new() }
    }
}

#[test]
fn ssr_shows_the_summary_bar_in_order_with_its_counts() {
    let html = render(sample_chart);
    assert!(html.contains("Team"));
    assert!(html.contains("3 people"));
    assert!(html.contains("1 of 4 agents working"));
    let title = html.find("Team").unwrap();
    let people = html.find("3 people").unwrap();
    let working = html.find("1 of 4 agents working").unwrap();
    assert!(title < people && people < working);
}

#[test]
fn ssr_person_with_two_agents_reads_owns_two_agents() {
    let html = render(sample_chart);
    assert!(html.contains("Owns 2 agents"));
    assert!(html.contains("Leads 2 people"));
}

#[test]
fn ssr_waiting_agent_carries_the_waiting_state_and_its_label() {
    let html = render(sample_chart);
    assert!(html.contains("aria-label=\"Refund agent, Model A, Waiting, 1 waiting request\""));
    assert!(html.contains("data-state=\"waiting\""));
}

#[test]
fn ssr_request_strip_appears_on_the_addressed_person_only() {
    let html = render(sample_chart);
    assert!(html.contains("Approve refunds over 500"));
    assert!(html.contains("Customer wants a human"));
    assert!(!html.contains("Ghost request"));
    assert!(html.contains("class=\"kit-osc__strip\""));
}

#[test]
fn ssr_without_handlers_shows_no_review_cue_and_no_action_buttons() {
    let html = render(sample_chart);
    assert!(!html.contains("kit-osc__strip-cue"));
    assert!(!html.contains("kit-osc__action"));
}

#[test]
fn ssr_renders_the_tree_roles_and_a_polite_live_region() {
    let html = render(sample_chart);
    assert!(html.contains("role=\"tree\""));
    assert!(html.contains("role=\"treeitem\""));
    assert!(html.contains("aria-level=\"1\""));
    assert!(html.contains("aria-live=\"polite\""));
}

#[test]
fn ssr_empty_chart_has_no_cards_and_zero_counts() {
    let html = render(empty_chart);
    assert!(html.contains("0 people"));
    assert!(html.contains("0 of 0 agents working"));
    assert!(!html.contains("kit-osc__item"));
    assert!(html.contains("Org chart"));
}

#[test]
fn ssr_tool_marks_collapse_past_four() {
    let html = render(sample_chart);
    assert!(html.contains("+2"));
}

#[test]
fn the_stylesheet_is_token_only_and_respects_reduced_motion() {
    let css = include_str!("../assets/ownership-escalation-chart.css");
    assert!(!css.contains('#'));
    assert!(!css.contains("rgb("));
    assert!(css.contains("@media (prefers-reduced-motion: reduce)"));
    assert!(css.contains(".kit-osc--list"));
}

#[test]
fn the_carrier_and_arrival_pulse_are_hidden_under_reduced_motion() {
    let css = include_str!("../assets/ownership-escalation-chart.css");
    let reduced = css
        .split("@media (prefers-reduced-motion: reduce)")
        .nth(1)
        .unwrap();
    assert!(reduced.contains(".kit-osc__carrier"));
    assert!(reduced.contains(".kit-osc__pulse"));
    assert!(reduced.contains(".kit-osc__sheen"));
}
