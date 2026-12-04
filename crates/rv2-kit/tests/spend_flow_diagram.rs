//! Spend flow diagram: link and layout rules as pure logic, and SSR renders of the main states.

use dioxus::prelude::*;
use rv2_kit::components::metric_tile::ChangeTone;
use rv2_kit::components::series_trend_chart::SeriesTone;
use rv2_kit::components::spend_flow_diagram::{
    CardKey, CardMove, Column, FlowLink, FlowModel, FlowOutcome, FlowSource, OutcomeTone,
    PreviousTotals, SourceKind, SpendFlowDiagram, SpendUnit, card_name, change_badge, detail,
    draw_links, flow_amount, layout, lit_path, next_card, routes_for, run_total,
};

fn source(id: &str, label: &str, kind: SourceKind) -> FlowSource {
    FlowSource {
        id: id.into(),
        label: label.into(),
        kind,
        color: None,
        avatar: None,
        apps: Vec::new(),
        total: None,
        file: None,
    }
}

fn model(id: &str, label: &str, price: f64, color: Option<SeriesTone>) -> FlowModel {
    FlowModel {
        id: id.into(),
        label: label.into(),
        logo: None,
        price: Some(price),
        color,
    }
}

fn outcome(id: &str, label: &str, tone: OutcomeTone) -> FlowOutcome {
    FlowOutcome {
        id: id.into(),
        label: label.into(),
        tone: Some(tone),
        color: None,
    }
}

fn link(from: &str, to: &str, tokens: f64, cost: f64) -> FlowLink {
    FlowLink {
        from: from.into(),
        to: to.into(),
        tokens,
        cost: Some(cost),
    }
}

fn support_sources() -> Vec<FlowSource> {
    let mut file = source("file", "Attached file", SourceKind::File);
    file.file = Some("PDF".into());
    vec![
        source("instructions", "Instructions", SourceKind::System),
        source("customer", "Customer message", SourceKind::User),
        source("agent", "Agent steps", SourceKind::Agent),
        source("lookup", "Lookup results", SourceKind::Tool),
        file,
        source("notes", "Saved notes", SourceKind::Memory),
    ]
}

fn support_models() -> Vec<FlowModel> {
    vec![
        model("large", "Large model", 15.0, None),
        model("mid", "Mid model", 3.0, Some(SeriesTone::Series1)),
        model("small", "Small model", 0.5, Some(SeriesTone::Series2)),
    ]
}

fn support_outcomes() -> Vec<FlowOutcome> {
    vec![
        outcome("delivered", "Delivered", OutcomeTone::Delivered),
        outcome("retried", "Retried", OutcomeTone::Retried),
        FlowOutcome {
            id: "cancelled".into(),
            label: "Cancelled".into(),
            tone: Some(OutcomeTone::Wasted),
            color: None,
        },
    ]
}

/// Sums to 17,600 tokens and $0.763. The large model's outgoing equals its incoming.
fn support_links() -> Vec<FlowLink> {
    vec![
        link("instructions", "large", 4_200.0, 0.21),
        link("customer", "large", 1_800.0, 0.09),
        link("customer", "mid", 600.0, 0.012),
        link("agent", "mid", 0.0, 0.0),
        link("lookup", "large", 3_000.0, 0.15),
        link("lookup", "small", 1_200.0, 0.006),
        link("file", "large", 5_500.0, 0.275),
        link("notes", "mid", 900.0, 0.018),
        link("notes", "small", 400.0, 0.002),
        link("large", "delivered", 9_500.0, 0.475),
        link("large", "retried", 5_000.0, 0.25),
        link("mid", "delivered", 1_200.0, 0.024),
        link("mid", "retried", 300.0, 0.006),
        link("small", "delivered", 1_100.0, 0.0055),
        link("small", "retried", 500.0, 0.0025),
    ]
}

fn drawn() -> Vec<rv2_kit::components::spend_flow_diagram::DrawnLink> {
    draw_links(
        &support_sources(),
        &support_models(),
        &support_outcomes(),
        &support_links(),
    )
}

fn key(column: Column, index: usize) -> CardKey {
    CardKey { column, index }
}

fn support_layout(unit: SpendUnit) -> rv2_kit::components::spend_flow_diagram::Layout {
    layout([6, 3, 3], &drawn(), unit, 360.0)
}

#[test]
fn a_source_never_links_straight_to_an_outcome() {
    let drawn = draw_links(
        &[source("s", "S", SourceKind::User)],
        &[model("m", "M", 1.0, None)],
        &[outcome("o", "O", OutcomeTone::Delivered)],
        &[link("s", "o", 10.0, 0.1), link("s", "m", 4.0, 0.04)],
    );
    assert_eq!(drawn.len(), 1);
    assert_eq!(drawn[0].to.column, Column::Model);
}

#[test]
fn a_pair_listed_twice_is_summed() {
    let drawn = draw_links(
        &[source("s", "S", SourceKind::User)],
        &[model("m", "M", 1.0, None)],
        &[],
        &[link("s", "m", 4.0, 0.04), link("s", "m", 6.0, 0.06)],
    );
    assert_eq!(drawn.len(), 1);
    assert_eq!(drawn[0].amount.tokens, 10.0);
    assert!((drawn[0].amount.cost - 0.10).abs() < 1e-12);
}

#[test]
fn the_run_total_is_what_the_sources_emit() {
    let total = run_total(&drawn());
    assert_eq!(total.tokens, 17_600.0);
    assert!((total.cost - 0.763).abs() < 1e-9);
}

#[test]
fn the_large_model_is_drawn_as_tall_as_its_larger_side() {
    let geometry = support_layout(SpendUnit::Tokens);
    let large = geometry
        .cards
        .iter()
        .find(|c| c.key == key(Column::Model, 0))
        .expect("large card");
    assert_eq!(large.value, 14_500.0);
    assert!((large.height - 14_500.0 * geometry.scale).abs() < 1e-6);
}

#[test]
fn every_band_joins_a_source_to_a_model_or_a_model_to_an_outcome() {
    let geometry = support_layout(SpendUnit::Tokens);
    for band in &geometry.bands {
        let pair = (band.from.column, band.to.column);
        assert!(
            pair == (Column::Source, Column::Model) || pair == (Column::Model, Column::Outcome)
        );
    }
}

#[test]
fn a_zero_amount_link_draws_no_band_and_its_card_keeps_its_slot() {
    let geometry = support_layout(SpendUnit::Tokens);
    assert_eq!(geometry.bands.len(), 14);
    let agent = geometry
        .cards
        .iter()
        .find(|c| c.key == key(Column::Source, 2))
        .expect("agent card");
    assert!(agent.height >= 56.0);
    assert!(
        geometry
            .bands
            .iter()
            .all(|b| b.from != key(Column::Source, 2))
    );
}

#[test]
fn the_cancelled_outcome_has_no_incoming_band() {
    let geometry = support_layout(SpendUnit::Tokens);
    assert!(
        geometry
            .bands
            .iter()
            .all(|b| b.to != key(Column::Outcome, 2))
    );
}

#[test]
fn switching_unit_changes_band_values_but_not_the_links() {
    let tokens = support_layout(SpendUnit::Tokens);
    let cost = support_layout(SpendUnit::Cost);
    assert_eq!(tokens.bands.len(), cost.bands.len());
    let first_tokens = tokens.bands[0].value;
    let first_cost = cost.bands[0].value;
    assert_eq!(first_tokens, 4_200.0);
    assert!((first_cost - 0.21).abs() < 1e-12);
}

#[test]
fn an_eighth_card_in_a_column_switches_it_to_rows_and_grows_the_body() {
    let seven = layout([7, 0, 0], &[], SpendUnit::Tokens, 200.0);
    let eight = layout([8, 0, 0], &[], SpendUnit::Tokens, 200.0);
    assert!(seven.cards.iter().all(|c| !c.overflow));
    assert!(eight.cards.iter().all(|c| c.overflow));
    assert!(eight.body_height > 200.0);
    assert!(seven.body_height >= 200.0);
}

#[test]
fn a_held_model_lights_its_incoming_and_outgoing_bands_and_no_others() {
    let geometry = support_layout(SpendUnit::Tokens);
    let (lit, cards) = lit_path(key(Column::Model, 0), &geometry.bands);
    assert_eq!(lit.iter().filter(|l| **l).count(), 6);
    assert!(cards.contains(&key(Column::Source, 0)));
    assert!(cards.contains(&key(Column::Outcome, 1)));
    assert!(!cards.contains(&key(Column::Source, 2)));
}

#[test]
fn up_and_down_stay_in_the_column_and_right_crosses_to_the_nearest_card() {
    let geometry = support_layout(SpendUnit::Tokens);
    let first = key(Column::Source, 0);
    assert_eq!(
        next_card(&geometry, first, CardMove::Down),
        Some(key(Column::Source, 1))
    );
    assert_eq!(next_card(&geometry, first, CardMove::Up), None);
    let across = next_card(&geometry, first, CardMove::Right).expect("a model card");
    assert_eq!(across.column, Column::Model);
    assert_eq!(next_card(&geometry, first, CardMove::Left), None);
}

#[test]
fn home_and_end_jump_to_the_first_source_and_the_last_outcome() {
    let geometry = support_layout(SpendUnit::Tokens);
    assert_eq!(
        next_card(&geometry, key(Column::Model, 1), CardMove::Home),
        Some(key(Column::Source, 0))
    );
    assert_eq!(
        next_card(&geometry, key(Column::Model, 1), CardMove::End),
        Some(key(Column::Outcome, 2))
    );
}

#[test]
fn the_badge_is_favourable_when_the_run_is_cheaper_than_the_last() {
    let (tone, text) = change_badge(17_600.0, Some(19_000.0)).expect("badge");
    assert_eq!(tone, ChangeTone::Favourable);
    assert_eq!(text, "-7.4% vs last run");
    let (tone, _) = change_badge(20_000.0, Some(19_000.0)).expect("badge");
    assert_eq!(tone, ChangeTone::Unfavourable);
}

#[test]
fn the_model_panel_states_price_per_thousand_and_both_legs() {
    let drawn = drawn();
    let panel = detail(
        key(Column::Model, 0),
        &drawn,
        &support_sources(),
        &support_models(),
        &support_outcomes(),
        SpendUnit::Tokens,
        run_total(&drawn),
    );
    assert_eq!(
        panel.facts[0],
        ("Price".to_string(), "$0.0150 per 1K tokens".to_string())
    );
    let headings: Vec<&str> = panel
        .sections
        .iter()
        .map(|(heading, _)| heading.as_str())
        .collect();
    assert_eq!(headings, vec!["In", "Out"]);
    assert_eq!(panel.sections[0].1.len(), 4);
}

#[test]
fn a_card_name_states_both_units_share_and_routes() {
    let drawn = drawn();
    let routes = routes_for(
        key(Column::Source, 3),
        &drawn,
        &support_sources(),
        &support_models(),
        &support_outcomes(),
        SpendUnit::Tokens,
    );
    let name = card_name(
        "Lookup results",
        flow_amount(key(Column::Source, 3), &drawn),
        4_200.0 / 17_600.0,
        None,
        &routes,
    );
    assert_eq!(
        name,
        "Lookup results, 4.2K tokens, $0.16, 24 percent of all, to Large model 3K, Small model 1.2K"
    );
}

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn support_app() -> Element {
    rsx! {
        SpendFlowDiagram {
            sources: support_sources(),
            models: support_models(),
            outcomes: support_outcomes(),
            links: support_links(),
            title: "Support reply",
            previous: Some(PreviousTotals { tokens: Some(19_000.0), cost: Some(0.80) }),
        }
    }
}

fn cost_app() -> Element {
    rsx! {
        SpendFlowDiagram {
            sources: support_sources(),
            models: support_models(),
            outcomes: support_outcomes(),
            links: support_links(),
            unit: Some(SpendUnit::Cost),
        }
    }
}

fn streaming_app() -> Element {
    rsx! {
        SpendFlowDiagram {
            sources: support_sources(),
            models: support_models(),
            outcomes: support_outcomes(),
            links: support_links(),
            streaming: true,
        }
    }
}

fn empty_app() -> Element {
    rsx! {
        SpendFlowDiagram { sources: Vec::new(), models: Vec::new(), outcomes: Vec::new(), links: Vec::new() }
    }
}

fn overflow_app() -> Element {
    let sources: Vec<FlowSource> = (0..8)
        .map(|i| source(&format!("s{i}"), &format!("Source {i}"), SourceKind::Tool))
        .collect();
    rsx! {
        SpendFlowDiagram { sources, models: Vec::new(), outcomes: Vec::new(), links: Vec::new() }
    }
}

#[test]
fn at_rest_the_head_reads_tokens_with_dollars_and_a_favourable_badge() {
    let html = render(support_app);
    assert!(html.contains("Support reply"));
    assert!(html.contains("17.6K tokens"));
    assert!(html.contains("$0.76 spent"));
    assert!(html.contains("-7.4% vs last run"));
    assert!(html.contains("data-tone=\"favourable\""));
    assert!(html.contains("data-state=\"done\""));
}

#[test]
fn every_card_is_a_button_with_its_full_name_and_the_unit_switch_is_a_radio_group() {
    let html = render(support_app);
    assert_eq!(html.matches("kit-sfd__card--source").count(), 6);
    assert_eq!(html.matches("kit-sfd__card--model").count(), 3);
    assert_eq!(html.matches("kit-sfd__card--outcome").count(), 3);
    assert!(html.contains("<button"));
    assert!(html.contains("radiogroup"));
    assert!(html.contains("Cost in dollars"));
    assert!(html.contains("Lookup results, 4.2K tokens"));
}

#[test]
fn the_cost_unit_makes_dollars_the_headline() {
    let html = render(cost_app);
    assert!(html.contains("$0.76 spent"));
    assert!(html.contains("17.6K tokens"));
}

#[test]
fn streaming_draws_the_sheen_and_keeps_the_settled_announcement_off() {
    let html = render(streaming_app);
    assert!(html.contains("data-streaming=\"true\""));
    assert!(html.contains("kit-sfd__sheen"));
    assert!(html.contains("aria-live=\"off\""));
}

#[test]
fn the_cancelled_outcome_is_drawn_with_no_band_into_it() {
    let html = render(support_app);
    assert!(html.contains("data-outcome=\"wasted\""));
    assert_eq!(html.matches("kit-sfd__band\"").count(), 14);
}

#[test]
fn an_empty_run_shows_the_empty_line_and_no_bands() {
    let html = render(empty_app);
    assert!(html.contains("No spend recorded yet"));
    assert!(!html.contains("kit-sfd__band"));
}

#[test]
fn eight_sources_mark_the_column_as_overflowing() {
    let html = render(overflow_app);
    assert!(html.contains("data-overflow=\"true\""));
}
