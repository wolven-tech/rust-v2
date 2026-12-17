use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::motion::glow_floor_backdrop::{
    GlowAnchor, GlowFloorBackdrop, GlowIntensity, LAYER_DURATIONS_MS, glow_color, intensity_opacity,
};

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

fn glow_app() -> Element {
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
    let html = render(glow_app);
    let backdrop = html.find("kit-glow__backdrop").expect("backdrop rendered");
    let content = html.find("kit-glow__content").expect("content rendered");
    assert!(backdrop < content, "backdrop must precede content");
    assert!(html.contains("aria-hidden=\"true\""));
    assert!(html.contains("Hero copy"));
}

#[test]
fn glow_backdrop_states_reach_the_markup() {
    let html = render(glow_app);
    assert!(html.contains("data-intensity=\"strong\""));
    assert!(html.contains("data-anchor=\"top\""));
    assert!(html.contains("data-paused=\"true\""));
    assert!(html.contains("--kit-glow-opacity: 1;"));
}
