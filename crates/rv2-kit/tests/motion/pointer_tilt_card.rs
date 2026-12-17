use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::motion::pointer_tilt_card::{
    MembershipCard, PointerTiltCard, TiltStrength, TouchBehaviour, glare_percent, masked_number,
    tilt_degrees, unit_pointer,
};

#[test]
fn unit_pointer_maps_corners_and_centre() {
    assert_eq!(unit_pointer(0.0, 0.0, 200.0, 100.0), (-1.0, -1.0));
    assert_eq!(unit_pointer(200.0, 100.0, 200.0, 100.0), (1.0, 1.0));
    assert_eq!(unit_pointer(100.0, 50.0, 200.0, 100.0), (0.0, 0.0));
    assert_eq!(unit_pointer(999.0, -999.0, 200.0, 100.0), (1.0, -1.0));
    assert_eq!(unit_pointer(10.0, 10.0, 0.0, 0.0), (0.0, 0.0));
}

#[test]
fn tilt_leans_the_pointer_side_toward_the_viewer() {
    let (rx, ry) = tilt_degrees(TiltStrength::Standard, (1.0, -1.0));
    assert!(rx < 0.0, "top edge comes forward for a top pointer");
    assert!(ry < 0.0, "right edge comes forward for a right pointer");
}

#[test]
fn tilt_is_flat_at_the_centre_and_scales_with_strength() {
    assert_eq!(tilt_degrees(TiltStrength::Strong, (0.0, 0.0)), (0.0, 0.0));
    assert_eq!(tilt_degrees(TiltStrength::Subtle, (1.0, 0.0)), (0.0, -4.0));
    assert_eq!(tilt_degrees(TiltStrength::Strong, (0.0, 1.0)), (12.0, 0.0));
}

#[test]
fn glare_sits_opposite_the_pointer() {
    assert_eq!(glare_percent((0.0, 0.0)), (50.0, 50.0));
    assert_eq!(glare_percent((1.0, -1.0)), (0.0, 100.0));
}

fn tilt_app() -> Element {
    rsx! {
        PointerTiltCard { touch_behaviour: TouchBehaviour::TapToTilt,
            button { "Choose plan" }
        }
    }
}

fn tilt_no_glare_app() -> Element {
    rsx! {
        PointerTiltCard { glare: false, max_tilt: TiltStrength::Strong,
            p { "Plain card" }
        }
    }
}

#[test]
fn tilt_card_keeps_interactive_children_and_marks_its_glare_decorative() {
    let html = render(tilt_app);
    assert!(html.contains("<button"));
    assert!(html.contains("Choose plan"));
    assert!(html.contains("kit-tilt__glare"));
    assert!(html.contains("aria-hidden=\"true\""));
    assert!(html.contains("data-touch=\"tap_to_tilt\""));
    assert!(html.contains("data-strength=\"standard\""));
}

#[test]
fn tilt_card_without_glare_renders_no_glare_layer() {
    let html = render(tilt_no_glare_app);
    assert!(!html.contains("kit-tilt__glare"));
    assert!(html.contains("data-strength=\"strong\""));
    assert!(html.contains("data-touch=\"none\""));
    assert!(html.contains("Plain card"));
}

#[test]
fn masked_number_shows_bullets_and_the_last_four_digits() {
    assert_eq!(masked_number("4111 1111 1111 2750"), "•••• •••• •••• 2750");
    assert_eq!(masked_number("12"), "•••• •••• •••• 12");
}

fn membership_app() -> Element {
    rsx! {
        MembershipCard {
            name: "Ledger Plus",
            holder: "Jamie Rivera",
            since: "03/24",
            last_four: "2750",
            caption: "Move the pointer over the card",
        }
    }
}

#[test]
fn membership_card_shows_its_fields_and_caption_flat_at_rest() {
    let html = render(membership_app);
    for expected in [
        "Ledger Plus",
        "kit-tilt-card__chip",
        "kit-tilt-card__contactless",
        "•••• •••• •••• 2750",
        "Member",
        "Jamie Rivera",
        "Since",
        "03/24",
        "Move the pointer over the card",
    ] {
        assert!(html.contains(expected), "missing {expected}");
    }
    assert!(!html.contains("data-active"));
}
