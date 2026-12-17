use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::file_drop_area::{ItemState, extension_of, format_bytes, rejection};

#[test]
fn file_rejection_checks_type_then_size() {
    let accepted = vec![".pdf".to_string()];
    assert_eq!(extension_of("Report.PDF"), ".pdf");
    assert!(rejection("a.pdf", 10, &accepted, 100).is_none());
    assert!(rejection("a.exe", 10, &accepted, 100).is_some());
    assert!(
        rejection("a.pdf", 200, &accepted, 100)
            .unwrap()
            .starts_with("Too large")
    );
    assert_eq!(format_bytes(1536), "1.5 KB");
    let _ = ItemState::Queued;
}

#[test]
fn file_rejection_accepts_extensions_with_or_without_dot() {
    let bare = vec!["pdf".to_string(), "CSV".to_string()];
    assert!(rejection("report.pdf", 10, &bare, 100).is_none());
    assert!(rejection("data.csv", 10, &bare, 100).is_none());
    assert!(rejection("a.exe", 10, &bare, 100).is_some());
}

#[test]
fn file_drop_renders_zone_and_summary() {
    let html = render(|| rsx! { rv2_kit::components::file_drop_area::FileDropArea {} });
    assert!(html.contains("Drop files here or browse"));
    assert!(html.contains("role=\"status\""));
}

#[test]
fn file_drop_zone_is_a_label_for_the_picker() {
    let html = render(|| rsx! { rv2_kit::components::file_drop_area::FileDropArea {} });
    assert!(html.contains("<label class=\"kit-fda__zone\""));
    assert!(html.contains("role=\"button\""));
    assert!(html.contains("for=\"kit-fda-"));
}

fn file_drop_rest_rows() -> Vec<rv2_kit::components::file_drop_area::FileItem> {
    use rv2_kit::components::file_drop_area::FileItem;
    vec![
        FileItem {
            item_id: "close".into(),
            file_name: "close-pack.csv".into(),
            byte_size: 3_984_589,
            item_state: ItemState::Uploading,
            progress: 0.4,
            error_text: None,
            seconds_left: Some(6),
        },
        FileItem {
            item_id: "brief".into(),
            file_name: "brief.pdf".into(),
            byte_size: 239_616,
            item_state: ItemState::Done,
            progress: 1.0,
            error_text: None,
            seconds_left: None,
        },
        FileItem {
            item_id: "setup".into(),
            file_name: "setup.exe".into(),
            byte_size: 12_582_912,
            item_state: ItemState::Rejected,
            progress: 0.0,
            error_text: Some("Type not permitted".into()),
            seconds_left: None,
        },
    ]
}

#[test]
fn file_drop_at_rest_shows_one_symbol_and_the_title_and_hint() {
    let html = render(|| {
        rsx! {
            rv2_kit::components::file_drop_area::FileDropArea {
                title_text: Some("Add files to this list".to_string()),
                hint_text: Some("Accepts PDF and CSV".to_string()),
            }
        }
    });
    assert_eq!(html.matches("class=\"kit-fda__symbol\"").count(), 1);
    assert!(html.contains("Add files to this list"));
    assert!(html.contains("Accepts PDF and CSV"));
}

#[test]
fn file_drop_rest_list_has_in_progress_stored_and_refused_rows_in_order() {
    let html = render(|| {
        rsx! {
            rv2_kit::components::file_drop_area::FileDropArea { initial_items: file_drop_rest_rows() }
        }
    });
    let progress = html.find("close-pack.csv").expect("in-progress row");
    let stored = html.find("brief.pdf").expect("stored row");
    let refused = html.find("setup.exe").expect("refused row");
    assert!(progress < stored && stored < refused, "{html}");
    assert!(
        html.contains("1.5 MB of 3.8 MB · about 6 seconds left"),
        "{html}"
    );
    assert!(html.contains("Stored"), "{html}");
    assert!(html.contains("Type not permitted"), "{html}");
    assert_eq!(html.matches("role=\"progressbar\"").count(), 2, "{html}");
}

#[test]
fn file_drop_rest_summary_counts_each_state_once() {
    let html = render(|| {
        rsx! {
            rv2_kit::components::file_drop_area::FileDropArea { initial_items: file_drop_rest_rows() }
        }
    });
    assert!(
        html.contains("1 in progress · 1 stored · 1 refused"),
        "{html}"
    );
}

#[test]
fn file_drop_refused_row_has_discard_but_no_try_again() {
    let html = render(|| {
        rsx! {
            rv2_kit::components::file_drop_area::FileDropArea { initial_items: file_drop_rest_rows() }
        }
    });
    assert_eq!(html.matches(">Discard<").count(), 3, "{html}");
    assert_eq!(html.matches(">Try again<").count(), 0, "{html}");
    assert!(!html.contains(">Remove<") && !html.contains(">Retry<"));
}

#[test]
fn file_drop_summary_appends_failed_only_when_an_upload_failed() {
    use rv2_kit::components::file_drop_area::summary_text;
    assert_eq!(
        summary_text((1, 1, 1, 0)),
        "1 in progress · 1 stored · 1 refused"
    );
    assert_eq!(
        summary_text((0, 2, 0, 1)),
        "0 in progress · 2 stored · 0 refused · 1 failed"
    );
}

#[test]
fn file_drop_time_left_reads_seconds_then_minutes() {
    use rv2_kit::components::file_drop_area::{seconds_left_from, time_left_text};
    assert_eq!(time_left_text(1), "about 1 second left");
    assert_eq!(time_left_text(6), "about 6 seconds left");
    assert_eq!(time_left_text(61), "about 2 minutes left");
    assert_eq!(seconds_left_from(0.0, 0.5), None);
    assert_eq!(seconds_left_from(1000.0, 0.0), None);
    assert_eq!(seconds_left_from(1000.0, 0.5), Some(1));
    assert_eq!(seconds_left_from(3000.0, 0.4), Some(5));
}

#[test]
fn file_drop_sizes_drop_a_trailing_point_zero() {
    assert_eq!(format_bytes(239_616), "234 KB");
    assert_eq!(format_bytes(12_582_912), "12 MB");
    assert_eq!(format_bytes(3_984_589), "3.8 MB");
}
