use crate::common::render;
use crate::writer;
use dioxus::prelude::*;
use rv2_kit::components::annotation_sidebar::{
    AnnotationSidebar, Note, NoteFilter, NoteSort, NoteState, filter_counts, is_patch,
    relative_label, visible_notes,
};
use std::collections::BTreeMap;

pub(crate) fn note(id: &str, text: &str, at: i64) -> Note {
    Note {
        note_id: id.to_string(),
        writer: writer("Ada"),
        posted_at: at,
        note_text: text.to_string(),
        note_state: NoteState::Open,
    }
}

#[test]
fn only_slash_patch_notes_are_patches() {
    assert!(is_patch("/patch rename heading"));
    assert!(!is_patch("please /patch later"));
}

#[test]
fn patches_filter_and_counts_split_by_prefix() {
    let notes = vec![note("a", "/patch x", 1), note("b", "why?", 2)];
    assert_eq!(filter_counts(&notes), (2, 1, 1));
    let shown = visible_notes(
        &notes,
        NoteFilter::Patches,
        NoteSort::Newest,
        &BTreeMap::new(),
        false,
    );
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].note_id, "a");
}

#[test]
fn newest_first_orders_by_time_and_hide_resolved_drops_them() {
    let notes = vec![note("old", "a", 1), note("new", "b", 9)];
    let mut overrides = BTreeMap::new();
    overrides.insert("old".to_string(), true);
    let newest = visible_notes(&notes, NoteFilter::All, NoteSort::Newest, &overrides, false);
    assert_eq!(newest[0].note_id, "new");
    let hidden = visible_notes(&notes, NoteFilter::All, NoteSort::Newest, &overrides, true);
    assert_eq!(hidden.len(), 1);
}

#[test]
fn relative_label_picks_a_unit() {
    assert_eq!(relative_label(1000, 1000 - 30), "just now");
    assert_eq!(relative_label(1000, 1000 - 600), "10 min ago");
    assert_eq!(relative_label(100_000, 0), "1 d ago");
}

#[test]
fn annotation_sidebar_renders_empty_line_and_no_items() {
    fn app() -> Element {
        rsx! { AnnotationSidebar { acting_writer: writer("Me") } }
    }
    let html = render(app);
    assert!(html.contains("No notes yet"));
    assert!(!html.contains("data-note-id"));
}

#[test]
fn annotation_sidebar_marks_only_patch_notes_runnable() {
    fn app() -> Element {
        let notes = vec![note("p", "/patch fix", 1), note("q", "hello", 2)];
        rsx! { AnnotationSidebar { notes, acting_writer: writer("Me"), now_secs: 10 } }
    }
    let html = render(app);
    assert_eq!(html.matches("Apply patch").count(), 1);
    assert!(html.contains("<time"));
}
