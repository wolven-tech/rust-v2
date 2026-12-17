use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn PlanItem() -> Element {
    use rv2_kit::blocks::plan_comparison_section::*;
    let mut billing = use_signal(|| MONTHLY.to_string());
    // Feature rows with inclusion for Solo, Team, Studio.
    const FEATURES: [(&str, [bool; 3]); 7] = [
        ("Unlimited boards", [false, true, true]),
        ("Custom domain", [false, true, true]),
        ("API access", [false, true, true]),
        ("Scheduled exports", [true, true, true]),
        ("Single sign-on", [false, false, true]),
        ("Dedicated onboarding", [false, false, true]),
        ("Email support", [true, true, true]),
    ];
    let features = |col: usize| -> Vec<PlanFeature> {
        FEATURES
            .iter()
            .map(|(label, included)| PlanFeature {
                label: label.to_string(),
                included: included[col],
            })
            .collect()
    };
    let limits = |readers: &str, seats: &str, workspaces: &str| {
        vec![
            PlanLimit {
                label: "Monthly readers".into(),
                value: readers.into(),
            },
            PlanLimit {
                label: "Seats".into(),
                value: seats.into(),
            },
            PlanLimit {
                label: "Workspaces".into(),
                value: workspaces.into(),
            },
        ]
    };
    let integrations = |sync: &str, selection: &str| PlanIntegrations {
        names: vec!["Chatroom".into(), "Tracker".into(), "Docs hub".into()],
        sync_label: sync.into(),
        selection_label: selection.into(),
    };
    let plans = vec![
        Plan {
            id: "solo".into(),
            name: "Solo".into(),
            price_monthly: 19.0,
            price_yearly: 15.0,
            billing_note_monthly: "Billed monthly".into(),
            billing_note_yearly: "Billed yearly at $180".into(),
            cta_label: "Start free trial".into(),
            cta_href: "#".into(),
            highlighted: false,
            badge: None,
            limits: limits("5k", "2", "1"),
            integrations: integrations("Sync daily", "Choose 2 of 8"),
            features: features(0),
        },
        Plan {
            id: "team".into(),
            name: "Team".into(),
            price_monthly: 59.0,
            price_yearly: 47.0,
            billing_note_monthly: "Billed monthly".into(),
            billing_note_yearly: "Billed yearly at $564".into(),
            cta_label: "Start free trial".into(),
            cta_href: "#".into(),
            highlighted: true,
            badge: Some("Most chosen".into()),
            limits: limits("50k", "10", "3"),
            integrations: integrations("Sync hourly", "Choose 4 of 8"),
            features: features(1),
        },
        Plan {
            id: "studio".into(),
            name: "Studio".into(),
            price_monthly: 149.0,
            price_yearly: 119.0,
            billing_note_monthly: "Billed monthly".into(),
            billing_note_yearly: "Billed yearly at $1,428".into(),
            cta_label: "Start free trial".into(),
            cta_href: "#".into(),
            highlighted: false,
            badge: None,
            limits: limits("500k", "Unlimited", "10"),
            integrations: integrations("Sync live", "Choose 8 of 8"),
            features: features(2),
        },
    ];
    rsx! {
        Item { slug: "plan-comparison-section", name: "PlanComparisonSection",
            PlanComparisonSection {
                plans: plans,
                heading: "Pick the plan that fits your team",
                intro: "Every plan includes scheduled exports and email support.",
                yearly_saving_label: "Save 15%".to_string(),
                selected_billing: billing(),
                on_billing_change: move |b: String| billing.set(b),
            }
        }
    }
}
