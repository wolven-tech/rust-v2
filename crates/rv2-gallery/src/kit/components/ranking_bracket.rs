use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn RankingBracketDemo() -> Element {
    use rv2_kit::components::ranking_bracket::{Entrant, RankingBracket, Verdict};
    let mut last = use_signal(String::new);
    let e = |id: &str, name: &str, meta: &str, text: &str| Entrant {
        entrant_id: id.into(),
        entrant_name: name.into(),
        entrant_mark: None,
        entrant_meta: Some(meta.into()),
        entrant_text: Some(text.into()),
    };
    let entrants = || {
        vec![
            e(
                "a",
                "Dedupe table",
                "42 lines · 3 files",
                "INSERT INTO charges (key) ON CONFLICT DO NOTHING",
            ),
            e(
                "b",
                "Outbox",
                "88 lines · 5 files",
                "Write the intent, publish it from a relay",
            ),
            e(
                "c",
                "Queue retry",
                "31 lines · 2 files",
                "Re-enqueue the charge with backoff",
            ),
            e(
                "d",
                "Token guard",
                "27 lines · 2 files",
                "Reject a charge whose token was used",
            ),
            e(
                "e",
                "Client retry",
                "54 lines · 4 files",
                "Retry the gateway call with the same key",
            ),
            e(
                "f",
                "Manual review",
                "12 lines · 1 file",
                "Hold retried payments for a person",
            ),
            e(
                "g",
                "Saga",
                "120 lines · 7 files",
                "Compensate the charge when a step fails",
            ),
            e(
                "h",
                "Lock per order",
                "38 lines · 3 files",
                "Take a row lock on the order before charging",
            ),
        ]
    };
    let v = |winner: &str, rationale: &str, upper: f64, lower: f64| Verdict {
        winner_id: winner.into(),
        rationale: Some(rationale.into()),
        scores: Some((upper, lower)),
    };
    let quarterfinals = vec![
        (
            "0:0".to_string(),
            v("a", "Checks the key before the charge call.", 82.0, 74.0),
        ),
        (
            "0:1".to_string(),
            v(
                "d",
                "Smallest change that stops the second charge.",
                61.0,
                77.0,
            ),
        ),
        (
            "0:2".to_string(),
            v(
                "e",
                "Automatic, and covered by the existing retry test.",
                70.0,
                45.0,
            ),
        ),
        (
            "0:3".to_string(),
            v(
                "h",
                "The second attempt waits on the order row.",
                58.0,
                80.0,
            ),
        ),
    ];
    let mut in_progress = quarterfinals.clone();
    in_progress.push((
        "1:0".to_string(),
        v(
            "a",
            "Dedupe covers the retry window the guard misses.",
            85.0,
            79.0,
        ),
    ));
    let mut complete = in_progress.clone();
    complete.push((
        "1:1".to_string(),
        v("h", "Serializes the charge per order.", 71.0, 68.0),
    ));
    complete.push((
        "2:0".to_string(),
        v("a", "Dedupe stops duplicates before any write.", 90.0, 76.0),
    ));
    let brief = "Stop duplicate charges when a payment is retried.";
    rsx! {
        Item { slug: "ranking-bracket", name: "RankingBracket",
            RankingBracket {
                entrants: entrants(),
                verdicts: in_progress,
                pairing_in_flight: Some("1:1".to_string()),
                open_pairing: Some("0:1".to_string()),
                judge_label: "Judge model B".to_string(),
                brief: brief.to_string(),
            }
        }
        Item { slug: "ranking-bracket-complete", name: "RankingBracket",
            RankingBracket {
                entrants: entrants(),
                verdicts: complete,
                judge_label: "Judge model B".to_string(),
                brief: brief.to_string(),
                on_adopt: move |en: Entrant| last.set(format!("adopt {}", en.entrant_id)),
            }
            div { class: "gl-out", "data-out": "ranking-bracket-complete", "{last()}" }
        }
    }
}
