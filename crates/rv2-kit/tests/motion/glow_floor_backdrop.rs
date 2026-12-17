use crate::common::render;
use crate::css_rule;
use dioxus::prelude::*;
use rv2_kit::motion::glow_floor_backdrop::{GlowFloorBackdrop, TOP_EDGE, field_path};

fn glow_empty_app() -> Element {
    use rv2_kit::motion::glow_floor_backdrop::{GlowAnchor, GlowFloorBackdrop, GlowIntensity};
    rsx! {
        GlowFloorBackdrop { intensity: GlowIntensity::Standard, anchor: GlowAnchor::Bottom, {rsx! {}} }
    }
}

#[test]
fn glow_stage_holds_no_content_at_rest() {
    let html = render(glow_empty_app);
    assert!(html.contains("kit-glow__backdrop"));
    assert!(html.contains("kit-glow__content"));
    assert!(!html.contains("<h3") && !html.contains("<button"));
}

const GLOW_CSS: &str = include_str!("../../assets/glow-floor-backdrop.css");

#[test]
fn glow_top_edge_peaks_in_the_left_fifth_at_fifty_five_to_sixty_percent() {
    let (x, height) = TOP_EDGE
        .iter()
        .copied()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .expect("top edge");
    assert!((0.0..=20.0).contains(&x), "highest point at x {x}");
    assert!((55.0..=60.0).contains(&height), "highest point at {height}");
}

#[test]
fn glow_top_edge_stays_at_or_below_forty_five_outside_the_left_fifth() {
    assert!(
        TOP_EDGE
            .iter()
            .filter(|(x, _)| *x > 20.0)
            .all(|(_, height)| *height <= 45.0)
    );
    assert!(TOP_EDGE.iter().all(|(_, height)| *height <= 66.7));
}

#[test]
fn glow_top_edge_varies_by_at_least_fifteen_points_across_the_stage() {
    let high = TOP_EDGE.iter().map(|p| p.1).fold(f64::MIN, f64::max);
    let low = TOP_EDGE
        .iter()
        .filter(|(x, _)| (0.0..=100.0).contains(x))
        .map(|p| p.1)
        .fold(f64::MAX, f64::min);
    assert!(high - low >= 15.0, "varies by {}", high - low);
}

#[test]
fn glow_top_edge_has_no_flat_run_of_three_points_across_the_stage() {
    let heights: Vec<f64> = TOP_EDGE
        .iter()
        .filter(|(x, _)| (0.0..=100.0).contains(x))
        .map(|p| p.1)
        .collect();
    assert!(
        heights
            .windows(3)
            .all(|w| !((w[0] - w[1]).abs() < 0.01 && (w[1] - w[2]).abs() < 0.01)),
        "flat run in {heights:?}"
    );
}

#[test]
fn glow_top_edge_is_near_forty_percent_at_the_centre_and_forty_to_forty_five_at_the_right_edge() {
    let height_at = |x: f64| {
        TOP_EDGE
            .iter()
            .find(|(px, _)| (px - x).abs() < 0.01)
            .map(|p| p.1)
            .expect("top edge point")
    };
    assert!((38.0..=42.0).contains(&height_at(50.0)));
    assert!((40.0..=45.0).contains(&height_at(100.0)));
}

#[test]
fn glow_field_path_closes_below_the_stage_so_no_column_is_gapped() {
    let path = field_path();
    assert!(path.starts_with("M -10 50 "));
    assert!(path.ends_with("L -10 100 Z"));
}

#[test]
fn glow_stage_is_ninety_percent_of_the_card_width_and_seventy_percent_of_its_height() {
    let stage = css_rule(GLOW_CSS, ".kit-glow__stage");
    assert!(stage.contains("width: 90%"));
    assert!(stage.contains("height: 70%"));
    assert!(stage.contains("left: 5%"));
    assert!(stage.contains("top: 15%"));
}

fn glow_app() -> Element {
    rsx! { GlowFloorBackdrop { children: rsx! {} } }
}

#[test]
fn glow_at_rest_draws_one_field_in_two_layers_and_no_content() {
    let html = render(glow_app);
    assert_eq!(html.matches("class=\"kit-glow__layer\"").count(), 2);
    assert_eq!(html.matches("class=\"kit-glow__wash").count(), 2);
    assert_eq!(html.matches("class=\"kit-glow__shape\"").count(), 2);
    assert!(!html.contains("kit-glow__blob"));
    assert!(!html.contains("<button"));
}
