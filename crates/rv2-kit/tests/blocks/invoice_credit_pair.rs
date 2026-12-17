use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::blocks::invoice_credit_pair::{
    CreditedLine, Line, LineKind, can_issue, credit_total, full_credit, is_valid_amount,
};

fn invoice_app() -> Element {
    use rv2_kit::blocks::invoice_credit_pair::{
        Invoice, InvoiceCreditPair, InvoiceStatus, Line, LineKind, Party,
    };
    let party = |name: &str| Party {
        name: name.into(),
        address: vec!["12 Harbour Road".into()],
        registration_id: None,
    };
    rsx! {
        InvoiceCreditPair {
            invoice: Invoice {
                number: "INV-2107".into(),
                issued_on: "1 Oct 2026".into(),
                due_on: "31 Oct 2026".into(),
                period_from: "1 Sep 2026".into(),
                period_to: "30 Sep 2026".into(),
                currency: "EUR".into(),
                issuer: party("Marlow Works Ltd"),
                recipient: party("Larch & Co Ltd"),
                lines: vec![
                    Line { id: "l1".into(), name: "Team plan".into(), quantity: 1.0, unit_amount: 980.0, tax_percent: 20.0, total: 980.0, kind: LineKind::Fixed },
                    Line { id: "l2".into(), name: "Extra storage".into(), quantity: 4.0, unit_amount: 25.0, tax_percent: 20.0, total: 100.0, kind: LineKind::Fixed },
                    Line { id: "l3".into(), name: "Image renders".into(), quantity: 9640.0, unit_amount: 0.3, tax_percent: 20.0, total: 2892.0, kind: LineKind::Metered },
                ],
                tax_percent: Some(20.0),
                status: InvoiceStatus::Open,
            },
        }
    }
}

#[test]
fn invoice_at_rest_has_totals_a_metered_group_and_no_invoice_status_label() {
    let html = render(invoice_app);
    assert_eq!(html.matches("Metered usage").count(), 1);
    assert_eq!(html.matches("kit-inv__line--metered").count(), 1);
    assert!(html.contains("Subtotal") && html.contains("Tax") && html.contains(">Total<"));
    assert!(html.contains("EUR 4766.40"));
    assert_eq!(
        html.matches("class=\"kit-inv__status\"").count(),
        1,
        "only the credit note carries a status"
    );
    assert!(html.contains("Pay online"));
}

#[test]
fn phone_actions_take_a_full_line_under_the_switch() {
    let css = include_str!("../../assets/invoice-credit-pair.css");
    let phone = &css[css.find("(max-width: 640px)").expect("phone block")..];
    assert!(phone.contains(".kit-inv__bar { padding: 0 15px; }"));
    assert!(phone.contains(".kit-inv__actions { flex: 1 1 100%; }"));
    assert!(phone.contains(".kit-inv__actions button { flex: 1 1 auto; }"));
}

#[test]
fn header_lists_the_switch_before_both_actions_with_the_credit_label_in_full() {
    use rv2_kit::blocks::invoice_credit_pair::{Invoice, InvoiceCreditPair, InvoiceStatus, Party};
    fn app() -> Element {
        let party = |name: &str| Party {
            name: name.into(),
            address: vec!["12 Harbour Road".into()],
            registration_id: None,
        };
        rsx! {
            InvoiceCreditPair {
                invoice: Invoice {
                    number: "INV-2107".into(),
                    issued_on: "1 Oct 2026".into(),
                    due_on: "31 Oct 2026".into(),
                    period_from: "1 Sep 2026".into(),
                    period_to: "30 Sep 2026".into(),
                    currency: "EUR".into(),
                    issuer: party("Marlow Works Ltd"),
                    recipient: party("Larch & Co Ltd"),
                    lines: vec![],
                    tax_percent: Some(20.0),
                    status: InvoiceStatus::Open,
                },
            }
        }
    }
    let html = render(app);
    let bar = html.find("class=\"kit-inv__bar\"").expect("header row");
    let actions = html.find("class=\"kit-inv__actions\"").expect("actions");
    assert!(bar < actions);
    assert!(html.contains("↺ Credit invoice"));
    assert!(html.contains(">PDF<"));
}

pub(crate) fn line(id: &str, total: f64) -> Line {
    Line {
        id: id.into(),
        name: id.into(),
        quantity: 1.0,
        unit_amount: total,
        tax_percent: 0.0,
        total,
        kind: LineKind::Fixed,
    }
}

#[test]
fn invoice_credit_total_excludes_invalid_amounts() {
    let lines = vec![line("a", 100.0), line("b", 50.0)];
    let credited = vec![
        CreditedLine {
            line_id: "a".into(),
            amount: 40.0,
        },
        CreditedLine {
            line_id: "b".into(),
            amount: 60.0,
        },
    ];
    assert!((credit_total(&credited, &lines) - 40.0).abs() < 1e-9);
    assert!(!can_issue(&credited, &lines));
    assert!(can_issue(&full_credit(&lines), &lines));
    assert!(!is_valid_amount(0.0, 10.0));
    assert!(!can_issue(&[], &lines));
}

#[test]
fn ssr_invoice_back_sheet_is_out_of_the_tree() {
    use rv2_kit::blocks::invoice_credit_pair::{
        Invoice, InvoiceCreditPair, InvoiceStatus, Line, LineKind, Party, Side,
    };
    fn app() -> Element {
        let party = || Party {
            name: "P".into(),
            address: vec![],
            registration_id: None,
        };
        rsx! {
            InvoiceCreditPair {
                invoice: Invoice { number: "1".into(), issued_on: "a".into(), due_on: "b".into(), period_from: "c".into(), period_to: "d".into(), currency: "EUR".into(), issuer: party(), recipient: party(), lines: vec![Line { id: "l".into(), name: "x".into(), quantity: 1.0, unit_amount: 5.0, tax_percent: 0.0, total: 5.0, kind: LineKind::Fixed }], tax_percent: None, status: InvoiceStatus::Open },
                active_side: Side::Invoice,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("aria-hidden=\"true\""));
    assert!(html.contains("inert"));
}

fn chat_forecast() -> Element {
    use rv2_kit::blocks::chart_answer_chat::{
        AnswerBlock, ChartAnswerChat, ChatMessage, ForecastPoint, Role,
    };
    let point = |x: &str, v: f64, lo: f64, hi: f64| ForecastPoint {
        x_label: x.into(),
        value: v,
        band_low: Some(lo),
        band_high: Some(hi),
    };
    let messages = vec![ChatMessage {
        id: "a1".into(),
        role: Role::Assistant,
        text: Some("Revenue is forecast to reach 12 by W3.".into()),
        blocks: vec![AnswerBlock::Forecast {
            block_id: "f1".into(),
            points: vec![
                point("W1", 10.0, 8.0, 12.0),
                point("W2", 11.0, 8.5, 14.0),
                point("W3", 12.0, 9.0, 15.0),
            ],
            actual_until_index: 2,
        }],
        failed: false,
    }];
    rsx! { ChartAnswerChat { messages: messages } }
}

#[test]
fn ssr_chat_forecast_draws_band_dashed_forecast_and_stagger_index() {
    let html = render(chat_forecast);
    assert!(html.contains("kit-chat__band"), "band polygon missing");
    assert!(
        html.contains("kit-chat__forecast-line"),
        "dashed forecast missing"
    );
    assert!(html.contains("kit-chat__actual"), "actual line missing");
    assert!(
        html.contains("--kit-block: 0;"),
        "block stagger index missing"
    );
    assert!(html.contains("Forecast of 3 points"));
}

#[test]
fn credit_total_of_nothing_is_positive_zero() {
    use rv2_kit::blocks::invoice_credit_pair::credit_total;
    let total = credit_total(&[], &[]);
    assert_eq!(total.to_string(), "0");
    assert_eq!(format!("{total:.2}"), "0.00");
}
