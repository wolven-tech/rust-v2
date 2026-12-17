use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn InvoiceItem() -> Element {
    use rv2_kit::blocks::invoice_credit_pair::*;
    let mut side = use_signal(|| Side::Invoice);
    let mut credit = use_signal(|| None::<CreditDocument>);
    let party = |name: &str| Party {
        name: name.into(),
        address: vec!["12 Harbour Road".into(), "Dublin 2".into()],
        registration_id: Some("IE 4411".into()),
    };
    let invoice = Invoice {
        number: "INV-2107".into(),
        issued_on: "1 Oct 2026".into(),
        due_on: "31 Oct 2026".into(),
        period_from: "1 Sep 2026".into(),
        period_to: "30 Sep 2026".into(),
        currency: "EUR".into(),
        issuer: party("Marlow Works Ltd"),
        recipient: party("Larch & Co Ltd"),
        tax_percent: Some(20.0),
        status: InvoiceStatus::Open,
        lines: vec![
            Line {
                id: "l1".into(),
                name: "Team plan".into(),
                quantity: 1.0,
                unit_amount: 980.0,
                tax_percent: 20.0,
                total: 980.0,
                kind: LineKind::Fixed,
            },
            Line {
                id: "l2".into(),
                name: "Extra storage".into(),
                quantity: 4.0,
                unit_amount: 25.0,
                tax_percent: 20.0,
                total: 100.0,
                kind: LineKind::Fixed,
            },
            Line {
                id: "l3".into(),
                name: "Image renders".into(),
                quantity: 9_640.0,
                unit_amount: 0.30,
                tax_percent: 20.0,
                total: 2_892.0,
                kind: LineKind::Metered,
            },
        ],
    };
    let doc = credit();
    rsx! {
        Item { slug: "invoice-credit-pair", name: "InvoiceCreditPair",
            InvoiceCreditPair {
                invoice: invoice,
                credit_document: doc,
                active_side: side(),
                on_side_change: move |s: Side| side.set(s),
                on_credit_change: move |_: Vec<CreditedLine>| {},
                on_issue: move |d: CreditDocument| credit.set(Some(d)),
                on_download: move |_: ()| {},
            }
        }
    }
}
