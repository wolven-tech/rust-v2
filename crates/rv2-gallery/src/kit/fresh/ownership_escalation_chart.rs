//! Gallery demo for the ownership escalation chart: a small operations team with
//! three requests in flight. The host owns the request set, so Approve and
//! Resolve remove the request here; Raise adds one from the refund bot to show
//! the arrival. The narrow copy below falls back to the list view.

use dioxus::prelude::*;

use rv2_kit::agents::ownership_escalation_chart::{
    AgentStatus, Escalation, ModelRef, Node, NodeKind, OwnershipEscalationChart, ToolRef,
};

const RAISED_LABELS: [&str; 3] = [
    "Confirm a supplier credit",
    "Hold a shipment for review",
    "Send a reminder to a customer",
];

fn tool(name: &str) -> ToolRef {
    ToolRef {
        name: name.into(),
        logo: None,
    }
}

fn model(name: &str) -> Option<ModelRef> {
    Some(ModelRef {
        name: name.into(),
        maker_logo: None,
    })
}

fn person(id: &str, name: &str, role: &str, parent: Option<&str>) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Person,
        name: name.into(),
        parent: parent.map(String::from),
        role: Some(role.into()),
        avatar: None,
        model: None,
        tools: Vec::new(),
        status: None,
        task: None,
        color: None,
    }
}

#[allow(clippy::too_many_arguments)]
fn agent(
    id: &str,
    name: &str,
    parent: &str,
    model_name: &str,
    tools: Vec<ToolRef>,
    status: Option<AgentStatus>,
    task: Option<&str>,
) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Agent,
        name: name.into(),
        parent: Some(parent.into()),
        role: None,
        avatar: None,
        model: model(model_name),
        tools,
        status,
        task: task.map(String::from),
        color: None,
    }
}

fn team() -> Vec<Node> {
    vec![
        person("ops", "Priya Nair", "Operations director", None),
        person("finance", "Tomas Lindqvist", "Finance lead", Some("ops")),
        person("support", "Dana Ortiz", "Support lead", Some("ops")),
        agent(
            "billing",
            "Billing bot",
            "finance",
            "Model A",
            vec![tool("Ledger"), tool("Mail")],
            Some(AgentStatus::Working),
            Some("Matching 14 duplicate charges"),
        ),
        agent(
            "refunds",
            "Refund bot",
            "billing",
            "Model B",
            vec![tool("Ledger")],
            Some(AgentStatus::Working),
            Some("Drafting the refund batch"),
        ),
        agent(
            "triage",
            "Triage bot",
            "support",
            "Model B",
            ["Ticket", "Search", "Chat", "Mail", "Calendar", "Notes"]
                .into_iter()
                .map(tool)
                .collect(),
            Some(AgentStatus::Working),
            Some("Sorting nine new tickets"),
        ),
        agent(
            "faq",
            "FAQ bot",
            "support",
            "Model A",
            vec![tool("Search")],
            Some(AgentStatus::Idle),
            None,
        ),
        agent(
            "shipping",
            "Shipping bot",
            "ops",
            "Model C",
            vec![tool("Carrier API"), tool("Tracking")],
            None,
            None,
        ),
    ]
}

fn opening_requests() -> Vec<Escalation> {
    vec![
        Escalation {
            id: "esc-refund".into(),
            from: "refunds".into(),
            to: None,
            label: Some("Approve refunds over 500".into()),
        },
        Escalation {
            id: "esc-human".into(),
            from: "triage".into(),
            to: Some("support".into()),
            label: Some("Customer asked for a person".into()),
        },
        Escalation {
            id: "esc-parcel".into(),
            from: "shipping".into(),
            to: None,
            label: Some("Reroute a held parcel".into()),
        },
    ]
}

#[component]
pub fn OwnershipEscalationChartDemo() -> Element {
    let mut requests = use_signal(opening_requests);
    let mut raised = use_signal(|| 0usize);
    let mut last = use_signal(String::new);

    let nodes = team();
    let open_requests = requests();

    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 12px;",
            button {
                r#type: "button",
                onclick: move |_| {
                    let n = raised() + 1;
                    raised.set(n);
                    let label = RAISED_LABELS[(n - 1) % RAISED_LABELS.len()].to_string();
                    let request = Escalation {
                        id: format!("esc-raised-{n}"),
                        from: "refunds".into(),
                        to: None,
                        label: Some(label.clone()),
                    };
                    requests.with_mut(|list| list.push(request));
                    last.set(format!("raised {label}"));
                },
                "Raise a request"
            }
            button {
                r#type: "button",
                onclick: move |_| {
                    let mut dropped = None;
                    requests.with_mut(|list| {
                        if !list.is_empty() {
                            dropped = Some(list.remove(0).id);
                        }
                    });
                    if let Some(id) = dropped {
                        last.set(format!("resolved {id} by the host"));
                    }
                },
                "Resolve the oldest"
            }
        }
        OwnershipEscalationChart {
            nodes: nodes.clone(),
            escalations: open_requests.clone(),
            title: "Operations team",
            on_approve: move |request: Escalation| {
                last.set(format!("approved {}", request.id));
                requests.with_mut(|list| list.retain(|e| e.id != request.id));
            },
            on_reply: move |request: Escalation| {
                last.set(format!("reply to {}", request.id));
            },
        }
        div { class: "gl-out", "data-out": "ownership-escalation-chart", "{last()}" }
        div { style: "max-width: 320px; margin-top: 24px;",
            OwnershipEscalationChart {
                nodes,
                escalations: open_requests,
                title: "Narrow view",
            }
        }
    }
}
