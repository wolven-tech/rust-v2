use crate::common::render;
use crate::css_rule;
use dioxus::prelude::*;
use rv2_kit::motion::glow_floor_backdrop::{
    GlowAnchor, GlowFloorBackdrop, GlowIntensity, LAYER_DURATIONS_MS, TOP_EDGE, field_path,
    glow_color, intensity_opacity,
};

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
    assert!(!html.contains("<button"));
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

#[test]
fn glow_intensity_opacity_increases_with_strength() {
    let subtle = intensity_opacity(GlowIntensity::Subtle);
    let standard = intensity_opacity(GlowIntensity::Standard);
    let strong = intensity_opacity(GlowIntensity::Strong);
    assert!(subtle < standard && standard < strong);
    assert!(strong <= 1.0);
}

#[test]
fn glow_layers_drift_on_different_periods_with_no_short_shared_loop() {
    let [first, second] = LAYER_DURATIONS_MS;
    assert_ne!(first, second);
    let (a, b) = (u64::from(first), u64::from(second));
    let lcm = a / gcd(a, b) * b;
    assert!(lcm >= 600_000, "combined loop {lcm}ms repeats too soon");
}

#[test]
fn glow_colour_uses_the_palette_token_or_the_first_identity_colour() {
    assert_eq!(glow_color("warm"), "var(--kit-glow-warm, var(--kit-rule))");
    assert_eq!(glow_color(""), "var(--kit-id-1)");
    assert!(!glow_color("x}{").contains('{'));
}

fn strong_glow_app() -> Element {
    rsx! {
        GlowFloorBackdrop {
            intensity: GlowIntensity::Strong,
            anchor: GlowAnchor::Top,
            paused: true,
            palette_token: "warm",
            p { "Hero copy" }
        }
    }
}

#[test]
fn glow_backdrop_is_decorative_and_sits_behind_the_content() {
    let html = render(strong_glow_app);
    let backdrop = html.find("kit-glow__backdrop").expect("backdrop rendered");
    let content = html.find("kit-glow__content").expect("content rendered");
    assert!(backdrop < content, "backdrop must precede content");
    assert!(html.contains("aria-hidden=\"true\""));
    assert!(html.contains("Hero copy"));
}

#[test]
fn glow_backdrop_states_reach_the_markup() {
    let html = render(strong_glow_app);
    assert!(html.contains("data-intensity=\"strong\""));
    assert!(html.contains("data-anchor=\"top\""));
    assert!(html.contains("data-paused=\"true\""));
    assert!(html.contains("--kit-glow-opacity: 1;"));
}
