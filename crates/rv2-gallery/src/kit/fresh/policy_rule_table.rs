//! Policy rule table demo: a refund decision with four earlier requests in the history foot. Picking a face re-checks
//! that request from the first rule; the decision line reports the rules each check matched.

use dioxus::prelude::*;
use rv2_kit::components::policy_rule_table::{
    AgentRef, HitPolicy, InputColumn, OutputCell, OutputColumn, PolicyRuleTable, Request, Rule,
    Tone, Value,
};

fn money(value: &Value) -> String {
    match value {
        Value::Number(amount) => format!("${amount:.2}"),
        Value::Text(text) => text.clone(),
    }
}

fn refund_inputs() -> Vec<InputColumn> {
    vec![
        InputColumn::new("amount", "Amount")
            .typed("number")
            .formatted(money),
        InputColumn::new("tier", "Tier").typed("text"),
        InputColumn::new("reason", "Reason").typed("text"),
        InputColumn::new("days", "Days").typed("number"),
    ]
}

fn refund_outputs() -> Vec<OutputColumn> {
    vec![
        OutputColumn::new("decision", "Decision").weighted(1.2),
        OutputColumn::new("next", "Next step"),
    ]
}

fn refund_rules() -> Vec<Rule> {
    vec![
        Rule::new("r1")
            .when("amount", "> 500")
            .then("decision", OutputCell::toned("Review", Tone::Warn))
            .then("next", OutputCell::text("#refunds"))
            .note("Large refunds need a manager"),
        Rule::new("r2")
            .when("amount", "<= 50")
            .when("days", "<= 30")
            .then("decision", OutputCell::toned("Approve", Tone::Ok))
            .then("next", OutputCell::text("Refund"))
            .note("Small and recent"),
        Rule::new("r3")
            .when("amount", "[50..500]")
            .when("tier", "\"Gold\", \"Platinum\"")
            .when("days", "<= 60")
            .then("decision", OutputCell::toned("Approve", Tone::Ok))
            .then("next", OutputCell::text("Refund"))
            .note("Loyal customers"),
        Rule::new("r4")
            .when("reason", "\"Damaged\", \"Lost\"")
            .when("days", "<= 30")
            .then("decision", OutputCell::toned("Approve", Tone::Ok))
            .then("next", OutputCell::text("Refund"))
            .note("Ask for a photo if damaged"),
        Rule::new("r5")
            .when("reason", "\"Changed mind\"")
            .when("days", "> 14")
            .then("decision", OutputCell::toned("Reject", Tone::Bad))
            .then("next", OutputCell::text("Reply"))
            .note("Outside the 14-day window"),
        Rule::new("r6")
            .when("days", "> 60")
            .then("decision", OutputCell::toned("Reject", Tone::Bad))
            .then("next", OutputCell::text("Reply"))
            .note("Too late for a refund"),
        Rule::new("r7")
            .then("decision", OutputCell::toned("Review", Tone::Warn))
            .then("next", OutputCell::text("Ticket"))
            .note("Anything else"),
    ]
}

fn refund_requests() -> Vec<Request> {
    vec![
        Request::new("sofia", "Sofia Marín")
            .source("Intercom")
            .detail("Order #4655")
            .value("amount", 120.0)
            .value("tier", "Basic")
            .value("reason", "Changed mind")
            .value("days", 20.0),
        Request::new("daniel", "Daniel Okafor")
            .source("Intercom")
            .detail("Order #4611")
            .value("amount", 480.0)
            .value("tier", "Gold")
            .value("reason", "Damaged")
            .value("days", 10.0),
        Request::new("priya", "Priya Raman")
            .source("Email")
            .detail("Order #4602")
            .value("amount", 900.0)
            .value("tier", "Platinum")
            .value("reason", "Lost")
            .value("days", 5.0),
        Request::new("tomas", "Tomás Ruiz")
            .source("Phone")
            .detail("Order #4590")
            .value("amount", 35.0)
            .value("tier", "Basic")
            .value("reason", "Damaged")
            .value("days", 12.0),
        Request::new("ilse", "Ilse Brandt")
            .source("Web form")
            .detail("Order #4577")
            .value("amount", 220.0)
            .value("tier", "Basic")
            .value("reason", "Changed mind")
            .value("days", 40.0),
    ]
}

#[component]
pub fn PolicyRuleTableDemo() -> Element {
    let all = refund_requests();
    let mut current = use_signal(|| all[0].clone());
    let mut pace = use_signal(|| 600u32);
    let mut last_check = use_signal(|| "none yet".to_string());

    let shown = current();
    let history: Vec<Request> = all
        .iter()
        .filter(|request| request.id != shown.id)
        .cloned()
        .collect();
    let lookup = all.clone();
    let decided = last_check();

    rsx! {
        div { class: "kit-prt-demo",
            PolicyRuleTable {
                name: "Refund approval",
                inputs: refund_inputs(),
                outputs: refund_outputs(),
                rules: refund_rules(),
                hit_policy: HitPolicy::First,
                request: shown,
                history: history,
                version: Some("v3".to_string()),
                agent: Some(AgentRef {
                    id: "refund-agent".to_string(),
                    name: "Refund agent".to_string(),
                }),
                pace: pace(),
                on_pick: move |id: String| {
                    if let Some(next) = lookup.iter().find(|request| request.id == id) {
                        current.set(next.clone());
                    }
                },
                on_decide: move |ids: Vec<String>| {
                    let text = if ids.is_empty() {
                        "no rule".to_string()
                    } else {
                        ids.join(", ")
                    };
                    last_check.set(text);
                },
            }
            div { class: "kit-prt-demo__bar",
                p { class: "kit-prt__status", "Matched in last check: {decided}" }
                button {
                    r#type: "button",
                    class: "kit-prt__pace",
                    onclick: move |_| pace.set(300),
                    "Faster"
                }
                button {
                    r#type: "button",
                    class: "kit-prt__pace",
                    onclick: move |_| pace.set(1200),
                    "Slower"
                }
            }
        }
    }
}
