//! Amendment 10 (legend and narrow rest state): SSR markup and stylesheet checks.

use crate::common::{render, rule_body};
use dioxus::prelude::*;
use rv2_kit::agents::tool_call_network::{
    Condition, Entity, Exchange, ExchangeResult, NodeRole, ToolCallNetwork,
};

/// The markup from the legend's list to the visually hidden text list.
fn legend_markup(html: &str) -> &str {
    let start = html.find("class=\"kit-tcn__legend\"").expect("legend list");
    let end = html.find("class=\"kit-tcn__sr\"").expect("text list");
    &html[start..end]
}

fn entity(id: &str, name: &str, role: NodeRole, centre: bool) -> Entity {
    Entity {
        id: id.into(),
        name: name.into(),
        node_role: role,
        compact_label: None,
        glyph: None,
        summary_line: None,
        condition: Condition::Idle,
        activity: None,
        spend: None,
        is_centre: centre,
    }
}

fn network_entities() -> Vec<Entity> {
    vec![
        entity("orch", "Orchestrator", NodeRole::Agent, true),
        entity("search", "Search", NodeRole::Tool, false),
        entity("you", "You", NodeRole::User, false),
    ]
}

fn exchange(id: &str, to: &str, result: ExchangeResult, latency_ms: Option<u64>) -> Exchange {
    Exchange {
        id: id.into(),
        from_id: "orch".into(),
        to_id: to.into(),
        sent_at_ms: 0,
        result,
        caption: None,
        latency_ms,
    }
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
                exchange("x1", "search", ExchangeResult::Ok, Some(300)),
                exchange("x2", "search", ExchangeResult::Error, None),
                exchange("x3", "you", ExchangeResult::Pending, None),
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
    let css = include_str!("../../assets/tool-call-network.css");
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
    let css = include_str!("../../assets/tool-call-network.css");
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
    let css = include_str!("../../assets/tool-call-network.css");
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
    let css = include_str!("../../assets/tool-call-network.css");
    assert!(rule_body(css, ".kit-tcn * {").contains("animation: none !important"));
}
