use crate::common::render;
use crate::css_rule;
use dioxus::prelude::*;
use rv2_kit::illustrations::model_picker_scene::{
    ModelGroup, ModelOption, ModelPickerScene, Step, available_ids, row_opacity, row_top_pct,
    step_active,
};

const PICKER_CSS: &str = include_str!("../../assets/model-picker-scene.css");

fn seven_models() -> Vec<ModelGroup> {
    let names = [
        "Flash 2",
        "Deep reason",
        "Large context",
        "Compact 3",
        "Vision pro",
        "Code mini",
        "Legacy v1",
    ];
    vec![ModelGroup {
        label: "Fast models".to_string(),
        models: names
            .iter()
            .enumerate()
            .map(|(i, name)| ModelOption {
                id: format!("m{i}"),
                name: name.to_string(),
                vendor_mark: None,
                available: true,
            })
            .collect(),
    }]
}

#[test]
fn picker_rows_fade_in_the_last_two_and_stay_on_one_grid() {
    assert_eq!(row_opacity(4), 1.0);
    assert_eq!(row_opacity(5), 0.6);
    assert_eq!(row_opacity(6), 0.35);
    let groups = seven_models();
    let first = row_top_pct(&groups, "m0").expect("row 1");
    let last = row_top_pct(&groups, "m6").expect("row 7");
    assert!(last > first);
    assert!((last - first - 6.0 * (50.0 / 6.0) / 72.0 * 100.0).abs() < 1e-9);
}

fn picker_app() -> Element {
    rsx! { ModelPickerScene { groups: seven_models(), default_id: "m1" } }
}

#[test]
fn picker_at_rest_shows_one_heading_seven_rows_and_one_selected_row() {
    let html = render(picker_app);
    assert_eq!(html.matches("class=\"kit-model__heading\"").count(), 1);
    assert_eq!(html.matches("role=\"option\"").count(), 7);
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
    assert!(!html.contains("unavailable"));
    assert!(html.contains("opacity: 0.60;"));
    assert!(html.contains("opacity: 0.35;"));
}

#[test]
fn picker_stage_is_a_card_at_one_point_eight_five_to_one_with_the_list_at_thirty_five_percent() {
    assert!(PICKER_CSS.contains("aspect-ratio: 1.85 / 1;"));
    let panel = css_rule(
        PICKER_CSS,
        ".kit-model:not([data-popover]) .kit-model__panel",
    );
    assert!(panel.contains("left: 35%"));
    assert!(panel.contains("width: 42%"));
    assert!(panel.contains("top: 20%"));
    assert!(panel.contains("height: 72%"));
    assert!(PICKER_CSS.contains("top: 83.33%;"));
}

fn option(id: &str, name: &str, available: bool) -> ModelOption {
    ModelOption {
        id: id.to_string(),
        name: name.to_string(),
        vendor_mark: None,
        available,
    }
}

fn picker_groups() -> Vec<ModelGroup> {
    vec![
        ModelGroup {
            label: "Recommended".to_string(),
            models: vec![option("fast", "Flash", true), option("deep", "Deep", true)],
        },
        ModelGroup {
            label: "Other".to_string(),
            models: vec![
                option("legacy", "Legacy", false),
                option("large", "Large", true),
            ],
        },
    ]
}

#[test]
fn highlight_follows_the_row_grid_across_groups() {
    let groups = picker_groups();
    let first = row_top_pct(&groups, "fast").expect("first row");
    let second = row_top_pct(&groups, "deep").expect("second row");
    let fourth = row_top_pct(&groups, "large").expect("fourth row");
    assert!(second > first && fourth > second);
    assert!((second - first - (50.0 / 6.0) / 72.0 * 100.0).abs() < 1e-9);
    assert_eq!(row_top_pct(&groups, "missing"), None);
}

#[test]
fn arrow_steps_skip_unavailable_models_and_clamp() {
    let ids = available_ids(&picker_groups());
    assert_eq!(ids, vec!["fast", "deep", "large"]);
    assert_eq!(
        step_active(&ids, Some("deep"), Step::Next).as_deref(),
        Some("large")
    );
    assert_eq!(
        step_active(&ids, Some("large"), Step::Next).as_deref(),
        Some("large")
    );
    assert_eq!(
        step_active(&ids, None, Step::Previous).as_deref(),
        Some("large")
    );
    assert_eq!(
        step_active(&ids, Some("fast"), Step::Last).as_deref(),
        Some("large")
    );
    assert_eq!(step_active(&[], None, Step::First), None);
}

fn grouped_picker_app() -> Element {
    rsx! { ModelPickerScene { groups: picker_groups(), default_id: "deep" } }
}

#[test]
fn picker_marks_the_selection_and_the_unavailable_row() {
    let html = render(grouped_picker_app);
    assert!(html.contains("role=\"listbox\""));
    assert!(html.contains("aria-selected=\"true\""));
    assert!(html.contains("unavailable"));
    assert!(html.contains("aria-disabled=\"true\""));
    assert!(html.contains("top: "));
    assert!(html.contains("kit-model__band"));
    assert!(!html.contains("aria-expanded"));
}

fn picker_popover_app() -> Element {
    rsx! { ModelPickerScene { groups: picker_groups(), popover: true } }
}

#[test]
fn popover_picker_starts_closed_behind_its_trigger() {
    let html = render(picker_popover_app);
    assert!(html.contains("aria-haspopup=\"listbox\""));
    assert!(html.contains("aria-expanded=\"false\""));
    assert!(!html.contains("role=\"listbox\""));
}
