use dioxus::prelude::*;

use crate::router::Route;
use rv2_ui::{
    AffiliateLink, AffiliateOffer, ArticleSection, ArticleTemplate, CompareRow, ComparisonTemplate,
    DirectoryEntry, DirectoryTemplate, LinkButton, Step, ToolTemplate,
};

#[component]
pub(super) fn KitTemplates() -> Element {
    rsx! {
        ArticleTemplate {
            level: 2,
            title: "Example guide",
            summary: "Example content for an editorial bet.",
            sections: vec![ArticleSection { heading: "Before choosing".into(), paragraphs: vec!["Compare the details that matter to your situation.".into()] }],
            affiliate: rsx! { AffiliateLink { offer: AffiliateOffer {
                label: "Example offer".into(), url: "https://example.com/offer".into(),
                merchant_approved: true, placement_approved: true, product_verified: true,
            } } },
        }
        ComparisonTemplate {
            level: 2,
            title: "Example comparison",
            summary: "Example data only.",
            columns: vec!["Criterion".into(), "Option A".into(), "Option B".into()],
            rows: vec![CompareRow::new("Price", vec!["£10".into(), "£20".into()])],
        }
        DirectoryTemplate {
            level: 2,
            title: "Example directory",
            summary: "Example entries only.",
            entries: vec![DirectoryEntry { title: "Example listing".into(), description: "A sample entry.".into(), href: Route::Kit {}.to_string() }],
        }
        ToolTemplate {
            level: 2,
            title: "Example tool",
            summary: "Example workflow for a product bet.",
            steps: vec![Step::new("Add details", "Provide the inputs."), Step::new("Review", "Check the result.")],
            action: rsx! { LinkButton { href: Route::Kit {}.to_string(), "Open example" } },
        }
    }
}
