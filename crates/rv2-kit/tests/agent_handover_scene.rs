use std::collections::HashSet;

use dioxus::prelude::*;
use rv2_kit::illustrations::agent_handover_scene::{
    AgentHandoverScene, MARK_HUES, MARK_SHAPES, agent_mark, field_width_style, is_engaged,
    mark_path,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn engagement_follows_the_held_value_or_the_pointer() {
    assert!(is_engaged(Some(true), false));
    assert!(!is_engaged(Some(false), true));
    assert!(is_engaged(None, true));
    assert!(!is_engaged(None, false));
}

#[test]
fn the_mark_is_stable_for_an_id_and_stays_in_range() {
    let mark = agent_mark("research-agent");
    assert_eq!(mark, agent_mark("research-agent"));
    assert!(mark.shape < MARK_SHAPES);
    assert!(mark.hue < MARK_HUES);
}

#[test]
fn different_ids_do_not_all_draw_the_same_mark() {
    let ids = [
        "agent", "research", "billing", "support", "ops", "sales", "writer",
    ];
    let distinct: HashSet<_> = ids.iter().map(|id| agent_mark(id)).collect();
    assert!(distinct.len() > 1);
}

#[test]
fn every_mark_shape_has_path_data() {
    for shape in 0..MARK_SHAPES {
        let (d, rule) = mark_path(shape);
        assert!(!d.is_empty());
        assert!(rule == "nonzero" || rule == "evenodd");
    }
}

#[test]
fn field_width_is_a_character_count_or_unset() {
    assert_eq!(field_width_style(Some(44)), "width: 44ch;");
    assert_eq!(field_width_style(None), "");
}

fn followed_app() -> Element {
    rsx! { AgentHandoverScene {} }
}

#[test]
fn followed_scene_rests_off_and_is_not_marked_held() {
    let html = render(followed_app);
    assert_eq!(html.matches("data-state=\"off\"").count(), 2);
    assert!(!html.contains("data-held"));
    assert!(html.contains("Ask a question"));
    assert!(html.contains("Hand the agent a task"));
}

fn held_on_app() -> Element {
    rsx! {
        AgentHandoverScene {
            active: true,
            agent_placeholder: "Give the assistant a task to run in the background",
        }
    }
}

#[test]
fn held_on_scene_shows_the_on_pill_and_task_prompt_on_first_paint() {
    let html = render(held_on_app);
    assert!(html.contains("data-held=\"true\""));
    assert_eq!(html.matches("data-state=\"on\"").count(), 2);
    assert!(!html.contains("data-state=\"off\""));
    assert!(html.contains("Give the assistant a task to run in the background"));
    assert!(html.contains("kit-ahs__pill-label\">Agent<"));
}

fn held_off_app() -> Element {
    rsx! { AgentHandoverScene { active: false } }
}

#[test]
fn held_off_scene_stays_off_with_the_question_prompt() {
    let html = render(held_off_app);
    assert!(html.contains("data-held=\"true\""));
    assert_eq!(html.matches("data-state=\"off\"").count(), 2);
    assert!(!html.contains("data-state=\"on\""));
    assert!(html.contains("Ask a question"));
}

#[test]
fn scene_is_hidden_from_assistive_tech_and_has_no_focus_stop() {
    let html = render(held_on_app);
    assert!(html.contains("aria-hidden=\"true\""));
    assert!(!html.contains("tabindex"));
    assert!(!html.contains("<button"));
    assert!(!html.contains("<input"));
    assert!(!html.contains("<textarea"));
}

fn long_prompt_app() -> Element {
    rsx! {
        AgentHandoverScene {
            active: true,
            agent_placeholder: "Hand the billing agent a month-end reconciliation task",
            agent_id: "billing-agent",
            mode_label: "Agent",
            field_width_ch: 52,
            class_name: "demo-wide",
        }
    }
}

#[test]
fn long_task_prompt_width_setting_and_extra_class_reach_the_markup() {
    let html = render(long_prompt_app);
    assert!(html.contains("width: 52ch;"));
    assert!(html.contains("Hand the billing agent a month-end reconciliation task"));
    assert!(html.contains("demo-wide"));
}

#[test]
fn the_scene_draws_only_kit_tokens_and_has_a_reduced_motion_branch() {
    let css = include_str!("../assets/agent-handover-scene.css");
    assert!(!css.contains('#'), "no hex colours");
    assert!(!css.contains("rgb"), "no rgb colours");
    assert!(!css.contains("hsl"), "no hsl colours");
    assert!(css.contains("prefers-reduced-motion: reduce"));
    assert!(css.contains("[data-held=\"true\"]"));
}
