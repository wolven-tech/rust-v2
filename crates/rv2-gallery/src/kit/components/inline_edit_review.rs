use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn InlineEditReviewDemo() -> Element {
    use rv2_kit::components::inline_edit_review::{InlineEditReview, Segment};
    let mut last = use_signal(String::new);
    rsx! {
        Item { slug: "inline-edit-review", name: "InlineEditReview",
            InlineEditReview {
                segments: vec![
                    Segment::Same("Hello team, the revised console is now ".to_string()),
                    Segment::Change { removed: "available".to_string(), inserted: "live".to_string() },
                    Segment::Same(" for every account. It loads ".to_string()),
                    Segment::Change { removed: "a lot quicker than the old one".to_string(), inserted: "faster than before".to_string() },
                    Segment::Same(", and reports can be exported as CSV ".to_string()),
                    Segment::Change { removed: "with a single".to_string(), inserted: "in one".to_string() },
                    Segment::Same(" step.".to_string()),
                ],
                caption_text: "Proposed edit · shorten the note",
                on_complete: move |t: String| last.set(format!("accepted {t}")),
                on_text_change: move |t: String| last.set(format!("edited {} chars", t.len())),
            }
            div { class: "gl-out", "data-out": "inline-edit-review", "{last()}" }
        }
    }
}
