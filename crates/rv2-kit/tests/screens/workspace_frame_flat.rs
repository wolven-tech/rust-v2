use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::workspace_frame_flat::{FlatStartPanel, StartRow, WorkspaceFrameFlat};
use rv2_kit::screens::workspace_frame_inset::ChatRow;

fn flat_at_rest() -> Element {
    let row = |title: &str, source: &str| StartRow {
        title: title.into(),
        source: source.into(),
    };
    rsx! {
        WorkspaceFrameFlat {
            workspace_name: "Northwind",
            current_item: "Folders",
            project_list: vec!["Growth".to_string(), "Operations".to_string(), "Finance".to_string()],
            chat_list: vec![
                ChatRow { id: "f1".into(), title: "Pricing review".into(), pinned: true, unread: false, project_id: None, section: None },
                ChatRow { id: "f2".into(), title: "Hiring plan Q1".into(), pinned: false, unread: false, project_id: Some("Growth".into()), section: None },
                ChatRow { id: "f3".into(), title: "Churn analysis".into(), pinned: false, unread: false, project_id: Some("Growth".into()), section: None },
                ChatRow { id: "f4".into(), title: "Vendor renewals".into(), pinned: false, unread: false, project_id: Some("Operations".into()), section: None },
            ],
            work_area: true,
            panel_heading: "Start",
            side_panel: rsx! {
                FlatStartPanel {
                    tools: vec![row("Web search", "Searches the open web"), row("Spreadsheet", "Formulas and charts"), row("Document", "Drafts and edits")],
                    suggested: vec![row("Weekly revenue summary", "From Revenue overview"), row("Pipeline risks", "From Company register"), row("Onboarding checklist", "From Workspace setup"), row("Brand guidelines", "From File library")],
                }
            },
            content: rsx! { p { "Page heading" } p { "First line of placeholder text." } p { "Second line." } },
        }
    }
}

#[test]
fn flat_frame_at_rest_opens_start_tab_with_tools_and_suggested_rows() {
    let html = render(flat_at_rest);
    assert_eq!(html.matches("kit-flat-start__row").count(), 7, "{html}");
    assert_eq!(html.matches("kit-flat-start__group").count(), 2, "{html}");
    assert!(html.contains("Tools"), "{html}");
    assert!(html.contains("Suggested"), "{html}");
    assert!(html.contains("aria-selected=\"true\""), "{html}");
    assert!(html.contains("New tab"), "{html}");
}

#[test]
fn flat_frame_at_rest_lists_four_chats_under_pinned_and_folders() {
    let html = render(flat_at_rest);
    assert_eq!(
        html.matches("class=\"kit-frame__row-open\"").count(),
        4,
        "{html}"
    );
    for title in [
        "Pricing review",
        "Hiring plan Q1",
        "Churn analysis",
        "Vendor renewals",
    ] {
        assert!(html.contains(title), "{title}: {html}");
    }
    for project in ["Growth", "Operations", "Finance"] {
        assert!(html.contains(project), "{project}: {html}");
    }
}

fn flat_app() -> Element {
    rsx! {
        WorkspaceFrameFlat {
            content: rsx! { p { "Flat body" } },
            top_bar: false,
        }
    }
}

#[test]
fn flat_frame_without_top_bar_has_no_header() {
    let html = render(flat_app);
    assert!(html.contains("data-style=\"flat\""));
    assert!(!html.contains("kit-frame__bar"));
    assert!(html.contains("Flat body"));
}

#[test]
fn flat_frame_header_shows_default_share_and_more_actions() {
    fn app() -> Element {
        rsx! { WorkspaceFrameFlat { content: rsx! { p { "Body" } }, current_item: "Folders".to_string() } }
    }
    let html = render(app);
    assert!(html.contains("aria-label=\"Share\""));
    assert!(html.contains("aria-label=\"More actions for Folders\""));
}
