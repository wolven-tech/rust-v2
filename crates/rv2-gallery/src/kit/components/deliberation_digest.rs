use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn DeliberationDigestDemo() -> Element {
    use rv2_kit::components::deliberation_digest::{
        AgentIdentity, DeliberationDigest, DigestModel, DigestSource, DigestStep, Effort, Emphasis,
        KindSpec, TokenCounts,
    };
    use std::collections::BTreeMap;
    let step = |id: &str, kind: &str, label: &str, elapsed: Option<f64>, model: &str| DigestStep {
        step_id: id.into(),
        kind_key: kind.into(),
        step_label: label.into(),
        elapsed_time: elapsed,
        is_running: elapsed.is_none(),
        model_id: Some(model.into()),
    };
    let model = |id: &str,
                 name: &str,
                 role: &str,
                 effort: Effort,
                 time: f64,
                 tokens: (u64, u64),
                 spend: f64,
                 provider: &str,
                 note: Option<&str>| DigestModel {
        model_id: id.into(),
        display_name: name.into(),
        logo: None,
        role_label: role.into(),
        effort_level: effort,
        time_taken: time,
        provider_name: provider.into(),
        token_counts: Some(TokenCounts {
            input: tokens.0,
            output: tokens.1,
        }),
        spend: Some(spend),
        selection_note: note.map(Into::into),
    };
    let models = vec![
        model(
            "m1",
            "Quill",
            "Retrieval",
            Effort::High,
            4.0,
            (12_400, 1_900),
            0.07,
            "Northwind",
            Some("Chosen for long context"),
        ),
        model(
            "m2",
            "Harbor",
            "Critique",
            Effort::Low,
            1.0,
            (3_100, 420),
            0.01,
            "Kestrel",
            None,
        ),
        model(
            "m3",
            "Lumen",
            "Drafting",
            Effort::Max,
            3.0,
            (30_200, 4_100),
            0.18,
            "Halcyon",
            None,
        ),
    ];
    let mark = |colour: &str| {
        Some(format!(
            "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'%3E%3Crect width='24' height='24' rx='6' fill='{colour}'/%3E%3C/svg%3E"
        ))
    };
    let sources = vec![
        DigestSource {
            source_name: "Pricing page".into(),
            source_detail: Some("2024".into()),
            source_href: None,
            logo: mark("%234f46e5"),
        },
        DigestSource {
            source_name: "Changelog".into(),
            source_detail: Some("v3.2".into()),
            source_href: None,
            logo: mark("%230f766e"),
        },
        DigestSource {
            source_name: "Competitor filings".into(),
            source_detail: Some("Q2".into()),
            source_href: None,
            logo: mark("%23b45309"),
        },
    ];
    let kind = |label: &str, mark: &str| KindSpec {
        kind_label: label.into(),
        kind_emphasis: Emphasis::Normal,
        kind_mark: Some(mark.into()),
    };
    let kinds = BTreeMap::from([
        ("lookup".to_string(), kind("Lookup", "⌕")),
        ("compare".to_string(), kind("Compare", "⇄")),
        ("verify".to_string(), kind("Verify", "✓")),
    ]);
    rsx! {
        Item { slug: "deliberation-digest", name: "DeliberationDigest",
            DeliberationDigest {
                step_list: vec![
                    step("s1", "lookup", "Pulled the pricing table", Some(4.0), "m1"),
                    step("s2", "lookup", "Opened the release notes", Some(3.0), "m1"),
                    step("s3", "compare", "Matched tiers to usage", Some(2.0), "m3"),
                    step("s4", "compare", "Ranked the two options", Some(2.0), "m3"),
                    step("s5", "verify", "Checked totals against the invoice", Some(1.0), "m2"),
                    step("s6", "verify", "Checking the final figures", None, "m2"),
                ],
                model_list: models,
                source_list: sources,
                total_source_count: Some(9),
                is_reasoning: true,
                expected_time: Some(14.0),
                kind_table: kinds,
                agent_identity: Some(AgentIdentity { agent_id: "planner".into(), agent_emphasis: Emphasis::Normal }),
            }
        }
    }
}
