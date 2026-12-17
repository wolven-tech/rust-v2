//! Gallery demo for the spend flow diagram: one support reply, its unit switch echoed
//! below, a streaming toggle for the sheen, and a second diagram whose unit the host owns.

use dioxus::prelude::*;
use rv2_kit::components::series_trend_chart::SeriesTone;
use rv2_kit::components::spend_flow_diagram::{
    FlowApp, FlowLink, FlowModel, FlowOutcome, FlowSource, OutcomeTone, PreviousTotals, SourceKind,
    SpendFlowDiagram, SpendUnit,
};

fn app(label: &str) -> FlowApp {
    FlowApp {
        name: label.into(),
        path: None,
        icon: None,
        color: None,
        tile: None,
    }
}

fn sources() -> Vec<FlowSource> {
    let mut lookup = FlowSource {
        id: "lookup".into(),
        label: "Lookup results".into(),
        kind: SourceKind::Tool,
        color: None,
        avatar: None,
        apps: vec![
            app("Help desk"),
            app("Orders"),
            app("Billing"),
            app("Shipping"),
        ],
        total: Some(5),
        file: None,
    };
    lookup.color = Some(SeriesTone::Series3);
    vec![
        FlowSource {
            id: "instructions".into(),
            label: "Instructions".into(),
            kind: SourceKind::System,
            color: None,
            avatar: None,
            apps: Vec::new(),
            total: None,
            file: None,
        },
        FlowSource {
            id: "customer".into(),
            label: "Customer message".into(),
            kind: SourceKind::User,
            color: None,
            avatar: None,
            apps: Vec::new(),
            total: None,
            file: None,
        },
        FlowSource {
            id: "agent".into(),
            label: "Agent steps".into(),
            kind: SourceKind::Agent,
            color: None,
            avatar: None,
            apps: Vec::new(),
            total: None,
            file: None,
        },
        lookup,
        FlowSource {
            id: "file".into(),
            label: "Attached file".into(),
            kind: SourceKind::File,
            color: None,
            avatar: None,
            apps: Vec::new(),
            total: None,
            file: Some("PDF".into()),
        },
        FlowSource {
            id: "notes".into(),
            label: "Saved notes".into(),
            kind: SourceKind::Memory,
            color: None,
            avatar: None,
            apps: Vec::new(),
            total: None,
            file: None,
        },
    ]
}

fn models() -> Vec<FlowModel> {
    vec![
        FlowModel {
            id: "large".into(),
            label: "Large model".into(),
            logo: None,
            price: Some(15.0),
            color: None,
        },
        FlowModel {
            id: "mid".into(),
            label: "Mid model".into(),
            logo: None,
            price: Some(3.0),
            color: Some(SeriesTone::Series1),
        },
        FlowModel {
            id: "small".into(),
            label: "Small model".into(),
            logo: None,
            price: Some(0.5),
            color: Some(SeriesTone::Series2),
        },
    ]
}

fn outcomes() -> Vec<FlowOutcome> {
    vec![
        FlowOutcome {
            id: "delivered".into(),
            label: "Delivered".into(),
            tone: Some(OutcomeTone::Delivered),
            color: None,
        },
        FlowOutcome {
            id: "retried".into(),
            label: "Retried".into(),
            tone: Some(OutcomeTone::Retried),
            color: None,
        },
        FlowOutcome {
            id: "cancelled".into(),
            label: "Cancelled".into(),
            tone: Some(OutcomeTone::Wasted),
            color: None,
        },
    ]
}

fn link(from: &str, to: &str, tokens: f64, cost: f64) -> FlowLink {
    FlowLink {
        from: from.into(),
        to: to.into(),
        tokens,
        cost: Some(cost),
    }
}

/// The large model's outgoing (14,500) matches its incoming; the agent steps and the
/// cancelled outcome are both at zero.
fn links() -> Vec<FlowLink> {
    vec![
        link("instructions", "large", 4_200.0, 0.21),
        link("customer", "large", 1_800.0, 0.09),
        link("customer", "mid", 600.0, 0.012),
        link("agent", "mid", 0.0, 0.0),
        link("lookup", "large", 3_000.0, 0.15),
        link("lookup", "small", 1_200.0, 0.006),
        link("file", "large", 5_500.0, 0.275),
        link("notes", "mid", 900.0, 0.018),
        link("notes", "small", 400.0, 0.002),
        link("large", "delivered", 9_500.0, 0.475),
        link("large", "retried", 5_000.0, 0.25),
        link("mid", "delivered", 1_200.0, 0.024),
        link("mid", "retried", 300.0, 0.006),
        link("small", "delivered", 1_100.0, 0.0055),
        link("small", "retried", 500.0, 0.0025),
    ]
}

#[component]
pub fn SpendFlowDiagramDemo() -> Element {
    let mut last = use_signal(String::new);
    let mut streaming = use_signal(|| false);
    let mut owned_unit = use_signal(|| SpendUnit::Cost);
    let previous = PreviousTotals {
        tokens: Some(19_000.0),
        cost: Some(0.80),
    };
    let owned_label = format!("{:?}", owned_unit());

    rsx! {
        section { class: "spend-flow-demo",
            button {
                r#type: "button",
                "aria-pressed": if streaming() { "true" } else { "false" },
                onclick: move |_| streaming.set(!streaming()),
                if streaming() { "Stop streaming" } else { "Start streaming" }
            }
            SpendFlowDiagram {
                sources: sources(),
                models: models(),
                outcomes: outcomes(),
                links: links(),
                title: "Support reply",
                previous: Some(previous),
                streaming: streaming(),
                on_unit_change: move |unit: SpendUnit| last.set(format!("unit {unit:?}")),
            }
            div { class: "gl-out", "data-out": "spend-flow-diagram", "{last()}" }
            SpendFlowDiagram {
                sources: sources(),
                models: models(),
                outcomes: outcomes(),
                links: links(),
                title: "Same run, unit held by the host",
                unit: Some(owned_unit()),
                on_unit_change: move |unit: SpendUnit| owned_unit.set(unit),
            }
            div { class: "gl-out", "data-out": "spend-flow-diagram-controlled", "{owned_label}" }
        }
    }
}
