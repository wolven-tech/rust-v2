use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::settings_billing::{
    AddOn, AddOnTier, Allowance, BillInterval, BillingAddress, BillingCycle, BreakdownLine,
    CardInfo, CurrentPlan, Invoice, InvoiceStatus, PlanCard, SettingsBilling, allowance_share,
    allowance_text, plan_action_label, plan_price,
};

pub(crate) fn plan() -> CurrentPlan {
    CurrentPlan {
        name: "Team".into(),
        price_per_seat: "€18".into(),
        interval: BillInterval::Month,
        seats_used: 6,
        seats_total: 10,
        renews_on: "2026-12-01".into(),
        upcoming_amount: "€108".into(),
        breakdown: vec![BreakdownLine {
            label: "Seats".into(),
            amount: "€108".into(),
        }],
    }
}

fn plans() -> Vec<PlanCard> {
    vec![
        PlanCard {
            id: "team".into(),
            name: "Team".into(),
            monthly_per_seat: "€18".into(),
            yearly_per_seat: "€15".into(),
            features: vec!["Shared chats".into()],
            current: true,
            recommended: false,
        },
        PlanCard {
            id: "scale".into(),
            name: "Scale".into(),
            monthly_per_seat: "€30".into(),
            yearly_per_seat: "€25".into(),
            features: vec!["SSO".into()],
            current: false,
            recommended: true,
        },
    ]
}

fn billing_address() -> BillingAddress {
    BillingAddress {
        company: "Example Ltd".into(),
        line: "1 Market Street".into(),
        email: "billing@example.com".into(),
        vat_number: None,
    }
}

fn billing_app() -> Element {
    rsx! {
        SettingsBilling {
            current_plan: plan(),
            allowances: vec![Allowance { label: "Seats".into(), used: 6, total: 10, unit: "seats".into() }],
            billing_cycle: BillingCycle::Monthly,
            plans: plans(),
            add_ons: vec![AddOn {
                id: "storage".into(),
                name: "Storage".into(),
                description: "Extra files".into(),
                tiers: vec![AddOnTier { id: "s10".into(), label: "10 GB".into(), price: "€5".into(), current: true }],
            }],
            billing_address: billing_address(),
            card: CardInfo { brand: "Visa".into(), last4: "4242".into(), expires: "08/29".into(), is_default: true },
            invoices: vec![Invoice {
                reference: "INV-1001".into(),
                date: "2026-11-01".into(),
                amount: "€108".into(),
                status: InvoiceStatus::Paid,
            }],
        }
    }
}

fn billing_loading_app() -> Element {
    rsx! {
        SettingsBilling {
            current_plan: plan(),
            allowances: vec![],
            plans: plans(),
            add_ons: vec![],
            billing_address: billing_address(),
            card: CardInfo { brand: "Visa".into(), last4: "4242".into(), expires: "08/29".into(), is_default: true },
            invoices: vec![],
            is_loading: true,
        }
    }
}

fn billing_empty_app() -> Element {
    rsx! {
        SettingsBilling {
            current_plan: plan(),
            allowances: vec![],
            plans: plans(),
            add_ons: vec![],
            billing_address: billing_address(),
            card: CardInfo { brand: "Visa".into(), last4: "4242".into(), expires: "08/29".into(), is_default: false },
            invoices: vec![],
            is_empty: true,
        }
    }
}

#[test]
fn billing_allowance_text_and_share_are_plain() {
    let seats = Allowance {
        label: "Seats".into(),
        used: 6,
        total: 10,
        unit: "seats".into(),
    };
    assert_eq!(allowance_text(&seats), "6 of 10 seats");
    assert_eq!(allowance_share(6, 10), 60.0);
    assert_eq!(allowance_share(12, 10), 100.0);
    assert_eq!(allowance_share(1, 0), 0.0);
    assert_eq!(plan_price(&plans()[0], BillingCycle::Yearly), "€15");
    assert_eq!(plan_action_label(&plans()[0]), "Current plan");
    assert_eq!(plan_action_label(&plans()[1]), "Choose Scale");
}

#[test]
fn billing_renders_current_plan_disabled_and_meters_as_text() {
    let html = render(billing_app);
    assert!(html.contains("6 of 10 seats"));
    assert!(html.contains("Current plan"));
    assert!(html.contains("Manage members"));
    assert!(html.contains("INV-1001"));
    assert!(html.contains("Cancel subscription"));
}

#[test]
fn billing_loading_hides_every_figure() {
    let html = render(billing_loading_app);
    assert!(html.contains("aria-busy=\"true\""));
    assert!(!html.contains("Next bill"));
    assert!(!html.contains("Current plan"));
}

#[test]
fn billing_empty_history_offers_the_first_bill_preview() {
    let html = render(billing_empty_app);
    assert!(html.contains("No invoices yet"));
    assert!(html.contains("Preview first bill"));
}
