use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::blocks::plan_comparison_section::{
    billing_for_key, format_price, price_for, yearly_saving_percent,
};

#[test]
fn plan_price_and_saving() {
    assert_eq!(yearly_saving_percent(20.0, 16.0), 20);
    assert_eq!(format_price(49.0), "$49");
    assert_eq!(format_price(9.5), "$9.50");
    assert_eq!(billing_for_key(&Key::ArrowRight), Some("yearly"));
    assert_eq!(billing_for_key(&Key::Enter), None);
    let plan = rv2_kit::blocks::plan_comparison_section::Plan {
        id: "p".into(),
        name: "p".into(),
        price_monthly: 10.0,
        price_yearly: 100.0,
        billing_note_monthly: String::new(),
        billing_note_yearly: String::new(),
        cta_label: String::new(),
        cta_href: String::new(),
        highlighted: false,
        badge: None,
        limits: vec![],
        integrations: rv2_kit::blocks::plan_comparison_section::PlanIntegrations {
            names: vec![],
            sync_label: String::new(),
            selection_label: String::new(),
        },
        features: vec![],
    };
    assert!((price_for(&plan, "yearly") - 100.0).abs() < 1e-9);
}

#[test]
fn ssr_plan_details_closed_and_billing_radio() {
    use rv2_kit::blocks::plan_comparison_section::{
        Plan, PlanComparisonSection, PlanFeature, PlanIntegrations,
    };
    fn app() -> Element {
        rsx! {
            PlanComparisonSection {
                plans: vec![Plan {
                    id: "p".into(), name: "Team".into(), price_monthly: 10.0, price_yearly: 100.0,
                    billing_note_monthly: "m".into(), billing_note_yearly: "y".into(), cta_label: "Go".into(), cta_href: "#".into(),
                    highlighted: true, badge: Some("Popular".into()), limits: vec![],
                    integrations: PlanIntegrations { names: vec!["Slack".into()], sync_label: "s".into(), selection_label: "Choose 2 of 8".into() },
                    features: vec![PlanFeature { label: "Audit".into(), included: false }],
                }],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("role=\"radiogroup\""));
    assert!(html.contains("aria-label=\"Billing period\""));
    assert!(html.contains("aria-expanded=\"true\""));
    assert!(html.contains("Hide details"));
    assert!(html.contains("not included"));
    assert!(html.contains("per month"));
}

#[test]
fn ssr_plan_cards_open_their_details_at_rest_with_a_saving_label() {
    use rv2_kit::blocks::plan_comparison_section::{
        Plan, PlanComparisonSection, PlanFeature, PlanIntegrations, PlanLimit,
    };
    fn app() -> Element {
        let plan = |id: &str, name: &str, highlighted: bool| Plan {
            id: id.into(),
            name: name.into(),
            price_monthly: 59.0,
            price_yearly: 47.0,
            billing_note_monthly: "m".into(),
            billing_note_yearly: "y".into(),
            cta_label: "Start free trial".into(),
            cta_href: "#".into(),
            highlighted,
            badge: highlighted.then(|| "Most chosen".to_string()),
            limits: vec![PlanLimit {
                label: "Seats".into(),
                value: "10".into(),
            }],
            integrations: PlanIntegrations {
                names: vec!["Chatroom".into()],
                sync_label: "Sync hourly".into(),
                selection_label: "Choose 4 of 8".into(),
            },
            features: vec![PlanFeature {
                label: "API access".into(),
                included: false,
            }],
        };
        rsx! {
            PlanComparisonSection {
                yearly_saving_label: "Save 15%".to_string(),
                plans: vec![plan("solo", "Solo", false), plan("team", "Team", true), plan("studio", "Studio", false)],
            }
        }
    }
    let html = render(app);
    assert_eq!(
        html.matches("Hide details").count(),
        3,
        "every card opens its details"
    );
    assert_eq!(html.matches("aria-expanded=\"true\"").count(), 3);
    assert_eq!(
        html.matches("Most chosen").count(),
        1,
        "the badge marks the highlighted card only"
    );
    assert!(
        html.contains("Save 15%"),
        "the saving label shows at rest, beside Yearly"
    );
    assert!(html.contains("Choose 4 of 8"));
    assert!(html.contains("Sync hourly"));
    assert_eq!(html.matches("kit-pcs__features").count(), 3);
}

#[test]
fn ssr_plan_yearly_marks_the_pill_and_rolls_the_price() {
    use rv2_kit::blocks::plan_comparison_section::{
        Plan, PlanComparisonSection, PlanFeature, PlanIntegrations,
    };
    fn app(billing: &'static str) -> Element {
        rsx! {
            PlanComparisonSection {
                selected_billing: billing,
                plans: vec![Plan {
                    id: "p".into(), name: "Team".into(), price_monthly: 10.0, price_yearly: 100.0,
                    billing_note_monthly: "m".into(), billing_note_yearly: "y".into(), cta_label: "Go".into(), cta_href: "#".into(),
                    highlighted: false, badge: None, limits: vec![],
                    integrations: PlanIntegrations { names: vec![], sync_label: "s".into(), selection_label: "".into() },
                    features: vec![PlanFeature { label: "Audit".into(), included: true }],
                }],
            }
        }
    }
    let yearly = render(|| app("yearly"));
    assert!(yearly.contains("data-yearly=\"true\""));
    assert!(yearly.contains("kit-pcs__pill"));
    assert!(yearly.contains("$100"));
    let monthly = render(|| app("monthly"));
    assert!(!monthly.contains("data-yearly"));
    assert!(monthly.contains("$10"));
}
