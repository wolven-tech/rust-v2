use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick};
use dioxus::prelude::*;
use rv2_kit::screens::folder_detail::{
    Account as FolderAccount, FileItem, FileKind, FolderDetail, ShareState,
};

#[component]
pub fn FolderDetailDemo() -> Element {
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "no action yet".to_string());
    let loading = mode() == Mode::Loading;
    let empty = mode() == Mode::Empty;
    let file = |id: &str, name: &str, kind: FileKind| FileItem {
        id: id.into(),
        name: name.into(),
        kind,
        updated_at: "Nov 18".into(),
        subtitle: "Ada · Nov 18".into(),
        preview_url: None,
    };
    rsx! {
        Item { slug: "folder-detail", name: "FolderDetail",
            ModePick { slug: "folder-detail", mode, last: last() }
            div { style: "height: 720px; overflow: hidden; border: 1px solid var(--kit-rule-soft);",
                FolderDetail {
                    folder_name: "Q3 Campaign",
                    crumbs: vec!["Clients".to_string(), "Juniper".to_string(), "Q3 Campaign".to_string()],
                    account: FolderAccount { name: "Ada Lovelace".into(), avatar_url: None },
                    is_loading: loading,
                    is_empty: empty,
                    files: vec![
                        file("a", "Brief.pdf", FileKind::Pdf),
                        file("b", "Budget.xlsx", FileKind::Sheet),
                        file("c", "Brand notes", FileKind::Doc),
                        file("d", "Hero shot.png", FileKind::Image),
                        file("e", "Pricing.pdf", FileKind::Pdf),
                        file("f", "Pitch deck.docx", FileKind::Doc),
                        file("g", "Reach model.xlsx", FileKind::Sheet),
                        file("h", "Logo pack.png", FileKind::Image),
                        file("i", "Press kit.pdf", FileKind::Pdf),
                    ],
                    share_state: ShareState::Shared,
                    on_upload: move |names: Vec<String>| last.set(format!("upload {}", names.join(", "))),
                    on_share: move |_| last.set("share".into()),
                    on_open_file: move |id: String| last.set(format!("open file {id}")),
                    on_remove: move |ids: Vec<String>| last.set(format!("remove {}", ids.join(", "))),
                    on_start_chat: move |_| last.set("start chat".into()),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                }
            }
        }
    }
}
