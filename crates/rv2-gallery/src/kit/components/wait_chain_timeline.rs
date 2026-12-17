//! Gallery demo for the wait-chain timeline: one release run across seven agents.

use dioxus::prelude::*;
use rv2_kit::components::wait_chain_timeline::{
    IdentityTone, Lane, Span, SpanKind, WaitChainTimeline, WhatIf,
};

fn lane(id: &str, name: &str, model: &str, logo: &str, tone: IdentityTone) -> Lane {
    Lane {
        id: id.into(),
        name: name.into(),
        model: Some(model.into()),
        logo: Some(logo.into()),
        color: Some(tone),
        ..Default::default()
    }
}

fn demo_lanes() -> Vec<Lane> {
    vec![
        lane("scout", "Scout", "small", "S", IdentityTone::One),
        lane("builder", "Builder", "large", "B", IdentityTone::Two),
        lane(
            "checker",
            "Checker",
            "tool runner",
            "C",
            IdentityTone::Three,
        ),
        lane("narrator", "Narrator", "small", "N", IdentityTone::Four),
        lane("localiser", "Localiser", "medium", "L", IdentityTone::Five),
        lane("snapper", "Snapper", "headless", "P", IdentityTone::Six),
        lane("reviewer", "Reviewer", "large", "R", IdentityTone::One),
    ]
}

fn step(id: &str, name: &str, lane: &str, kind: SpanKind, duration: u64, deps: &[&str]) -> Span {
    Span {
        id: id.into(),
        name: name.into(),
        lane: lane.into(),
        kind,
        duration,
        deps: deps.iter().map(|dep| dep.to_string()).collect(),
        ..Default::default()
    }
}

fn demo_spans() -> Vec<Span> {
    let mut plan = step(
        "plan",
        "Plan the change",
        "scout",
        SpanKind::Agent,
        4_000,
        &[],
    );
    plan.start = Some(0);
    let mut write = step(
        "write",
        "Write the fix",
        "builder",
        SpanKind::Llm,
        20_000,
        &["read", "search"],
    );
    write.detail = vec![
        "src/grid/layout.rs".into(),
        "src/grid/layout_tests.rs".into(),
    ];
    vec![
        plan,
        step(
            "read",
            "Read the issue",
            "scout",
            SpanKind::Tool,
            3_000,
            &["plan"],
        ),
        step(
            "search",
            "Search the code",
            "scout",
            SpanKind::Tool,
            5_000,
            &["plan"],
        ),
        write,
        step(
            "draft",
            "Draft the notes",
            "narrator",
            SpanKind::Llm,
            4_000,
            &["write"],
        ),
        step(
            "tests",
            "Run the tests",
            "checker",
            SpanKind::Tool,
            16_000,
            &["write"],
        ),
        step(
            "translate",
            "Translate the notes",
            "localiser",
            SpanKind::Llm,
            5_000,
            &["draft"],
        ),
        step(
            "screens",
            "Capture screens",
            "snapper",
            SpanKind::Tool,
            3_000,
            &["translate"],
        ),
        step(
            "review",
            "Final review",
            "reviewer",
            SpanKind::Llm,
            6_000,
            &["tests", "screens"],
        ),
    ]
}

#[component]
pub fn WaitChainTimelineDemo() -> Element {
    let mut readout = use_signal(String::new);
    rsx! {
        WaitChainTimeline {
            title: "Release run 12",
            lanes: demo_lanes(),
            spans: demo_spans(),
            on_change: move |change: WhatIf| {
                readout.set(format!(
                    "Run ends at {} ms. Critical path: {}.",
                    change.end,
                    change.critical.join(", ")
                ));
            },
        }
        p { class: "kit-wct-demo__readout", "{readout}" }
    }
}
