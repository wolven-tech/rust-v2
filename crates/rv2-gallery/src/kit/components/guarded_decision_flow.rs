use dioxus::prelude::*;
use rv2_kit::components::guarded_decision_flow::{
    Decision, DecisionModel, EventField, GuardedDecisionFlow, LoopAction, LoopEvent, LoopRule,
    ModelDetail, OptionScore, ReviewDest,
};

fn field(label: &str, value: &str) -> EventField {
    EventField {
        label: label.into(),
        value: value.into(),
    }
}

fn option(id: &str, label: &str, score: f64) -> OptionScore {
    OptionScore {
        id: id.into(),
        label: label.into(),
        score,
    }
}

#[expect(clippy::too_many_arguments)]
fn dispute(
    id: &str,
    title: &str,
    source: &str,
    text: &str,
    fields: Vec<EventField>,
    choice: &str,
    scores: Vec<OptionScore>,
    outcome: Option<&str>,
) -> LoopEvent {
    LoopEvent {
        id: id.into(),
        title: title.into(),
        text: Some(text.into()),
        source: Some(source.into()),
        fields,
        decision: Decision {
            choice: choice.into(),
            scores,
        },
        outcome: outcome.map(str::to_string),
    }
}

fn events() -> Vec<LoopEvent> {
    vec![
        dispute(
            "d-101",
            "Duplicate charge on my subscription",
            "Support inbox",
            "Same Team renewal was billed twice on the same day. The customer asks for the second charge to be reversed.",
            vec![field("Amount", "49"), field("Plan", "Team")],
            "credit-account",
            vec![
                option("credit-account", "Credit refund", 0.94),
                option("help-article", "Send help article", 0.11),
                option("open-bug-report", "Bug report", 0.07),
            ],
            Some("Credit account"),
        ),
        dispute(
            "d-102",
            "Charged after cancelling",
            "Billing portal",
            "The account closed on the 3rd, but a monthly charge posted on the 5th.",
            vec![field("Amount", "120"), field("Plan", "Pro")],
            "credit-account",
            vec![
                option("credit-account", "Credit refund", 0.71),
                option("review", "Ask a person", 0.22),
                option("help-article", "Send help article", 0.07),
            ],
            Some("Credit account"),
        ),
        dispute(
            "d-103",
            "How do I download past invoices",
            "Chat widget",
            "The customer cannot find where invoices are listed in the dashboard.",
            vec![field("Amount", "0"), field("Plan", "Starter")],
            "help-article",
            vec![
                option("help-article", "Send help article", 0.96),
                option("credit-account", "Credit refund", 0.03),
                option("open-bug-report", "Bug report", 0.01),
            ],
            Some("Send help article"),
        ),
        dispute(
            "d-104",
            "Refund for a removed team seat",
            "Support inbox",
            "Six seats were removed mid-cycle. The customer wants the prorated amount back.",
            vec![field("Amount", "240"), field("Plan", "Team")],
            "credit-account",
            vec![
                option("credit-account", "Credit refund", 0.90),
                option("help-article", "Send help article", 0.06),
                option("open-bug-report", "Bug report", 0.04),
            ],
            Some("Finance review"),
        ),
        dispute(
            "d-105",
            "Card charged twice, a third time",
            "Email",
            "A third identical charge posted this month. Two refunds were already issued on this account.",
            vec![field("Amount", "49"), field("Plan", "Team")],
            "credit-account",
            vec![
                option("credit-account", "Credit refund", 0.93),
                option("help-article", "Send help article", 0.05),
                option("open-bug-report", "Bug report", 0.02),
            ],
            None,
        ),
        dispute(
            "d-106",
            "Tax region wrong on an invoice",
            "Web form",
            "The VAT line shows the wrong country for a customer who moved last month.",
            vec![field("Amount", "36"), field("Plan", "Pro")],
            "open-bug-report",
            vec![
                option("open-bug-report", "Bug report", 0.88),
                option("help-article", "Send help article", 0.09),
                option("credit-account", "Credit refund", 0.03),
            ],
            None,
        ),
    ]
}

/// Refunds already issued on the event's account. Kept in the demo, not in the event, because the first event
/// carries exactly two field chips.
fn refunds_issued(event: &LoopEvent) -> u32 {
    match event.id.as_str() {
        "d-104" => 1,
        "d-105" => 2,
        _ => 0,
    }
}

fn amount(event: &LoopEvent) -> f64 {
    event
        .fields
        .iter()
        .find(|f| f.label == "Amount")
        .and_then(|f| f.value.parse().ok())
        .unwrap_or(f64::INFINITY)
}

fn amount_at_most_fifty(event: &LoopEvent) -> bool {
    amount(event) <= 50.0
}

fn amount_operands(event: &LoopEvent) -> Vec<EventField> {
    vec![field("Amount", &format!("{:.0}", amount(event)))]
}

fn fewer_than_two_refunds(event: &LoopEvent) -> bool {
    refunds_issued(event) < 2
}

fn refund_operands(event: &LoopEvent) -> Vec<EventField> {
    vec![field("Refunds issued", &refunds_issued(event).to_string())]
}

fn rules() -> Vec<LoopRule> {
    vec![
        LoopRule {
            id: "amount-limit".into(),
            code: "amount at most 50".into(),
            why: Some("Larger credits need a finance sign-off.".into()),
            test: amount_at_most_fifty,
            operands: amount_operands,
        },
        LoopRule {
            id: "refund-count".into(),
            code: "refunds issued below 2".into(),
            why: Some("Repeat refunds on one account go to finance.".into()),
            test: fewer_than_two_refunds,
            operands: refund_operands,
        },
    ]
}

fn actions() -> Vec<LoopAction> {
    vec![
        LoopAction {
            id: "credit-account".into(),
            label: "Credit account".into(),
            via: Some("Billing ledger".into()),
            logo: Some("B".into()),
            count: Some(41),
        },
        LoopAction {
            id: "help-article".into(),
            label: "Send help article".into(),
            via: Some("Help centre".into()),
            logo: Some("H".into()),
            count: Some(128),
        },
        LoopAction {
            id: "open-bug-report".into(),
            label: "Open bug report".into(),
            via: Some("Issue tracker".into()),
            logo: Some("I".into()),
            count: Some(17),
        },
    ]
}

fn model() -> DecisionModel {
    DecisionModel {
        id: "triage-b".into(),
        name: "Triage model".into(),
        subtitle: Some("Model B".into()),
        details: vec![
            ModelDetail {
                label: "Version".into(),
                value: "2026.11".into(),
                icon: None,
            },
            ModelDetail {
                label: "Calibration window".into(),
                value: "30 days".into(),
                icon: None,
            },
        ],
    }
}

fn review() -> ReviewDest {
    ReviewDest {
        label: "Finance review".into(),
        via: Some("Support team".into()),
        count: Some(23),
    }
}

#[component]
pub fn GuardedDecisionFlowDemo() -> Element {
    let mut last_route = use_signal(|| "none yet".to_string());
    let mut last_threshold = use_signal(|| "0.85 (default)".to_string());

    rsx! {
        section { class: "kit-gdf-demo", style: "max-width: 64rem;",
            GuardedDecisionFlow {
                events: events(),
                actions: actions(),
                rules: rules(),
                model: model(),
                review: Some(review()),
                default_threshold: 0.85,
                auto_play: true,
                on_route: Some(EventHandler::new(move |(event, to): (LoopEvent, String)| {
                    last_route.set(format!("{} to {}", event.title, to));
                })),
                on_threshold_change: Some(EventHandler::new(move |value: f64| {
                    last_threshold.set(format!("{value:.2}"));
                })),
            }
            p { class: "kit-gdf-demo__log", "Last route: {last_route}" }
            p { class: "kit-gdf-demo__log", "Threshold: {last_threshold}" }
        }
    }
}
