//! shadcn's `sidebar-13` block: a settings dialog with a sidebar of sections.

use dioxus::prelude::*;

pub mod settings_dialog;

pub use settings_dialog::{SettingsDialog, SettingsSection};

/// A page holding the open settings dialog.
#[component]
pub fn Sidebar13() -> Element {
    rsx! {
        div { class: "sh:flex sh:h-svh sh:items-center sh:justify-center", SettingsDialog {} }
    }
}
