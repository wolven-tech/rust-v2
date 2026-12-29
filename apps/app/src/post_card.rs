//! `PostCard` — the one component that knows about a domain type.
//!
//! It lives here rather than in `rv2-ui` on purpose: taking a [`PostView`]
//! there would make the whole kit depend on `rv2-api-types`, so every consumer
//! of a `Button` would inherit the API's shapes and rebuild whenever they
//! changed.

use dioxus::prelude::*;
use rv2_api_types::PostView;
use rv2_ui::{Card, Heading, HeadingSize, Text, Tone};

/// A single post in the list. Takes a [`PostView`] — the *same* type the API
/// serves and the folders produce — so there is no view-model to keep in sync.
#[component]
pub fn PostCard(post: PostView, #[props(default)] actions: Option<Element>) -> Element {
    // Formatted outside `rsx!`: the macro's interpolation parser does not
    // accept a call carrying a quoted argument.
    let iso = post.created_at.to_rfc3339();
    let human = post.created_at.format("%Y-%m-%d %H:%M UTC").to_string();
    rsx! {
        Card {
            article {
                Heading { size: HeadingSize::Title, "{post.title}" }
                Text { tone: Tone::Muted, class: "mt-1 whitespace-pre-wrap", "{post.content}" }
                footer { class: "mt-3 flex items-center justify-between",
                    time { class: "text-xs text-ink-faint", datetime: "{iso}", "{human}" }
                    div { class: "flex gap-2", {actions} }
                }
            }
        }
    }
}
