use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn QuickActionPaletteDemo() -> Element {
    use rv2_kit::components::quick_action_palette::{Command, CommandGroup, QuickActionPalette};
    let mut last = use_signal(String::new);
    let cmd = |id: &str, name: &str, mark: Option<&str>, note: &str, combo: Option<&str>| Command {
        command_id: id.into(),
        command_name: name.into(),
        command_note: Some(note.into()),
        command_mark: mark.map(|m| rsx! { "{m}" }),
        key_combo: combo.map(|c| c.to_string()),
        match_terms: vec![name.to_lowercase()],
    };
    let groups = vec![
        CommandGroup {
            group_id: "suggested".into(),
            group_name: "Suggested".into(),
            commands: vec![
                cmd("sync", "Sync sources", Some("S"), "2 new", Some("Mod 1")),
                cmd(
                    "digest",
                    "Morning digest",
                    Some("D"),
                    "Today",
                    Some("Mod 2"),
                ),
                cmd(
                    "ledger",
                    "Ledger export",
                    Some("L"),
                    "Monthly",
                    Some("Mod 3"),
                ),
                cmd("plan", "Plan the week", Some("C"), "Mon", Some("Mod 4")),
                cmd("reply", "Draft reply", Some("M"), "Inbox", Some("Mod 5")),
            ],
        },
        CommandGroup {
            group_id: "nav".into(),
            group_name: "Go to".into(),
            commands: vec![
                cmd("inbox", "Inbox", None, "6 waiting on you", Some("g i")),
                cmd("runs", "Runs", None, "3 running", Some("g r")),
                cmd("billing", "Billing", None, "Renews 1 Dec", Some("g b")),
            ],
        },
        CommandGroup {
            group_id: "act".into(),
            group_name: "Actions".into(),
            commands: vec![
                cmd("new", "New request", None, "Start a run", Some("n")),
                cmd("export", "Export log", None, "Last 30 days", None),
            ],
        },
    ];
    rsx! {
        Item { slug: "quick-action-palette", name: "QuickActionPalette",
            QuickActionPalette {
                command_groups: groups,
                focus_on_mount: false,
                on_command: move |(id, arg): (String, Option<String>)| last.set(format!("command {id} {arg:?}")),
                on_dismiss: move |_| last.set("dismiss".into()),
            }
            div { class: "gl-out", "data-out": "quick-action-palette", "{last()}" }
        }
    }
}
