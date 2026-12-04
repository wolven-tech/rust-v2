use dioxus::prelude::*;

use crate::kit::Item;
use rv2_kit::components::grounded_field_extraction_map::{
    DocumentSource, ExtractField, GroundedFieldExtractionMap, Reader, SourceDocument,
};

fn field(
    id: &str,
    label: &str,
    kind: &str,
    value: Option<&str>,
    quote: Option<&str>,
) -> ExtractField {
    ExtractField {
        id: id.into(),
        label: label.into(),
        r#type: kind.into(),
        value: value.map(Into::into),
        quote: quote.map(Into::into),
    }
}

fn invoice_document() -> SourceDocument {
    SourceDocument {
        id: "inv-20418".into(),
        title: "Invoice INV-20418: November retainer".into(),
        text: "Hi Dana,\n\nThe November retainer for advisory work is ready. Northwind Supply Co. bills 40 hours at the agreed rate, under invoice number INV-20418.\n\nTotal due: $4,850.00. Please pay by 2026-12-15 by bank transfer to the account ending 4471.\n\nIf your team needs a purchase order on file, reply and we will add it.\n\nThank you,\nNorthwind billing".into(),
        source: Some(DocumentSource {
            kind: "inbox".into(),
            label: "Inbox".into(),
        }),
        meta: Some("billing@northwind.example · Nov 30".into()),
        fields: vec![
            field("vendor", "vendor", "string", Some("Northwind Supply Co."), Some("Northwind Supply Co.")),
            field("invoice_no", "invoice_no", "string", Some("INV-20418"), Some("INV-20418")),
            field("amount", "amount", "number", Some("4850.00"), Some("$4,850.00")),
            field("due_date", "due_date", "date", Some("2026-12-15"), Some("2026-12-15")),
            field("account_last4", "account_last4", "string", Some("4471"), Some("account ending 4471")),
            field("po_number", "po_number", "string", Some("PO-7731"), None),
        ],
    }
}

fn chat_document() -> SourceDocument {
    SourceDocument {
        id: "order-help".into(),
        title: "Order help".into(),
        text: "Hi, my order 88213 arrived with the Desk Lamp Mk II cracked down one side. I would like a refund to the card I paid with, please. You can reach me at priya.n@example.org any time.".into(),
        source: Some(DocumentSource {
            kind: "chat".into(),
            label: "Chat".into(),
        }),
        meta: Some("Customer · 2 min ago".into()),
        fields: vec![
            field("order_id", "order_id", "string", Some("88213"), Some("order 88213")),
            field("product", "product", "string", Some("Desk Lamp Mk II"), Some("Desk Lamp Mk II")),
            field("issue", "issue", "enum", Some("damaged"), Some("cracked")),
            field("wants_refund", "wants_refund", "boolean", Some("true"), Some("would like a refund")),
            field("email", "email", "email", Some("priya.n@example.org"), Some("priya.n@example.org")),
            field("order_total", "order_total", "number", Some("$64.00"), None),
        ],
    }
}

fn demo_documents() -> Vec<SourceDocument> {
    vec![invoice_document(), chat_document()]
}

fn extractor() -> Reader {
    Reader {
        id: "field-extractor".into(),
        name: "Field extractor".into(),
        subtitle: Some("Typed output".into()),
    }
}

#[component]
pub fn GroundedFieldExtractionMapDemo() -> Element {
    rsx! {
        Item { slug: "grounded-field-extraction-map", name: "GroundedFieldExtractionMap",
            GroundedFieldExtractionMap { documents: demo_documents(), model: extractor() }
        }
        Item { slug: "grounded-field-extraction-map-settled", name: "GroundedFieldExtractionMap, auto_play off",
            GroundedFieldExtractionMap { documents: demo_documents(), model: extractor(), auto_play: false }
        }
    }
}
