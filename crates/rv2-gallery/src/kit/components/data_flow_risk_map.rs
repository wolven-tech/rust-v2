use dioxus::prelude::*;
use rv2_kit::components::data_flow_risk_map::{
    Boundary, DataClass, DataFlowRiskMap, Flow, Logo, Node, NodeKind, Risk, RiskLevel,
};

fn node(id: &str, name: &str, detail: &str, kind: NodeKind, col: f64, row: f64) -> Node {
    Node {
        id: id.into(),
        name: name.into(),
        detail: Some(detail.into()),
        kind,
        col,
        row,
        photo: None,
        logo: None,
        color: None,
        tags: vec![],
    }
}

fn flow(id: &str, label: &str, from: &str, to: &str, data: DataClass) -> Flow {
    Flow {
        id: id.into(),
        from: from.into(),
        to: to.into(),
        label: label.into(),
        data,
        encrypted: true,
        redacted: false,
        risk: None,
    }
}

fn risk(level: RiskLevel, title: &str, fix: &str) -> Option<Risk> {
    Some(Risk {
        level,
        title: title.into(),
        fix: Some(fix.into()),
    })
}

#[component]
pub fn DataFlowRiskMapDemo() -> Element {
    let mut last = use_signal(String::new);

    let mut customer = node(
        "customer",
        "Customer",
        "Chat widget user",
        NodeKind::Person,
        0.0,
        0.0,
    );
    customer.tags = vec!["EU".into()];
    let lead = node(
        "lead",
        "Support lead",
        "Reviews escalations",
        NodeKind::Person,
        0.0,
        2.0,
    );
    let mut agent = node(
        "agent",
        "Triage agent",
        "Support assistant v3",
        NodeKind::Agent,
        1.0,
        1.0,
    );
    agent.tags = vec!["Tier 2".into(), "Read-only refunds".into()];
    let mut tickets = node(
        "tickets",
        "Ticket store",
        "Case history",
        NodeKind::Store,
        2.0,
        0.0,
    );
    tickets.logo = Some(Logo::Mark("TS".into()));
    tickets.tags = vec!["EU".into(), "Kept 2 years".into()];
    let mut transcripts = node(
        "transcripts",
        "Transcript cache",
        "Raw chat logs",
        NodeKind::Store,
        2.0,
        2.0,
    );
    transcripts.tags = vec!["Encrypted at rest".into()];
    let model = node(
        "model",
        "Model host",
        "Hosted model API",
        NodeKind::Service,
        3.0,
        0.0,
    );
    let analytics = node(
        "analytics",
        "Product analytics",
        "Usage dashboards",
        NodeKind::Service,
        3.0,
        2.0,
    );
    let mut payments = node(
        "payments",
        "Payments API",
        "Refund rails",
        NodeKind::Service,
        4.0,
        1.0,
    );
    payments.tags = vec!["PCI scope".into()];
    let mailer = node(
        "mailer",
        "Email sender",
        "Outbound replies",
        NodeKind::Service,
        4.0,
        2.5,
    );

    let nodes = vec![
        customer,
        lead,
        agent,
        tickets,
        transcripts,
        model,
        analytics,
        payments,
        mailer,
    ];

    let boundaries = vec![
        Boundary {
            id: "ours".into(),
            label: "Our cloud".into(),
            nodes: vec!["agent".into(), "tickets".into(), "transcripts".into()],
        },
        Boundary {
            id: "vendors".into(),
            label: "Vendors".into(),
            nodes: vec![
                "model".into(),
                "analytics".into(),
                "payments".into(),
                "mailer".into(),
            ],
        },
    ];

    let flows = vec![
        Flow {
            risk: risk(
                RiskLevel::High,
                "Card numbers reach the model unmasked",
                "Mask card numbers at intake, before the agent reads the message",
            ),
            ..flow(
                "intake",
                "Customer message in",
                "customer",
                "agent",
                DataClass::Pii,
            )
        },
        flow(
            "case-write",
            "Write case notes",
            "agent",
            "tickets",
            DataClass::Pii,
        ),
        Flow {
            redacted: true,
            ..flow(
                "prompt",
                "Redacted prompt",
                "agent",
                "model",
                DataClass::Pii,
            )
        },
        Flow {
            risk: risk(
                RiskLevel::Medium,
                "Names and emails leave unredacted for analytics",
                "Strip names and emails before the export job runs",
            ),
            ..flow(
                "insight-export",
                "Transcript export",
                "transcripts",
                "analytics",
                DataClass::Pii,
            )
        },
        Flow {
            encrypted: false,
            ..flow(
                "transcript-store",
                "Keep raw transcript",
                "agent",
                "transcripts",
                DataClass::Pii,
            )
        },
        flow(
            "refund",
            "Issue refund",
            "agent",
            "payments",
            DataClass::Secret,
        ),
        flow("reply", "Send reply", "agent", "mailer", DataClass::Pii),
        flow(
            "escalate",
            "Escalation summary",
            "agent",
            "lead",
            DataClass::Internal,
        ),
        flow(
            "review",
            "Lead reads case",
            "tickets",
            "lead",
            DataClass::Internal,
        ),
    ];

    let trace = vec![
        "intake".to_string(),
        "case-write".to_string(),
        "prompt".to_string(),
        "insight-export".to_string(),
    ];

    let clean_nodes = vec![
        node(
            "scheduler",
            "Scheduler",
            "Runs the nightly sync",
            NodeKind::Agent,
            0.0,
            0.0,
        ),
        node(
            "calendar",
            "Calendar",
            "Shared team calendar",
            NodeKind::Service,
            1.0,
            0.0,
        ),
    ];
    let clean_flows = vec![flow(
        "sync",
        "Calendar sync",
        "scheduler",
        "calendar",
        DataClass::Internal,
    )];

    rsx! {
        div { class: "gl-stack",
            DataFlowRiskMap {
                name: "Triage agent data flows",
                nodes,
                boundaries,
                flows,
                trace,
                pace: 1600u32,
                on_resolve: move |flow_id: String| last.set(format!("Marked fixed: {flow_id}")),
            }
            div { class: "gl-out", "data-out": "data-flow-risk-map", "{last()}" }
            DataFlowRiskMap {
                name: "Calendar sync data flows",
                nodes: clean_nodes,
                flows: clean_flows,
            }
        }
    }
}
