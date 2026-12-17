use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::illustrations::inspected_composer_scene::{
    COMPOSER_TAGS, Composer, InspectedComposerScene, composer_row_centre, composer_row_top,
};

#[test]
fn composer_guide_centres_follow_its_own_row_heights() {
    assert!(composer_row_centre(0) < composer_row_centre(1));
    assert!(composer_row_centre(1) < composer_row_centre(2));
    assert_eq!(composer_row_top(0), 12);
    assert_eq!(COMPOSER_TAGS, ["Toolbar", "Attach", "Message"]);
}

fn composer_app() -> Element {
    rsx! {
        InspectedComposerScene {
            composer: Composer {
                message: "Draft the release notes for version 3".to_string(),
                mode_label: "Auto".to_string(),
            },
            connected_apps: vec![rsx! { span { "A" } }, rsx! { span { "B" } }, rsx! { span { "C" } }, rsx! { span { "D" } }],
            interactive: true,
        }
    }
}

#[test]
fn interactive_composer_is_focusable_and_shows_its_three_rows_with_three_app_marks() {
    let html = render(composer_app);
    assert!(html.contains("tabindex=\"0\""));
    assert_eq!(html.matches("class=\"kit-composer__marker\"").count(), 3);
    assert_eq!(html.matches("class=\"kit-composer__app\"").count(), 3);
    assert!(html.contains("Draft the release notes for version 3"));
    assert!(html.contains("Work in a folder"));
    assert!(html.contains("Connect apps"));
    assert!(html.contains(">Auto<"));
    assert!(!html.contains("aria-hidden=\"true\" tabindex"));
}

#[test]
fn composer_draws_one_column_with_the_message_row_framed_and_no_second_composer() {
    let html = render(composer_app);
    assert_eq!(html.matches("class=\"kit-composer__column\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-composer__surface\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-composer__frame").count(), 1);
    assert_eq!(html.matches("class=\"kit-composer__width\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-composer__inset\"").count(), 3);
    assert_eq!(html.matches("class=\"kit-composer__gap\"").count(), 3);
    assert!(html.contains("Message"));
}

#[test]
fn composer_app_marks_sit_on_the_attach_row_only() {
    let html = render(composer_app);
    assert_eq!(
        html.matches("class=\"kit-composer__chip kit-composer__chip--apps\"")
            .count(),
        1
    );
    assert_eq!(
        html.matches("class=\"kit-composer__row kit-composer__row--attach")
            .count(),
        2
    );
    assert_eq!(
        html.matches("class=\"kit-composer__row kit-composer__row--faded\"")
            .count(),
        2
    );
}
