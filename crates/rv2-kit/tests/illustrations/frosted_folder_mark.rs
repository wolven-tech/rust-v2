use crate::common::render;
use crate::css_rule;
use dioxus::prelude::*;
use rv2_kit::illustrations::frosted_folder_mark::{FrostedFolderMark, SizeStep, folder_scale};

const FOLDER_CSS: &str = include_str!("../../assets/frosted-folder-mark.css");

#[test]
fn folder_stage_is_five_to_three_and_the_folder_box_is_a_quarter_of_its_width() {
    let stage = css_rule(FOLDER_CSS, ".kit-folder");
    assert!(stage.contains("aspect-ratio: 5 / 3"));
    let folder = css_rule(FOLDER_CSS, ".kit-folder__box");
    assert!(folder.contains("width: 25%"));
    assert!(folder.contains("height: 36%"));
    assert!(folder.contains("top: 51%"));
}

#[test]
fn folder_sheets_top_at_twelve_and_the_pocket_at_twenty_one_percent_of_the_folder() {
    assert!(css_rule(FOLDER_CSS, ".kit-folder__sheet").contains("top: 12%"));
    assert!(FOLDER_CSS.contains(".kit-folder__pocket {\n  left: 0;\n  right: 0;\n  top: 21%;"));
    assert!(css_rule(FOLDER_CSS, ".kit-folder__back").contains("background: var(--kit-accent)"));
    assert!(css_rule(FOLDER_CSS, ".kit-folder__tab").contains("background: var(--kit-accent)"));
}

#[test]
fn folder_size_steps_keep_the_folder_centred_and_scale_it_about_its_centre() {
    assert_eq!(folder_scale(SizeStep::Md), 1.0);
    assert!(folder_scale(SizeStep::Sm) < folder_scale(SizeStep::Md));
    assert!(folder_scale(SizeStep::Lg) > folder_scale(SizeStep::Md));
    assert!(FOLDER_CSS.contains("translate(-50%, -50%) scale(var(--kit-folder-scale, 1))"));
}

fn folder_app() -> Element {
    rsx! { FrostedFolderMark {} }
}

#[test]
fn folder_at_rest_draws_one_folder_with_a_shadow_and_no_neutral_dark_shape() {
    let html = render(folder_app);
    assert_eq!(html.matches("class=\"kit-folder__pocket\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-folder__shadow\"").count(), 1);
    assert!(!html.contains("--kit-folder-size"));
}

#[test]
fn folder_size_steps_scale_about_the_stage_proportion() {
    assert_eq!(folder_scale(SizeStep::Sm), 0.75);
    assert_eq!(folder_scale(SizeStep::Md), 1.0);
    assert_eq!(folder_scale(SizeStep::Lg), 1.25);
}

fn folder_named_app() -> Element {
    rsx! { FrostedFolderMark { label: "Client documents", size_token: SizeStep::Lg } }
}

#[test]
fn folder_with_label_is_a_named_image() {
    let html = render(folder_named_app);
    assert!(html.contains("role=\"img\""));
    assert!(html.contains("aria-label=\"Client documents\""));
    assert!(!html.contains("aria-hidden"));
    assert!(html.contains("--kit-folder-scale: 1.25;"));
    assert!(html.contains("data-size=\"lg\""));
}

fn folder_decorative_app() -> Element {
    rsx! { FrostedFolderMark {} }
}

#[test]
fn folder_without_label_is_hidden_from_assistive_tech() {
    let html = render(folder_decorative_app);
    assert!(html.contains("aria-hidden=\"true\""));
    assert!(!html.contains("role=\"img\""));
    assert!(html.contains("kit-folder__pocket"));
    assert!(html.contains("kit-folder__sheet"));
}

#[test]
fn folder_at_rest_has_one_back_one_tab_three_sheets_and_one_pocket() {
    let html = render(folder_decorative_app);
    assert_eq!(html.matches("class=\"kit-folder__back\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-folder__tab\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-folder__sheet\"").count(), 3);
    assert_eq!(html.matches("class=\"kit-folder__pocket\"").count(), 1);
}
