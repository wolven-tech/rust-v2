use crate::kit::Item;
use dioxus::prelude::*;
use std::collections::BTreeMap;

#[component]
pub fn AgentClashMapDemo() -> Element {
    use rv2_kit::agents::agent_clash_map::{
        AgentClashMap, Clash, ClashWeight, Harness, Participant, Side,
    };
    let mut last = use_signal(String::new);
    let participants = vec![
        Participant {
            id: "ana".into(),
            name: "Ana Cruz".into(),
            note: Some("Invoice rounding, checkout side".into()),
        },
        Participant {
            id: "mira".into(),
            name: "Mira Okafor".into(),
            note: Some("Nightly release candidate".into()),
        },
        Participant {
            id: "dev".into(),
            name: "Dev Patel".into(),
            note: Some("Retry tests for webhooks".into()),
        },
        Participant {
            id: "sol".into(),
            name: "Sol Varga".into(),
            note: Some("Upgrade guide and changelog".into()),
        },
        Participant {
            id: "lee".into(),
            name: "Lee Park".into(),
            note: Some("Billing regression review".into()),
        },
        Participant {
            id: "ivo".into(),
            name: "Ivo Lind".into(),
            note: Some("Ledger schema migration".into()),
        },
        Participant {
            id: "rui".into(),
            name: "Rui Santos".into(),
            note: Some("Refund edge cases".into()),
        },
        Participant {
            id: "yuki".into(),
            name: "Yuki Tanaka".into(),
            note: Some("Webhook retries".into()),
        },
    ];
    let side = |person: &str, agent: &str, harness: Option<&str>| Side {
        participant_id: person.into(),
        agent_name: agent.into(),
        harness_key: harness.map(Into::into),
    };
    let clashes = vec![
        Clash {
            id: "files".into(),
            weight: ClashWeight::Decide,
            label: "Shared files".into(),
            summary: "Both agents are rewriting invoice.rs. One merge will conflict.".into(),
            sides: vec![
                side("ana", "Coder", Some("cli")),
                side("sol", "Docs writer", None),
            ],
        },
        Clash {
            id: "overwrite".into(),
            weight: ClashWeight::Decide,
            label: "Overwrite risk".into(),
            summary: "The ledger migration drops the column the refund fix still writes.".into(),
            sides: vec![
                side("ivo", "Migrator", Some("cli")),
                side("rui", "Fixer", Some("cloud")),
            ],
        },
        Clash {
            id: "refund".into(),
            weight: ClashWeight::Notice,
            label: "Contradiction".into(),
            summary: "The release notes say refunds round down; the new helper rounds to even."
                .into(),
            sides: vec![
                side("mira", "Release bot", Some("cloud")),
                side("lee", "Billing bot", Some("cli")),
            ],
        },
        Clash {
            id: "same-files".into(),
            weight: ClashWeight::Notice,
            label: "Same files".into(),
            summary: "Ana's reviewer and Lee's tester both edit the billing fixtures.".into(),
            sides: vec![
                side("ana", "Reviewer", Some("cli")),
                side("lee", "Tester", Some("cli")),
            ],
        },
        Clash {
            id: "retry".into(),
            weight: ClashWeight::Notice,
            label: "Duplicate fix".into(),
            summary: "Dev's tester and Rui's fixer both patch the webhook retry loop.".into(),
            sides: vec![
                side("dev", "Tester", Some("cli")),
                side("rui", "Fixer", Some("cloud")),
            ],
        },
        Clash {
            id: "plan".into(),
            weight: ClashWeight::Notice,
            label: "Stale plan".into(),
            summary: "Ivo's migration plan predates Lee's fixture change.".into(),
            sides: vec![
                side("ivo", "Migrator", Some("cli")),
                side("lee", "Tester", Some("cli")),
            ],
        },
        Clash {
            id: "guide".into(),
            weight: ClashWeight::Faint,
            label: "Same work".into(),
            summary: "Two agents are writing the same upgrade-guide section.".into(),
            sides: vec![
                side("dev", "Tester", Some("cli")),
                side("sol", "Docs writer", None),
            ],
        },
        Clash {
            id: "tests".into(),
            weight: ClashWeight::Faint,
            label: "Same tests".into(),
            summary: "Both agents are adding fixtures for the refund path.".into(),
            sides: vec![
                side("mira", "Release bot", Some("cloud")),
                side("rui", "Fixer", Some("cloud")),
            ],
        },
    ];
    let mut harnesses: BTreeMap<String, Harness> = BTreeMap::new();
    harnesses.insert(
        "cli".to_string(),
        Harness {
            display_name: Some("Terminal agent".into()),
            mark: Some(">_".into()),
        },
    );
    harnesses.insert(
        "cloud".to_string(),
        Harness {
            display_name: Some("Cloud run".into()),
            mark: Some("C".into()),
        },
    );
    rsx! {
        Item { slug: "agent-clash-map", name: "AgentClashMap",
            AgentClashMap {
                participants,
                clashes,
                harnesses,
                min_height: 340,
                on_select_clash: move |id: Option<String>| {
                    last.set(match id {
                        Some(id) => format!("clash open {id}"),
                        None => "clash closed".to_string(),
                    });
                },
                on_select_participant: move |id: Option<String>| {
                    last.set(match id {
                        Some(id) => format!("agent open for {id}"),
                        None => "agent closed".to_string(),
                    });
                },
            }
            div { class: "gl-out", "data-out": "agent-clash-map", "{last()}" }
        }
    }
}
