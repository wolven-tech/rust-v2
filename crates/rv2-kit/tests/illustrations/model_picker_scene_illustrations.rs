use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::illustrations::model_picker_scene::{
    ModelGroup, ModelOption, ModelPickerScene, Step, available_ids, row_top_pct, step_active,
};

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

fn picker_app() -> Element {
    rsx! { ModelPickerScene { groups: picker_groups(), default_id: "deep" } }
}

#[test]
fn picker_marks_the_selection_and_the_unavailable_row() {
    let html = render(picker_app);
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
