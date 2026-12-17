use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ChangeReplayDemo() -> Element {
    use rv2_kit::components::change_replay::{ChangeEvent, ChangeReplay, ReplayAuthor};
    let ev = |at: f64, file: &str, added: u32| ChangeEvent {
        at_offset: at,
        file_path: file.into(),
        lines_added: added,
        lines_removed: 1,
        line_details: vec!["+ new line".into()],
    };
    rsx! {
        Item { slug: "change-replay", name: "ChangeReplay",
            ChangeReplay {
                author: ReplayAuthor { author_id: "writer".into(), author_name: "Writer agent".into() },
                context_text: Some("Rewriting the onboarding copy".to_string()),
                change_events: vec![
                    ev(1.0, "onboarding.md", 12),
                    ev(2.0, "style.md", 4),
                    ev(3.0, "onboarding.md", 3),
                    ev(4.5, "tone.md", 7),
                    ev(6.0, "onboarding.md", 9),
                    ev(8.0, "faq.md", 15),
                ],
                axis_length: Some(10.0),
            }
        }
    }
}
