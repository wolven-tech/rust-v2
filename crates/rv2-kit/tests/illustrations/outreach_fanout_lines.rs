use crate::common::render;
use crate::css_rule;
use dioxus::prelude::*;
use rv2_kit::illustrations::outreach_fanout_lines::{
    BRANCH_POINT, DESTINATION_CENTRE_X, DESTINATION_SIDE, DESTINATION_TOP, Endpoint,
    OutreachFanoutLines, TILE_BOTTOM, branch_path, pulse_begin, shown_destinations,
};

const FANOUT_CSS: &str = include_str!("../../assets/outreach-fanout-lines.css");

#[test]
fn fanout_junction_sits_at_the_centre_and_twenty_nine_percent_of_the_height() {
    assert_eq!(BRANCH_POINT, (50.0, 29.0));
}

#[test]
fn fanout_tiles_share_a_bottom_edge_and_the_centre_tile_is_larger() {
    assert_eq!(TILE_BOTTOM, 68.7);
    assert_eq!(DESTINATION_SIDE, [9.6, 11.2, 9.6]);
    assert_eq!(DESTINATION_TOP[0], 52.9);
    assert_eq!(DESTINATION_TOP[1], 49.8);
    assert_eq!(DESTINATION_CENTRE_X, [34.7, 50.0, 65.3]);
}

#[test]
fn fanout_outer_curve_arrives_over_its_tile_centre() {
    assert!(branch_path(0).contains(" 34.7 "));
}

#[test]
fn fanout_stage_is_the_card_at_thirty_three_to_twenty() {
    assert!(FANOUT_CSS.contains("aspect-ratio: 33 / 20;"));
    assert!(css_rule(FANOUT_CSS, ".kit-fan__tile").contains("translate: -50% -100%"));
}

fn fanout_app() -> Element {
    rsx! {
        OutreachFanoutLines {
            destinations: vec![endpoint("mail", "Email"), endpoint("chat", "Chat"), endpoint("docs", "Documents")],
        }
    }
}

#[test]
fn fanout_at_rest_draws_one_junction_three_curves_and_three_icon_only_tiles() {
    let html = render(fanout_app);
    assert_eq!(html.matches("class=\"kit-fan__junction\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-fan__branch").count(), 3);
    assert_eq!(html.matches("class=\"kit-fan__tile\"").count(), 3);
    assert_eq!(html.matches("data-index=").count(), 3);
    assert_eq!(html.matches("kit-fan__pulse").count(), 3);
}

fn endpoint(id: &str, label: &str) -> Endpoint {
    Endpoint {
        id: id.to_string(),
        label: label.to_string(),
        icon: None,
    }
}

#[test]
fn fanout_draws_at_most_three_destinations_and_staggers_pulses() {
    let four = [1, 2, 3, 4];
    assert_eq!(shown_destinations(&four), &[1, 2, 3]);
    assert!((pulse_begin(2) - 1.2).abs() < 1e-9);
    assert!(branch_path(1).starts_with("M 50 "));
    assert!(
        branch_path(1).contains(" L 50 "),
        "the centre curve is straight down to its tile"
    );
    assert!(branch_path(0).contains(" C "));
}

#[test]
fn fanout_junction_sits_in_the_upper_third_and_the_tile_row_spans_two_fifths() {
    let (_, junction_y) = BRANCH_POINT;
    assert!(
        junction_y <= 33.4,
        "junction at {junction_y} is below the upper third"
    );
    let left = DESTINATION_CENTRE_X[0] - DESTINATION_SIDE[0] / 2.0;
    let right = DESTINATION_CENTRE_X[2] + DESTINATION_SIDE[2] / 2.0;
    let span = right - left;
    assert!(
        (span - 40.0).abs() <= 3.0,
        "tile row spans {span} of the stage"
    );
}

fn four_way_fanout_app() -> Element {
    rsx! {
        OutreachFanoutLines {
            destinations: vec![
                endpoint("mail", "Mail"),
                endpoint("chat", "Chat"),
                endpoint("crm", "CRM"),
                endpoint("sms", "Text"),
            ],
            active_destination_id: "chat",
        }
    }
}

#[test]
fn fanout_is_decorative_with_three_branches_pulses_and_tiles() {
    let html = render(four_way_fanout_app);
    assert!(html.contains("aria-hidden=\"true\""));
    assert_eq!(html.matches("kit-fan__pulse").count(), 3);
    assert_eq!(html.matches("data-index=").count(), 3);
    assert!(!html.contains("Text"));
    assert!(html.contains("kit-fan__branch is-active"));
    assert!(!html.contains("<button"));
}

#[test]
fn fanout_has_a_bare_junction_no_trunk_and_one_centre_light() {
    let html = render(four_way_fanout_app);
    assert_eq!(html.matches("class=\"kit-fan__junction\"").count(), 1);
    assert!(!html.contains("kit-fan__trunk"));
    assert!(!html.contains("kit-fan__tile--source"));
    assert_eq!(html.matches("class=\"kit-fan__light\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-fan__tile-label\"").count(), 0);
}
