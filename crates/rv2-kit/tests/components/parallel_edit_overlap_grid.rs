use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::parallel_edit_overlap_grid::{
    Contributor, Edit, FileRow, ParallelEditOverlapGrid, ordered_span, spans_overlap,
};

#[test]
fn a_span_written_end_first_renders_its_line_count_without_panicking() {
    fn app() -> Element {
        rsx! {
            ParallelEditOverlapGrid {
                contributors: vec![Contributor {
                    contributor_id: "a".into(),
                    contributor_name: "Ada".into(),
                    ..Default::default()
                }],
                file_rows: vec![FileRow {
                    file_path: "src/lib.rs".into(),
                    edits: vec![Edit {
                        contributor_id: "a".into(),
                        line_range: (40, 10),
                        is_editing: false,
                        edit_note: None,
                    }],
                    conflict: None,
                }],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("lines 10–40"), "{html}");
    assert!(html.contains("width: 16%;"), "{html}");
}

#[test]
fn spans_overlap_whichever_end_is_written_first() {
    assert_eq!(ordered_span((40, 10)), (10, 40));
    assert!(spans_overlap((40, 10), (12, 14)));
    assert!(!spans_overlap((40, 10), (41, 50)));
}
