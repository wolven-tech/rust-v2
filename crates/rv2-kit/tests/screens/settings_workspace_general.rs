use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::settings_workspace_general::{
    SettingsWorkspaceGeneral, WorkspaceRecord, delete_matches, initial_letter,
};

fn general_app() -> Element {
    rsx! {
        SettingsWorkspaceGeneral {
            workspace_record: WorkspaceRecord {
                display_name: "Northwind".into(),
                url_slug: "northwind".into(),
                company_context: "We build planning tools.".into(),
                icon_url: None,
            },
        }
    }
}

#[test]
fn general_helpers_and_delete_gate() {
    assert_eq!(initial_letter("northwind"), "N");
    assert!(delete_matches("Northwind", "Northwind"));
    assert!(!delete_matches("northwind", "Northwind"));
    assert!(!delete_matches("", ""));
}

#[test]
fn general_renders_initial_letter_and_context_count() {
    let html = render(general_app);
    assert!(html.contains("data-initials=\"N\""));
    assert!(html.contains("24 / 2000"));
}

#[test]
fn general_renders_an_icon_upload_input_behind_upload_icon_label() {
    let html = render(general_app);
    assert!(html.contains("Upload icon"));
    assert!(html.contains("type=\"file\""));
    assert!(html.contains("accept=\"image/*\""));
}
