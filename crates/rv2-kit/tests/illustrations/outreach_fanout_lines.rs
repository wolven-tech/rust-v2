use crate::common::render;
use crate::css_rule;
use dioxus::prelude::*;
use rv2_kit::illustrations::outreach_fanout_lines::{
    BRANCH_POINT, DESTINATION_CENTRE_X, DESTINATION_SIDE, DESTINATION_TOP, Endpoint,
    OutreachFanoutLines, TILE_BOTTOM, branch_path,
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
fn fanout_centre_curve_is_straight_and_outer_curves_arrive_vertically() {
    assert!(branch_path(1).contains(" L 50 "));
    let outer = branch_path(0);
    assert!(outer.contains(" C "));
    assert!(outer.contains(" 34.7 "));
}

#[test]
fn fanout_stage_is_the_card_at_thirty_three_to_twenty() {
    assert!(FANOUT_CSS.contains("aspect-ratio: 33 / 20;"));
    assert!(css_rule(FANOUT_CSS, ".kit-fan__tile").contains("translate: -50% -100%"));
}

fn fanout_app() -> Element {
    let endpoint = |id: &str, label: &str| Endpoint {
        id: id.to_string(),
        label: label.to_string(),
        icon: None,
    };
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
