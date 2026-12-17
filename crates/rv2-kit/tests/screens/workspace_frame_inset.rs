use crate::common::render;
use crate::names;
use dioxus::prelude::*;
use rv2_kit::screens::workspace_frame_flat::WorkspaceFrameFlat;
use rv2_kit::screens::workspace_frame_inset::{
    Artifact, ArtifactKind, ChatRow, FrameStyle, MenuIcon, MenuItem, WidthRange, WorkspaceFrame,
    clamp_width, drag_width, group_chats, open_tab_index, reset_width, resize_key,
};

#[test]
fn opening_a_suggested_row_twice_activates_the_tab_it_already_has() {
    let names = vec![None, Some("Brand guidelines".to_string())];
    assert_eq!(open_tab_index(&names, "Brand guidelines"), Some(1));
    assert_eq!(open_tab_index(&names, "Pipeline risks"), None);
    assert_eq!(open_tab_index(&[None], "Start"), None);
}

fn frame_app() -> Element {
    rsx! {
        WorkspaceFrame {
            content: rsx! { p { "Page body" } },
            current_item: "Folders".to_string(),
            workspace_name: "Northwind".to_string(),
            chat_list: vec![ChatRow { id: "c1".into(), title: "Pricing review".into(), pinned: true, unread: false, project_id: None, section: None }],
            side_cards: false,
        }
    }
}

fn folded_frame_app() -> Element {
    rsx! {
        WorkspaceFrame {
            content: rsx! { p { "Screen body" } },
            current_item: "Tasks".to_string(),
            menu_items: vec![
                MenuItem { item_label: "Agents".into(), item_icon: MenuIcon::Dot },
                MenuItem { item_label: "Tasks".into(), item_icon: MenuIcon::Folder },
            ],
            default_sidebar_open: false,
            side_cards: false,
        }
    }
}

fn artifact_of(kind: ArtifactKind) -> Artifact {
    let (name, body) = match kind {
        ArtifactKind::Document => ("Brief.md", "First paragraph.\n\nSecond paragraph."),
        ArtifactKind::Sheet => ("Budget.csv", "Item, Qty\nTea, 2"),
        ArtifactKind::Folder => ("Specs", "alpha.md\nbeta.md"),
        ArtifactKind::Code => ("main.rs", "fn main() {}"),
        ArtifactKind::Image => ("chart.png", "https://example.test/chart.png"),
    };
    Artifact {
        name: name.into(),
        kind,
        body: body.into(),
    }
}

#[component]
fn ArtifactTabHost(kind: ArtifactKind) -> Element {
    rsx! {
        WorkspaceFrame {
            content: rsx! { p { "Page body" } },
            work_area: true,
            initial_tabs: vec![artifact_of(kind)],
            side_cards: false,
        }
    }
}

fn render_artifact_tab(kind: ArtifactKind) -> String {
    let mut dom = VirtualDom::new_with_props(ArtifactTabHost, ArtifactTabHostProps { kind });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn flat_artifact_app() -> Element {
    rsx! {
        WorkspaceFrameFlat {
            content: rsx! { p { "Flat page" } },
            work_area: true,
            initial_tabs: vec![artifact_of(ArtifactKind::Sheet)],
        }
    }
}

#[test]
fn frame_groups_pinned_then_recent_then_projects() {
    let chats = vec![
        ChatRow {
            id: "a".into(),
            title: "A".into(),
            pinned: true,
            unread: false,
            project_id: None,
            section: None,
        },
        ChatRow {
            id: "b".into(),
            title: "B".into(),
            pinned: false,
            unread: true,
            project_id: Some("Ops".into()),
            section: None,
        },
        ChatRow {
            id: "c".into(),
            title: "C".into(),
            pinned: false,
            unread: false,
            project_id: None,
            section: None,
        },
    ];
    let groups = group_chats(&chats, &names(&["Ops"]));
    assert_eq!(groups.pinned.len(), 1);
    assert_eq!(groups.recent.len(), 1);
    assert_eq!(groups.by_project[0].1.len(), 1);
}

#[test]
fn frame_widths_clamp_drag_keys_and_reset() {
    let range = WidthRange::new(264.0, 200.0, 420.0);
    assert_eq!(clamp_width(999.0, 200.0, 420.0), 420.0);
    assert_eq!(drag_width(264.0, 100.0, 40.0, range, false), 204.0);
    assert_eq!(drag_width(264.0, 100.0, -200.0, range, false), 200.0);
    assert_eq!(drag_width(264.0, 100.0, 1000.0, range, false), 420.0);
    assert_eq!(
        drag_width(
            340.0,
            500.0,
            400.0,
            WidthRange::new(340.0, 260.0, 560.0),
            true
        ),
        440.0
    );
    assert_eq!(
        resize_key(264.0, "ArrowRight", false, "ArrowRight", range),
        Some(280.0)
    );
    assert_eq!(
        resize_key(264.0, "ArrowRight", true, "ArrowRight", range),
        Some(312.0)
    );
    assert_eq!(
        resize_key(264.0, "Home", false, "ArrowRight", range),
        Some(200.0)
    );
    assert_eq!(
        resize_key(264.0, "End", false, "ArrowRight", range),
        Some(420.0)
    );
    assert_eq!(resize_key(264.0, "a", false, "ArrowRight", range), None);
    assert_eq!(reset_width(range), 264.0);
    assert_eq!(FrameStyle::Flat.as_str(), "flat");
}

#[test]
fn inset_frame_respects_side_cards_and_top_bar_flags() {
    let html = render(frame_app);
    assert!(html.contains("data-style=\"inset\""));
    assert!(!html.contains("kit-frame__card"));
    assert!(html.contains("aria-current=\"true\""));
    assert!(html.contains("Pricing review"));
    assert!(html.contains("Northwind"));
}

#[test]
fn folded_frame_renders_screen_body_with_active_entry() {
    let html = render(folded_frame_app);
    assert!(html.contains("data-sidebar=\"folded\""));
    assert!(html.contains("Screen body"));
    assert!(html.contains("aria-current=\"true\""));
}

#[test]
fn document_artifact_tab_renders_paragraphs_in_its_viewer() {
    let html = render_artifact_tab(ArtifactKind::Document);
    assert!(html.contains("data-kind=\"document\""));
    assert!(html.contains("First paragraph."));
    assert!(html.contains("Second paragraph."));
    assert!(html.contains("aria-label=\"Brief.md\""));
}

#[test]
fn sheet_artifact_tab_renders_rows_as_table_cells() {
    let html = render_artifact_tab(ArtifactKind::Sheet);
    assert!(html.contains("data-kind=\"sheet\""));
    assert!(html.contains("<td>Tea</td>"));
    assert!(html.contains("<td>2</td>"));
}

#[test]
fn folder_artifact_tab_lists_each_entry() {
    let html = render_artifact_tab(ArtifactKind::Folder);
    assert!(html.contains("data-kind=\"folder\""));
    assert!(html.contains("alpha.md"));
    assert!(html.contains("beta.md"));
}

#[test]
fn code_artifact_tab_renders_source_in_a_code_block() {
    let html = render_artifact_tab(ArtifactKind::Code);
    assert!(html.contains("data-kind=\"code\""));
    assert!(html.contains("<pre class=\"kit-frame__code\""));
    assert!(html.contains("fn main() {}"));
}

#[test]
fn image_artifact_tab_names_its_picture_as_alt_text() {
    let html = render_artifact_tab(ArtifactKind::Image);
    assert!(html.contains("data-kind=\"image\""));
    assert!(html.contains("src=\"https://example.test/chart.png\""));
    assert!(html.contains("alt=\"chart.png\""));
}

#[test]
fn artifact_tab_is_the_active_tab_at_mount() {
    let html = render_artifact_tab(ArtifactKind::Sheet);
    assert!(html.contains("aria-selected=\"true\""));
    assert!(html.contains("aria-label=\"Close Budget.csv\""));
    assert!(html.contains("data-active=\"true\""));
}

#[test]
fn flat_frame_opens_artifact_tabs_it_is_given() {
    let html = render(flat_artifact_app);
    assert!(html.contains("data-style=\"flat\""));
    assert!(html.contains("data-kind=\"sheet\""));
    assert!(html.contains("Flat page"));
}
