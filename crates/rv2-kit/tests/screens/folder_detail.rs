use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::folder_detail::{
    Account as FolderAccount, FileItem, FileKind, FolderDetail, ShareState, crumb_path, range_ids,
    type_ahead_index,
};

fn folder_files() -> Vec<FileItem> {
    let file = |id: &str, name: &str, kind: FileKind| FileItem {
        id: id.into(),
        name: name.into(),
        kind,
        updated_at: "Nov 18".into(),
        subtitle: "Ada · Nov 18".into(),
        preview_url: None,
    };
    vec![
        file("a", "Brief.pdf", FileKind::Pdf),
        file("b", "Budget.xlsx", FileKind::Sheet),
        file("c", "Brand notes", FileKind::Doc),
        file("d", "Brief v2.pdf", FileKind::Pdf),
    ]
}

#[test]
fn shift_range_is_inclusive_in_either_direction() {
    let files = folder_files();
    assert_eq!(range_ids(&files, 1, 3), vec!["b", "c", "d"]);
    assert_eq!(range_ids(&files, 2, 0), vec!["a", "b", "c"]);
}

#[test]
fn type_ahead_finds_the_next_match_from_the_focused_card() {
    let files = folder_files();
    assert_eq!(type_ahead_index(&files, "bri", 0), Some(0));
    assert_eq!(type_ahead_index(&files, "bri", 1), Some(3));
    assert_eq!(type_ahead_index(&files, "zz", 0), None);
}

#[test]
fn breadcrumb_path_runs_from_root_to_the_chosen_level() {
    let crumbs = vec![
        "Clients".to_string(),
        "Juniper".to_string(),
        "Q3 Campaign".to_string(),
    ];
    assert_eq!(crumb_path(&crumbs, 1), "Clients / Juniper");
    assert_eq!(crumb_path(&crumbs, 2), "Clients / Juniper / Q3 Campaign");
}

fn folder_loaded_app() -> Element {
    rsx! {
        FolderDetail {
            folder_name: "Q3 Campaign",
            crumbs: vec!["Clients".to_string(), "Juniper".to_string(), "Q3 Campaign".to_string()],
            account: FolderAccount { name: "Ada Lovelace".into(), avatar_url: None },
            files: folder_files(),
            share_state: ShareState::Shared,
        }
    }
}

fn folder_empty_app() -> Element {
    rsx! {
        FolderDetail {
            account: FolderAccount { name: "Ada Lovelace".into(), avatar_url: None },
            is_empty: true,
        }
    }
}

fn folder_loading_app() -> Element {
    rsx! {
        FolderDetail {
            account: FolderAccount { name: "Ada Lovelace".into(), avatar_url: None },
            is_loading: true,
        }
    }
}

#[test]
fn folder_cards_name_their_kind_and_the_breadcrumb_marks_the_current_level() {
    let html = render(folder_loaded_app);
    assert!(html.contains("aria-label=\"Brief.pdf, PDF\""));
    assert!(html.contains("role=\"listbox\""));
    assert!(html.contains("aria-multiselectable=\"true\""));
    assert!(html.contains("aria-current=\"page\""));
    assert!(html.contains("Shared"));
}

#[test]
fn folder_empty_offers_a_chat_and_loading_marks_busy() {
    let empty = render(folder_empty_app);
    assert!(empty.contains("No files yet"));
    assert!(empty.contains("Start a chat about this folder"));
    let loading = render(folder_loading_app);
    assert!(loading.contains("aria-busy=\"true\""));
    assert!(!loading.contains("No files yet"));
}
