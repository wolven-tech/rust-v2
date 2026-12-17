use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn AbsenceDigestDemo() -> Element {
    use rv2_kit::components::absence_digest::{
        AbsenceDigest, DigestEntry, EntryButton, EntryState, TimeFormat,
    };
    let mut last = use_signal(String::new);
    let entry =
        |id: &str, name: &str, note: &str, state: EntryState, button: EntryButton| DigestEntry {
            entry_id: id.into(),
            entry_name: name.into(),
            entry_state: state,
            entry_note: Some(note.into()),
            button_text: button,
        };
    let entries = vec![
        entry(
            "e1",
            "Pricing copy needs a tier",
            "Writer asks whether to name the Team plan",
            EntryState::AwaitingInput,
            EntryButton::Label("Answer".into()),
        ),
        entry(
            "e2",
            "Invoice run waits on approval",
            "Finance approval for 14 invoices",
            EntryState::AwaitingInput,
            EntryButton::Default,
        ),
        entry(
            "e3",
            "Drive sync failed",
            "Access token expired 3 hours ago",
            EntryState::Failed,
            EntryButton::Label("Retry".into()),
        ),
        entry(
            "e4",
            "S3 export failed",
            "Bucket quota reached at 04:12",
            EntryState::Failed,
            EntryButton::Default,
        ),
        entry(
            "e5",
            "Weekly recap sent",
            "Delivered to 12 recipients",
            EntryState::Completed,
            EntryButton::Default,
        ),
        entry(
            "e6",
            "Dependency bump merged",
            "Three tests added, all green",
            EntryState::Completed,
            EntryButton::Label("View".into()),
        ),
    ];
    rsx! {
        Item { slug: "absence-digest", name: "AbsenceDigest",
            AbsenceDigest {
                away_since: (NOW_MS as i64) / 1000 - 8 * 3600 - 1200,
                digest_entries: entries,
                current_time: gallery_now() as i64 / 1000,
                time_format: TimeFormat::Elapsed,
                row_limit: 5,
                on_entry_action: move |id: String| last.set(format!("action {id}")),
                on_acknowledge: move |_| last.set("acknowledged".into()),
                on_fold_change: move |f: bool| last.set(format!("folded {f}")),
            }
            div { class: "gl-out", "data-out": "absence-digest", "{last()}" }
        }
    }
}
