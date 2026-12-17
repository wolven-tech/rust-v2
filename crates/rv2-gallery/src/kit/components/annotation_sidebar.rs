use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn AnnotationSidebarDemo() -> Element {
    use rv2_kit::components::annotation_sidebar::PatchFuture;
    use rv2_kit::components::annotation_sidebar::{AnnotationSidebar, Note, NoteState, Writer};
    let mut last = use_signal(String::new);
    let writer = |name: &str| Writer {
        writer_name: name.into(),
        writer_mark: None,
    };
    let mut notes = use_signal(|| {
        vec![
            Note {
                note_id: "n1".into(),
                writer: writer("Ada Lovelace"),
                posted_at: NOW_MS as i64 / 1000 - 1_500,
                note_text: "Tighten the intro. It repeats the thesis twice.".into(),
                note_state: NoteState::Open,
            },
            Note {
                note_id: "n2".into(),
                writer: writer("Ben Okafor"),
                posted_at: NOW_MS as i64 / 1000 - 3_600,
                note_text: "/patch Shorten the second sentence to twelve words or fewer.".into(),
                note_state: NoteState::Open,
            },
            Note {
                note_id: "n3".into(),
                writer: writer("Cam Ruiz"),
                posted_at: NOW_MS as i64 / 1000 - 7_200,
                note_text: "Does the Q3 figure include refunds?".into(),
                note_state: NoteState::Open,
            },
            Note {
                note_id: "n4".into(),
                writer: writer("Ada Lovelace"),
                posted_at: NOW_MS as i64 / 1000 - 9_000,
                note_text: "Cite the 2024 retention figure from the board pack.".into(),
                note_state: NoteState::Resolved,
            },
            Note {
                note_id: "n5".into(),
                writer: writer("Ben Okafor"),
                posted_at: NOW_MS as i64 / 1000 - 18_000,
                note_text: "/patch Replace \"leverage\" with \"use\" in both headings.".into(),
                note_state: NoteState::Open,
            },
            Note {
                note_id: "n6".into(),
                writer: writer("Dia Mensah"),
                posted_at: NOW_MS as i64 / 1000 - 90_000,
                note_text: "Good, keep this paragraph as it is.".into(),
                note_state: NoteState::Resolved,
            },
        ]
    });
    rsx! {
        Item { slug: "annotation-sidebar", name: "AnnotationSidebar",
            AnnotationSidebar {
                notes: notes(),
                acting_writer: writer("You"),
                now_secs: gallery_now() as i64 / 1000,
                on_run_patch: move |n: rv2_kit::components::annotation_sidebar::Note| {
                    last.set(format!("patch {}", n.note_id));
                    Box::pin(async { Ok(()) }) as PatchFuture
                },
                on_note_added: move |n: rv2_kit::components::annotation_sidebar::Note| {
                    last.set(format!("added {}", n.note_text));
                    notes.with_mut(|list| list.push(n));
                },
                on_close_request: move |_| last.set("close".into()),
            }
            div { class: "gl-out", "data-out": "annotation-sidebar", "{last()}" }
        }
    }
}
