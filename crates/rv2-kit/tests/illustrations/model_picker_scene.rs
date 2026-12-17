use crate::common::render;
use crate::css_rule;
use dioxus::prelude::*;
use rv2_kit::illustrations::model_picker_scene::{
    ModelGroup, ModelOption, ModelPickerScene, row_opacity, row_top_pct,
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
