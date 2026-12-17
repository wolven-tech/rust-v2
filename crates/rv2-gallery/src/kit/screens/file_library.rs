use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick};
use dioxus::prelude::*;
use rv2_kit::screens::file_library::{
    Account as LibraryAccount, FileLibrary, Folder, Kind, Scope, Template, TemplateAction,
};

#[component]
pub fn FileLibraryDemo() -> Element {
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "no action yet".to_string());
    let loading = mode() == Mode::Loading;
    let empty = mode() == Mode::Empty;
    rsx! {
        Item { slug: "file-library", name: "FileLibrary",
            ModePick { slug: "file-library", mode, last: last() }
            div { style: "height: 760px; overflow: hidden; border: 1px solid var(--kit-rule-soft);",
                FileLibrary {
                    account: LibraryAccount { name: "Ada Lovelace".into(), avatar_url: None },
                    is_loading: loading,
                    is_empty: empty,
                    folders: vec![
                        Folder { id: "f1".into(), name: "Q3 Campaign".into(), scope: Scope::Shared, file_count: 12 },
                        Folder { id: "f2".into(), name: "Drafts".into(), scope: Scope::Private, file_count: 3 },
                        Folder { id: "f3".into(), name: "Board packs".into(), scope: Scope::Shared, file_count: 7 },
                        Folder { id: "f4".into(), name: "Hiring".into(), scope: Scope::Private, file_count: 5 },
                    ],
                    templates: vec![
                        Template { id: "t1".into(), name: "Brand guidelines".into(), kind: Kind::Doc, owner: "Ada".into(), scope: Scope::Shared },
                        Template { id: "t2".into(), name: "Campaign budget".into(), kind: Kind::Sheet, owner: "Lin".into(), scope: Scope::Mine },
                        Template { id: "t3".into(), name: "Client onboarding kit".into(), kind: Kind::Pdf, owner: "Sam".into(), scope: Scope::Shared },
                        Template { id: "t4".into(), name: "Weekly status report".into(), kind: Kind::Doc, owner: "Ada".into(), scope: Scope::Mine },
                    ],
                    on_create_folder: move |_| last.set("create folder".into()),
                    on_add_template: move |_| last.set("add template".into()),
                    on_open_folder: move |id: String| last.set(format!("open folder {id}")),
                    on_use_template: move |id: String| last.set(format!("use template {id}")),
                    on_template_action: move |(id, action): (String, TemplateAction)| last.set(format!("{action:?} {id}")),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                }
            }
        }
    }
}
