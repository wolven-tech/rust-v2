use crate::kit::Item;
use crate::kit::screens::{FRAME_HEIGHT, plan};
use dioxus::prelude::*;
use rv2_kit::screens::settings_billing::{
    AddOn, AddOnTier, Allowance, BillingAddress, BillingCycle, CardInfo, Invoice, InvoiceStatus,
    PlanCard, SettingsBilling,
};

fn plans() -> Vec<PlanCard> {
    vec![
        PlanCard {
            id: "team".into(),
            name: "Team".into(),
            monthly_per_seat: "€18".into(),
            yearly_per_seat: "€15".into(),
            features: vec!["Shared chats".into(), "Team folders".into()],
            current: true,
            recommended: false,
        },
        PlanCard {
            id: "scale".into(),
            name: "Scale".into(),
            monthly_per_seat: "€30".into(),
            yearly_per_seat: "€25".into(),
            features: vec!["Single sign-on".into(), "Audit log".into()],
            current: false,
            recommended: true,
        },
    ]
}

#[component]
pub fn SettingsBillingDemo() -> Element {
    let mut last = use_signal(|| "no action yet".to_string());
    rsx! {
        Item { slug: "settings-billing", name: "SettingsBilling",
            div { class: "gl-canvas", style: FRAME_HEIGHT,
                SettingsBilling {
                    current_plan: plan(),
                    allowances: vec![
                        Allowance { label: "Seats".into(), used: 6, total: 10, unit: "seats".into() },
                        Allowance { label: "Credits".into(), used: 1200, total: 5000, unit: "credits".into() },
                        Allowance { label: "Storage".into(), used: 3, total: 20, unit: "GB".into() },
                        Allowance { label: "Runs".into(), used: 88, total: 100, unit: "runs".into() },
                    ],
                    billing_cycle: BillingCycle::Monthly,
                    plans: plans(),
                    add_ons: vec![AddOn {
                        id: "storage".into(),
                        name: "Storage".into(),
                        description: "More space for files and exports.".into(),
                        tiers: vec![
                            AddOnTier { id: "s20".into(), label: "20 GB".into(), price: "€5".into(), current: true },
                            AddOnTier { id: "s100".into(), label: "100 GB".into(), price: "€15".into(), current: false },
                        ],
                    }],
                    billing_address: BillingAddress { company: "Northwind Ltd".into(), line: "1 Market Street, Cluj".into(), email: "billing@example.com".into(), vat_number: Some("RO123".into()) },
                    card: CardInfo { brand: "Visa".into(), last4: "4242".into(), expires: "08/29".into(), is_default: true },
                    invoices: vec![
                        Invoice { reference: "INV-1002".into(), date: "1 Nov 2026".into(), amount: "€108".into(), status: InvoiceStatus::Paid },
                        Invoice { reference: "INV-1003".into(), date: "1 Dec 2026".into(), amount: "€108".into(), status: InvoiceStatus::Upcoming },
                    ],
                    account: Some(rv2_kit::screens::settings_billing::AccountBlock { name: "Decebal".into(), avatar_url: None }),
                    pending_plan: None,
                    on_change_plan: move |id: String| last.set(format!("on_change_plan {id}")),
                    on_add_add_on: move |(id, tier): (String, String)| last.set(format!("on_add_add_on {id} {tier}")),
                    on_edit_address: move |_| last.set("on_edit_address".to_string()),
                    on_edit_card: move |_| last.set("on_edit_card".to_string()),
                    on_cancel: move |_| last.set("on_cancel".to_string()),
                    on_preview_bill: move |_| last.set("on_preview_bill".to_string()),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                }
            }
            p { class: "gl-out", "data-out": "settings-billing", "{last()}" }
        }
    }
}
