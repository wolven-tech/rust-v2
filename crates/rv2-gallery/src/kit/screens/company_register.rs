use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick};
use dioxus::prelude::*;
use rv2_kit::screens::company_register::{
    Account as RegisterAccount, CompanyRecord, CompanyRegister, NavItem, NavSection,
};

#[component]
pub fn CompanyRegisterDemo() -> Element {
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "no action yet".to_string());
    let loading = mode() == Mode::Loading;
    let empty = mode() == Mode::Empty;
    let record = |id: &str,
                  name: &str,
                  category: &str,
                  value: f64,
                  stage: &str,
                  owner: &str,
                  contacted: &str| {
        CompanyRecord {
            id: id.into(),
            company_name: name.into(),
            company_category: category.into(),
            website_domain: format!("{id}.example"),
            account_owner: owner.into(),
            deal_value: value,
            pipeline_stage: stage.into(),
            primary_contact: "Sam Reyes".into(),
            last_contact: contacted.into(),
            logo_url: None,
        }
    };
    rsx! {
        Item { slug: "company-register", name: "CompanyRegister",
            ModePick { slug: "company-register", mode, last: last() }
            div { style: "height: 860px; overflow: hidden; border: 1px solid var(--kit-rule-soft);",
                CompanyRegister {
                    account: RegisterAccount { company_name: "Juniper Works".into(), avatar_url: None },
                    is_loading: loading,
                    is_empty: empty,
                    sections: vec![
                        NavSection {
                            label: String::new(),
                            items: vec![
                                NavItem { label: "Home".into(), count: Some(4) },
                                NavItem { label: "Companies".into(), count: Some(10) },
                                NavItem { label: "Contacts".into(), count: Some(23) },
                                NavItem { label: "Reports".into(), count: Some(2) },
                            ],
                        },
                        NavSection {
                            label: "Pipelines".into(),
                            items: vec![
                                NavItem { label: "New business".into(), count: None },
                                NavItem { label: "Expansion".into(), count: None },
                                NavItem { label: "Partners".into(), count: None },
                                NavItem { label: "Renewals".into(), count: None },
                            ],
                        },
                    ],
                    company_records: vec![
                        record("acme", "Acme Labs", "Software", 12400.0, "Proposal", "Ada", "Nov 18"),
                        record("birch", "Birch & Co", "Retail", 0.0, "Renewal due", "Lin", "Nov 04"),
                        record("cobalt", "Cobalt Health", "Health", 38000.0, "Won", "Ada", "Oct 29"),
                        record("delta", "Delta Freight", "Logistics", 7600.0, "Qualified", "Sam", "Nov 21"),
                        record("ember", "Ember Foods", "Food", 5200.0, "Lead", "Lin", "Oct 14"),
                        record("fjord", "Fjord Design", "Creative", 9800.0, "Proposal", "Sam", "Nov 12"),
                        record("granite", "Granite Mining", "Industrial", 61000.0, "Won", "Ada", "Sep 30"),
                        record("harbor", "Harbor Legal", "Services", 0.0, "Renewal due", "Lin", "Nov 09"),
                        record("iris", "Iris Analytics", "Software", 14300.0, "Qualified", "Sam", "Nov 15"),
                        record("juno", "Juno Retail", "Retail", 22700.0, "Lead", "Ada", "Oct 22"),
                    ],
                    on_add: move |name: String| last.set(format!("add {name}")),
                    on_new_view: move |_| last.set("new view".into()),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                    on_cell_change: move |(id, field, value): (String, String, String)| last.set(format!("cell {id} {field} = {value}")),
                }
            }
        }
    }
}
