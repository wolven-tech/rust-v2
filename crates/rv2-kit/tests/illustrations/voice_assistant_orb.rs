use crate::common::render;
use crate::css_rule;
use dioxus::prelude::*;
use rv2_kit::illustrations::voice_assistant_orb::{
    LATITUDE_RINGS, OrbState, VoiceAssistantOrb, clamp_level, dot_opacity, lattice_dots,
    ring_points, state_label,
};

const ORB_CSS: &str = include_str!("../../assets/voice-assistant-orb.css");

#[test]
fn orb_lattice_has_fifteen_rings_and_between_one_fifty_and_two_hundred_front_dots() {
    let dots = lattice_dots();
    assert_eq!(LATITUDE_RINGS, 15);
    assert!((150..=200).contains(&dots.len()), "{} dots", dots.len());
    let mut heights: Vec<i64> = dots.iter().map(|d| (d.y * 1000.0).round() as i64).collect();
    heights.sort_unstable();
    heights.dedup();
    assert_eq!(heights.len(), LATITUDE_RINGS);
    assert!(dots.iter().all(|d| d.z >= 0.0));
}

#[test]
fn orb_sphere_is_seventeen_percent_of_the_stage_and_centred_at_forty_one() {
    let sphere = css_rule(ORB_CSS, ".kit-orb__button,\n.kit-orb__hit");
    assert!(sphere.contains("width: 17%"));
    assert!(sphere.contains("top: 41%"));
    assert!(ORB_CSS.contains("aspect-ratio: 1.85 / 1;"));
}

#[test]
fn orb_status_word_and_switch_sit_at_sixty_seven_and_seventy_seven_and_a_half_percent() {
    assert!(
        css_rule(ORB_CSS, ".kit-orb__status,\n.kit-orb__label").contains("translate: -50% -50%")
    );
    assert!(css_rule(ORB_CSS, ".kit-orb__status").contains("top: 67%"));
    let switch = css_rule(ORB_CSS, ".kit-orb__switch");
    assert!(switch.contains("top: 77.5%"));
    assert!(switch.contains("width: 36%"));
}

fn orb_app() -> Element {
    rsx! { VoiceAssistantOrb { state: OrbState::Listening, level: 0.5, on_demo_state: |_| {} } }
}

#[test]
fn orb_at_rest_shows_listening_with_the_four_segment_switch_and_no_ripples() {
    let html = render(orb_app);
    assert!(html.contains("Listening…"));
    assert_eq!(html.matches("class=\"kit-orb__segment\"").count(), 4);
    assert_eq!(html.matches("kit-orb__ripple").count(), 0);
}

#[test]
fn sphere_is_drawn_on_the_front_hemisphere_only_and_every_dot_lies_on_it() {
    let dots = lattice_dots();
    assert!(dots.iter().all(|d| d.z >= 0.0));
    for d in &dots {
        let r = (d.x * d.x + d.y * d.y + d.z * d.z).sqrt();
        assert!((r - 1.0).abs() < 1e-9);
    }
}

#[test]
fn ring_points_sit_on_the_unit_circle_and_depth_sets_opacity() {
    let ring = ring_points(8);
    assert_eq!(ring.len(), 8);
    assert!((ring[0].0 - 1.0).abs() < 1e-9 && ring[0].1.abs() < 1e-9);
    assert!((ring[2].0).abs() < 1e-9 && (ring[2].1 - 1.0).abs() < 1e-9);
    assert!((dot_opacity(1.0) - 1.0).abs() < 1e-9);
    assert!((dot_opacity(-1.0) - 0.3).abs() < 1e-9);
    assert_eq!(clamp_level(f64::NAN), 0.0);
    assert_eq!(clamp_level(3.0), 1.0);
    assert_eq!(state_label(OrbState::Thinking), "Thinking");
}

fn orb_speaking_app() -> Element {
    rsx! {
        VoiceAssistantOrb { state: OrbState::Speaking, level: 0.6, label: "Assistant" }
    }
}

#[test]
fn speaking_orb_is_decorative_with_status_text_and_three_ripples() {
    let html = render(orb_speaking_app);
    assert!(html.contains("data-state=\"speaking\""));
    assert_eq!(html.matches("kit-orb__ripple").count(), 3);
    assert!(html.contains("aria-hidden=\"true\""));
    assert!(!html.contains("<button"));
    assert!(html.contains("Speaking"));
    assert_eq!(html.matches("kit-orb__dot\"").count(), lattice_dots().len());
}

fn orb_interactive_app() -> Element {
    rsx! { VoiceAssistantOrb { interactive: true, on_press: |_| {} } }
}

#[test]
fn interactive_orb_is_a_button_named_voice_assistant() {
    let html = render(orb_interactive_app);
    assert!(html.contains("<button"));
    assert!(html.contains("aria-label=\"Voice assistant\""));
    assert!(html.contains("Idle"));
}

#[test]
fn toggle_orb_names_its_state_and_pressed_flag() {
    let html = render(orb_interactive_app);
    assert!(html.contains("aria-pressed=\"false\""));
    assert!(html.contains("value=\"Idle\""));
}

#[test]
fn sphere_dots_reach_both_poles() {
    let dots = lattice_dots();
    assert!(dots.iter().any(|d| d.y < -0.8));
    assert!(dots.iter().any(|d| d.y > 0.8));
}
