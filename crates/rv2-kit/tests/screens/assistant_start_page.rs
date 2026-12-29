use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::assistant_start_page::{
    AssistantStartPage, ConnectedApp, Suggestion, ToolChip, active_after_close,
    active_index_after_close, can_send, send_text, tab_after_move,
};

#[test]
fn start_page_send_and_tab_rules() {
    assert_eq!(send_text("  hi \n"), Some("hi".into()));
    assert!(!can_send("   ", false));
    assert!(!can_send("hi", true), "sending waits while loading");
    assert_eq!(tab_after_move(2, 3, true), 0);
    assert_eq!(tab_after_move(0, 3, false), 2);
    assert_eq!(active_after_close(1, 3), 1);
    assert_eq!(active_after_close(2, 3), 1);
    assert_eq!(active_after_close(0, 1), 0);
}

#[test]
fn closing_an_inactive_tab_keeps_the_active_tab_selected() {
    assert_eq!(active_index_after_close(2, 0, 3), 0, "close C while on A");
    assert_eq!(active_index_after_close(0, 2, 3), 1, "close A while on C");
}

#[test]
fn closing_the_active_tab_selects_its_neighbour() {
    assert_eq!(active_index_after_close(1, 1, 3), 1);
    assert_eq!(active_index_after_close(2, 2, 3), 1);
    assert_eq!(active_index_after_close(0, 0, 1), 0);
}

fn start_app() -> Element {
    rsx! {
        rv2_kit::screens::assistant_start_page::AssistantStartPage {
            greeting_text: "Good afternoon",
            on_send: move |_| {},
        }
    }
}

#[test]
fn start_page_greets_and_offers_connect_apps_when_none_are_connected() {
    let html = render(start_app);
    assert!(html.contains("Good afternoon"), "{html}");
    assert!(html.contains("Connect apps"), "{html}");
}

fn start_rest_app() -> Element {
    let chip = |id: &str, label: &str| ToolChip {
        id: id.into(),
        entry_label: label.into(),
        prompt_template: format!("{label} "),
    };
    let app = |name: &str| ConnectedApp {
        id: name.into(),
        entry_name: name.into(),
        app_mark: None,
    };
    rsx! {
        AssistantStartPage {
            greeting_text: "Good afternoon, Ana",
            invitation_text: "What should we work on today?",
            working_folder: "Harbor lane",
            approval_mode: "Automatic",
            tool_chip_list: vec![
                chip("company", "Company knowledge"),
                chip("doc", "Document"),
                chip("slides", "Presentation"),
                chip("table", "Table"),
                chip("image", "Image"),
                chip("research", "Deep research"),
                chip("chart", "Data visualisation"),
            ],
            connected_app_list: vec![app("Mail"), app("Drive"), app("Calendar")],
            suggestion_list: vec![Suggestion {
                id: "s1".into(),
                entry_label: "Summarise last week's orders".into(),
                prompt_text: "Summarise last week's orders".into(),
                artifact: None,
            }],
            on_send: move |_| {},
        }
    }
}

#[test]
fn start_page_at_rest_shows_seven_chips_and_no_suggestion_cards() {
    let html = render(start_rest_app);
    assert_eq!(
        html.matches("class=\"kit-start__tool\"").count(),
        7,
        "{html}"
    );
    assert!(!html.contains("Summarise last week"), "{html}");
}

#[test]
fn start_page_composer_footer_shows_folder_mode_and_app_marks_without_names() {
    let html = render(start_rest_app);
    assert!(html.contains("Harbor lane"), "{html}");
    assert!(html.contains("Automatic"), "{html}");
    assert!(html.contains("What should we work on today?"), "{html}");
    let connect = html.find("Connect apps").expect("connect action present");
    let mark = html.find("aria-label=\"Mail\"").expect("app mark present");
    assert!(connect < mark, "{html}");
    assert_eq!(
        html.matches("class=\"kit-start__app-mark\"").count(),
        3,
        "{html}"
    );
}

fn start_open_app() -> Element {
    rsx! {
        AssistantStartPage {
            greeting_text: "Good afternoon",
            open_work_area: true,
            suggestion_list: vec![Suggestion {
                id: "s1".into(),
                entry_label: "Summarise last week's orders".into(),
                prompt_text: "Summarise last week's orders".into(),
                artifact: None,
            }],
            on_send: move |_| {},
        }
    }
}

#[test]
fn start_page_new_tab_shows_tools_and_suggested_sections() {
    let html = render(start_open_app);
    assert!(html.contains("Tools"), "{html}");
    assert!(html.contains("Suggested"), "{html}");
    assert!(html.contains("Summarise last week"), "{html}");
}
