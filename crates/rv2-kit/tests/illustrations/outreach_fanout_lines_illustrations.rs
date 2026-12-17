use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::illustrations::outreach_fanout_lines::{
    BRANCH_POINT, DESTINATION_CENTRE_X, DESTINATION_SIDE, Endpoint, OutreachFanoutLines,
    branch_path, pulse_begin, shown_destinations,
};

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

fn fanout_app() -> Element {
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
    let html = render(fanout_app);
    assert!(html.contains("aria-hidden=\"true\""));
    assert_eq!(html.matches("kit-fan__pulse").count(), 3);
    assert_eq!(html.matches("data-index=").count(), 3);
    assert!(!html.contains("Text"));
    assert!(html.contains("kit-fan__branch is-active"));
    assert!(!html.contains("<button"));
}

#[test]
fn fanout_has_a_bare_junction_no_trunk_and_one_centre_light() {
    let html = render(fanout_app);
    assert_eq!(html.matches("class=\"kit-fan__junction\"").count(), 1);
    assert!(!html.contains("kit-fan__trunk"));
    assert!(!html.contains("kit-fan__tile--source"));
    assert_eq!(html.matches("class=\"kit-fan__light\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-fan__tile-label\"").count(), 0);
}
