use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::absence_digest::{
    AbsenceDigest, DigestEntry, EntryButton, EntryState, counts, format_elapsed, merge_order,
};

fn entry(id: &str, state: EntryState) -> DigestEntry {
    DigestEntry {
        entry_id: id.into(),
        entry_name: id.into(),
        entry_state: state,
        entry_note: None,
        button_text: EntryButton::Default,
    }
}

#[test]
fn digest_orders_by_state_and_keeps_index_when_a_row_resolves() {
    let first = vec![
        entry("done", EntryState::Completed),
        entry("wait", EntryState::AwaitingInput),
        entry("broke", EntryState::Failed),
    ];
    let order = merge_order(&[], &first);
    assert_eq!(order, vec!["wait", "broke", "done"]);
    let resolved = vec![
        entry("done", EntryState::Completed),
        entry("wait", EntryState::Completed),
        entry("broke", EntryState::Failed),
    ];
    assert_eq!(
        merge_order(&order, &resolved),
        vec!["wait", "broke", "done"]
    );
    assert_eq!(counts(&resolved), (0, 1, 2));
    assert_eq!(format_elapsed(3_700), "1h 1m");
}

#[test]
fn digest_renders_busy_row_and_hides_its_button_when_asked() {
    fn app() -> Element {
        rsx! {
            AbsenceDigest {
                away_since: 0i64,
                current_time: 3_600i64,
                digest_entries: vec![
                    DigestEntry {
                        entry_id: "x".into(),
                        entry_name: "Invoice run".into(),
                        entry_state: EntryState::AwaitingInput,
                        entry_note: None,
                        button_text: EntryButton::Hidden,
                    },
                ],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("Since your last visit"));
    assert!(html.contains("Invoice run"));
    assert!(!html.contains("kit-ad__action"));
}
