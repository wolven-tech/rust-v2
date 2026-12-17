use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ParallelEditOverlapGridDemo() -> Element {
    use rv2_kit::components::parallel_edit_overlap_grid::{
        ConflictOption, Contributor, Edit, FileRow, ParallelEditOverlapGrid,
    };
    let mut last = use_signal(String::new);
    let contributor = |id: &str, name: &str| Contributor {
        contributor_id: id.into(),
        contributor_name: name.into(),
        model_name: Some("model A".into()),
        branch_name: Some(format!("feat/{id}")),
        contributor_mark: None,
        is_active: true,
    };
    let edit = |id: &str, range: (u32, u32), editing: bool| Edit {
        contributor_id: id.into(),
        line_range: range,
        is_editing: editing,
        edit_note: None,
    };
    let rows = vec![
        FileRow {
            file_path: "src/api.rs".into(),
            edits: vec![edit("ada", (10, 40), true), edit("ben", (30, 60), true)],
            conflict: Some(vec![
                ConflictOption {
                    contributor_id: "ada".into(),
                    option_text: "Keep Ada's version".into(),
                },
                ConflictOption {
                    contributor_id: "ben".into(),
                    option_text: "Keep Ben's version".into(),
                },
            ]),
        },
        FileRow {
            file_path: "src/lib.rs".into(),
            edits: vec![edit("ada", (1, 5), false)],
            conflict: None,
        },
        FileRow {
            file_path: "src/parser.rs".into(),
            edits: vec![edit("ben", (80, 120), true), edit("cy", (100, 140), true)],
            conflict: Some(vec![
                ConflictOption {
                    contributor_id: "ben".into(),
                    option_text: "Keep Ben's version".into(),
                },
                ConflictOption {
                    contributor_id: "cy".into(),
                    option_text: "Keep Cy's version".into(),
                },
            ]),
        },
        FileRow {
            file_path: "README.md".into(),
            edits: vec![edit("cy", (12, 18), false)],
            conflict: None,
        },
        FileRow {
            file_path: "tests/api.rs".into(),
            edits: vec![edit("ben", (1, 30), false)],
            conflict: None,
        },
    ];
    rsx! {
        Item { slug: "parallel-edit-overlap-grid", name: "ParallelEditOverlapGrid",
            ParallelEditOverlapGrid {
                contributors: vec![contributor("ada", "Ada"), contributor("ben", "Ben"), contributor("cy", "Cy")],
                file_rows: rows,
                section_title: "Parallel edits",
                on_choose_option: move |(file, who): (String, String)| last.set(format!("choose {file} {who}")),
                on_merge_request: move |_| last.set("merge".into()),
            }
            div { class: "gl-out", "data-out": "parallel-edit-overlap-grid", "{last()}" }
        }
    }
}
