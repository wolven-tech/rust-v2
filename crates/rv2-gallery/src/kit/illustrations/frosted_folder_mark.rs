use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn FolderDemo() -> Element {
    use rv2_kit::illustrations::frosted_folder_mark::{FrostedFolderMark, SizeStep};
    rsx! {
        Item { slug: "frosted-folder-mark", name: "FrostedFolderMark",
            div { style: "width: min(100%, 560px); margin: 0 auto;",
                FrostedFolderMark { size_token: SizeStep::Md }
            }
            p { style: "margin: 8px 0 0; text-align: center;", "Hover the folder to open it" }
        }
    }
}
