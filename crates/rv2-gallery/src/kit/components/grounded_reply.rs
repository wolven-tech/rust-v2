use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn GroundedReplyDemo() -> Element {
    use rv2_kit::components::grounded_reply::{GroundedReply, SourceEntry, VoteEvent};
    let mut last = use_signal(String::new);
    let source = |id: &str, chip: &str, snippet: &str| SourceEntry {
        entry_id: id.into(),
        chip_text: chip.into(),
        link_target: None,
        leading_mark: None,
        snippet: Some(snippet.into()),
    };
    let sources = vec![
        source(
            "s1",
            "Q2 report",
            "Revenue grew 12 percent quarter over quarter.",
        ),
        source(
            "s2",
            "Churn sheet",
            "Gross churn fell to 3.1 percent in June.",
        ),
        source(
            "s3",
            "Pricing review",
            "The Pro tier moved to annual billing in March.",
        ),
        source(
            "s4",
            "Support log",
            "Refund requests dropped after the onboarding change.",
        ),
        source("s5", "Board notes", "Target for Q3: churn under 3 percent."),
    ];
    rsx! {
        Item { slug: "grounded-reply", name: "GroundedReply",
            GroundedReply {
                heading_text: "Why did revenue grow in Q2?",
                source_entries: sources,
                answer_text: "Revenue grew 12 percent in Q2 [1], and churn fell to 3.1 percent in June [2].\n\nThe March move to annual billing drove most of the lift [3].\n\n- Refund requests fell after the onboarding update [4].\n- The Q3 target is churn under 3 percent [5].",
                next_questions: vec!["What drove the growth?".to_string(), "Which cohort churned most?".to_string()],
                vote_down_reasons: vec!["Wrong facts".to_string(), "Too vague".to_string()],
                on_vote: move |v: VoteEvent| last.set(format!("vote {:?} {:?}", v.vote, v.reason)),
                on_next_question_chosen: move |q: String| last.set(format!("next {q}")),
                on_copy_requested: move |t: String| last.set(format!("copy {} chars", t.len())),
                on_retry_requested: move |_| last.set("retry".into()),
            }
            div { class: "gl-out", "data-out": "grounded-reply", "{last()}" }
        }
    }
}
