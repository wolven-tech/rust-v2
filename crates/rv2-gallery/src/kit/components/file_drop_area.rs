use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn FileDropAreaDemo() -> Element {
    use rv2_kit::components::file_drop_area::{FileDropArea, FileItem, ItemState};
    let mut last = use_signal(String::new);
    let rows = vec![
        FileItem {
            item_id: "fda-close-pack".into(),
            file_name: "close-pack.csv".into(),
            byte_size: 3_984_589,
            item_state: ItemState::Uploading,
            progress: 0.4,
            error_text: None,
            seconds_left: Some(6),
        },
        FileItem {
            item_id: "fda-brief".into(),
            file_name: "brief.pdf".into(),
            byte_size: 239_616,
            item_state: ItemState::Done,
            progress: 1.0,
            error_text: None,
            seconds_left: None,
        },
        FileItem {
            item_id: "fda-setup".into(),
            file_name: "setup.exe".into(),
            byte_size: 12_582_912,
            item_state: ItemState::Rejected,
            progress: 0.0,
            error_text: Some("Type not permitted".into()),
            seconds_left: None,
        },
    ];
    rsx! {
        Item { slug: "file-drop-area", name: "FileDropArea",
            FileDropArea {
                accepted_extensions: vec![".pdf".to_string(), ".csv".to_string()],
                title_text: Some("Add files to this list".to_string()),
                hint_text: Some("Accepts PDF and CSV".to_string()),
                initial_items: rows,
                on_list_change: move |items: Vec<FileItem>| {
                    let done = items.iter().filter(|i| i.item_state == ItemState::Done).count();
                    last.set(format!("{} files, {done} done", items.len()));
                },
            }
            div { class: "gl-out", "data-out": "file-drop-area", "{last()}" }
        }
    }
}
