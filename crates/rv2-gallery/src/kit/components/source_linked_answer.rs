use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn SourceLinkedAnswerDemo() -> Element {
    use rv2_kit::components::source_linked_answer::{Reference, Segment, SourceLinkedAnswer};
    let mut last = use_signal(String::new);
    let segs = vec![
        Segment {
            text: "The launch moved to June after the partner review.".into(),
            cited_ids: vec!["r1".into()],
            starts_paragraph: true,
        },
        Segment {
            text: "Beta invitations go out the week of June 9.".into(),
            cited_ids: vec!["r3".into()],
            starts_paragraph: false,
        },
        Segment {
            text: "Engineering has signed off on the June build.".into(),
            cited_ids: vec![],
            starts_paragraph: false,
        },
        Segment {
            text: "Pricing stays the same for the Team plan.".into(),
            cited_ids: vec!["r2".into(), "r1".into()],
            starts_paragraph: true,
        },
        Segment {
            text: "The Starter tier gained two seats at no extra cost.".into(),
            cited_ids: vec!["r4".into()],
            starts_paragraph: false,
        },
        Segment {
            text: "Support hours are unchanged for every plan.".into(),
            cited_ids: vec![],
            starts_paragraph: false,
        },
    ];
    let refs = vec![
        Reference {
            ref_id: "r1".into(),
            headline: "Launch schedule update".into(),
            origin_site: "example.com".into(),
            link_target: None,
            published_on: Some("2 Oct 2026".into()),
            passage: Some("We now target June, pending the partner review.".into()),
            exact_phrase: None,
            leading_mark: Some("L".into()),
        },
        Reference {
            ref_id: "r2".into(),
            headline: "Pricing FAQ".into(),
            origin_site: "example.org".into(),
            link_target: None,
            published_on: None,
            passage: None,
            exact_phrase: None,
            leading_mark: Some("P".into()),
        },
        Reference {
            ref_id: "r3".into(),
            headline: "Beta program notes".into(),
            origin_site: "docs.example.net".into(),
            link_target: None,
            published_on: Some("20 Oct 2026".into()),
            passage: Some("Invitations go out in the week of June 9.".into()),
            exact_phrase: Some("week of June 9".into()),
            leading_mark: Some("B".into()),
        },
        Reference {
            ref_id: "r4".into(),
            headline: "Plan changes 2026".into(),
            origin_site: "example.org".into(),
            link_target: None,
            published_on: Some("28 Sep 2026".into()),
            passage: Some("The Starter plan gained two seats at no extra cost.".into()),
            exact_phrase: None,
            leading_mark: Some("C".into()),
        },
    ];
    rsx! {
        Item { slug: "source-linked-answer", name: "SourceLinkedAnswer",
            SourceLinkedAnswer {
                answer_segments: segs,
                reference_list: refs,
                pages_consulted: 6,
                start_open_ref: Some("r1".to_string()),
                trailing_action_text: Some("Open all sources".to_string()),
                on_trailing_action: move |_| last.set("open all".into()),
                on_open_request: move |r: Reference| last.set(format!("open {}", r.ref_id)),
                on_preview_change: move |id: Option<String>| last.set(format!("preview {id:?}")),
            }
            div { class: "gl-out", "data-out": "source-linked-answer", "{last()}" }
        }
    }
}
